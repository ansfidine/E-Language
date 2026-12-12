//! The E Language lexer.
//!
//! Pipeline position:
//!
//! ```text
//! UTF-8 source → language directive → shared lexer → common tokens
//!                                       ↑
//!                       French / English keyword dictionaries
//! ```
//!
//! The lexer is the only component that knows about French and English
//! spellings. Everything downstream consumes a single token language.
//!
//! Diagnostics are produced by one engine and localized through
//! [`crate::messages`]. Stable codes never depend on the language.
//!
//! Lexical defaults that are not yet frozen in the specification (comments,
//! escapes, identifiers) are recorded in ADR-009 and must be approved or
//! amended by the project owner.

use ec_diagnostics::{Diagnostic, Diagnostics, Locale, SourceFile, Span};

use crate::keywords::lookup;
use crate::messages::LexMessage;
use crate::token::{LanguageMode, Token, TokenKind};

/// Options for a lexing run.
#[derive(Debug, Clone, Copy)]
pub struct LexOptions {
    /// Language used for diagnostics emitted **before** a valid language
    /// directive establishes the source language. When the directive is
    /// missing or invalid, this is the explicit diagnostic-language selection.
    pub diagnostic_locale: Locale,
}

impl Default for LexOptions {
    fn default() -> Self {
        Self {
            diagnostic_locale: Locale::English,
        }
    }
}

/// Result of lexing one source file.
#[derive(Debug)]
pub struct LexOutput {
    /// Language mode selected by the directive (English fallback on error).
    pub mode: LanguageMode,
    /// Language actually used for diagnostics: the source mode when a valid
    /// directive was found, otherwise the explicit fallback locale.
    pub diagnostic_locale: Locale,
    /// Tokens in source order, including the language directive token.
    pub tokens: Vec<Token>,
    /// Lexical diagnostics.
    pub diagnostics: Diagnostics,
}

/// Decode source bytes as UTF-8, producing a localized diagnostic on failure.
///
/// Invalid UTF-8 is a source error (`E-L0004`), not an I/O error: the compiler
/// can explain the problem and the CLI exits with the source-error status.
pub fn decode_source(bytes: Vec<u8>, locale: Locale) -> Result<String, Diagnostic> {
    String::from_utf8(bytes).map_err(|error| {
        let offset = error.utf8_error().valid_up_to();
        LexMessage::InvalidUtf8 { offset }.to_diagnostic(locale, Option::<Span>::None)
    })
}

/// Lex a source file with default options (English diagnostics before the
/// directive).
pub fn lex(source: &SourceFile) -> LexOutput {
    lex_with_options(source, LexOptions::default())
}

/// Lex a source file with explicit options.
pub fn lex_with_options(source: &SourceFile, options: LexOptions) -> LexOutput {
    Lexer::new(source.text(), options).run()
}

/// Lex a string slice. Convenience for tests and tooling.
pub fn lex_str(text: &str) -> LexOutput {
    lex_str_with_options(text, LexOptions::default())
}

/// Lex a string slice with explicit options.
pub fn lex_str_with_options(text: &str, options: LexOptions) -> LexOutput {
    Lexer::new(text, options).run()
}

/// Maximum tokens retained by one lexer run. Source/token limits bound later
/// parser, AST, HIR and diagnostic work.
const MAX_TOKENS: usize = 1_000_000;

struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    mode: LanguageMode,
    diagnostic_locale: Locale,
    tokens: Vec<Token>,
    diagnostics: Diagnostics,
    too_many_tokens: bool,
}

impl<'a> Lexer<'a> {
    fn new(text: &'a str, options: LexOptions) -> Self {
        Self {
            text,
            pos: 0,
            mode: LanguageMode::English,
            diagnostic_locale: options.diagnostic_locale,
            tokens: Vec::new(),
            diagnostics: Diagnostics::new(),
            too_many_tokens: false,
        }
    }

    fn push_token(&mut self, token: Token) {
        if self.tokens.len() >= MAX_TOKENS {
            if !self.too_many_tokens {
                self.too_many_tokens = true;
                self.report(LexMessage::TooManyTokens, token.span);
            }
            return;
        }
        self.tokens.push(token);
    }

    fn run(mut self) -> LexOutput {
        self.skip_trivia();
        self.lex_language_directive();
        loop {
            self.skip_trivia();
            if self.peek().is_none() {
                break;
            }
            self.lex_token();
        }
        LexOutput {
            mode: self.mode,
            diagnostic_locale: self.diagnostic_locale,
            tokens: self.tokens,
            diagnostics: self.diagnostics,
        }
    }

    // --- Character helpers -------------------------------------------------

    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn peek_nth(&self, index: usize) -> Option<char> {
        self.text[self.pos..].chars().nth(index)
    }

    fn bump(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.pos += character.len_utf8();
        Some(character)
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.text[self.pos..].starts_with(prefix)
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.pos += expected.len_utf8();
            true
        } else {
            false
        }
    }

    fn report(&mut self, message: LexMessage, span: impl Into<Option<Span>>) {
        let diagnostic = message.to_diagnostic(self.diagnostic_locale, span);
        self.diagnostics.push(diagnostic);
    }

    // --- Trivia ------------------------------------------------------------

    /// Skip whitespace, a UTF-8 BOM and comments (`//` line, `/* */` block).
    fn skip_trivia(&mut self) {
        loop {
            let Some(character) = self.peek() else {
                return;
            };
            if character.is_whitespace() || character == '\u{feff}' {
                self.pos += character.len_utf8();
                continue;
            }
            if self.starts_with("//") {
                self.pos += 2;
                while let Some(current) = self.peek() {
                    if current == '\n' {
                        break;
                    }
                    self.pos += current.len_utf8();
                }
                continue;
            }
            if self.starts_with("/*") {
                let start = self.pos;
                self.pos += 2;
                let mut closed = false;
                while self.pos < self.text.len() {
                    if self.starts_with("*/") {
                        self.pos += 2;
                        closed = true;
                        break;
                    }
                    let Some(current) = self.peek() else {
                        break;
                    };
                    self.pos += current.len_utf8();
                }
                if !closed {
                    self.report(
                        LexMessage::UnterminatedBlockComment,
                        Span::new(start, self.pos),
                    );
                }
                continue;
            }
            return;
        }
    }

    fn skip_hspace(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.pos += 1;
        }
    }

    /// Consume the rest of a malformed directive, up to and including `;`,
    /// or up to (but excluding) the end of the line.
    fn recover_directive(&mut self) {
        while let Some(character) = self.peek() {
            if character == ';' {
                self.pos += 1;
                return;
            }
            if character == '\n' {
                return;
            }
            self.pos += character.len_utf8();
        }
    }

    // --- Language directive ------------------------------------------------

    /// Parse the mandatory leading `@lang fr;` / `@lang en;` directive.
    ///
    /// On a missing or malformed directive the lexer reports an error and
    /// continues in English mode so that downstream stages can still produce
    /// useful diagnostics. The fallback is a recovery measure, never an
    /// accepted program. Diagnostics keep using the explicit fallback locale
    /// until a valid directive establishes the source language.
    fn lex_language_directive(&mut self) {
        let start = self.pos;
        let looks_like_directive = self.starts_with("@lang")
            && !matches!(self.peek_nth(5), Some(character) if is_ident_continue(character));

        if !looks_like_directive {
            if self.starts_with("@") {
                self.report(
                    LexMessage::MalformedLanguageDirective,
                    Span::new(start, (start + 5).min(self.text.len())),
                );
                self.recover_directive();
            } else {
                self.report(LexMessage::MissingLanguageDirective, Span::empty(start));
            }
            return;
        }

        self.pos += "@lang".len();
        self.skip_hspace();
        let tag_start = self.pos;
        let tag = self.take_word();
        self.skip_hspace();
        let semicolon = self.eat(';');
        let directive_span = Span::new(start, self.pos);

        match tag {
            "fr" | "en" => {
                let mode = if tag == "fr" {
                    LanguageMode::French
                } else {
                    LanguageMode::English
                };
                self.mode = mode;
                self.diagnostic_locale = mode.into();
                if semicolon {
                    self.push_token(Token {
                        kind: TokenKind::LanguageDirective(mode),
                        span: directive_span,
                    });
                } else {
                    self.report(
                        LexMessage::MissingDirectiveTerminator {
                            tag: tag.to_string(),
                        },
                        directive_span,
                    );
                    self.recover_directive();
                }
            }
            "" => {
                self.report(LexMessage::MissingLanguageTag, directive_span);
                if !semicolon {
                    self.recover_directive();
                }
            }
            other => {
                self.report(
                    LexMessage::UnsupportedLanguageTag {
                        tag: other.to_string(),
                    },
                    Span::new(tag_start, tag_start + other.len()),
                );
                if !semicolon {
                    self.recover_directive();
                }
            }
        }
    }

    fn lex_misplaced_directive(&mut self) {
        let start = self.pos;
        if self.starts_with("@lang") {
            self.pos += "@lang".len();
            self.report(
                LexMessage::MisplacedLanguageDirective,
                Span::new(start, self.pos),
            );
            self.recover_directive();
        } else {
            self.pos += 1;
            self.report(LexMessage::UnexpectedAt, Span::new(start, self.pos));
        }
    }

    // --- Tokens ------------------------------------------------------------

    fn lex_token(&mut self) {
        let Some(character) = self.peek() else {
            return;
        };
        if is_ident_start(character) {
            self.lex_identifier();
        } else if character.is_ascii_digit() {
            self.lex_number();
        } else {
            match character {
                '"' => self.lex_string(),
                '\'' => self.lex_character(),
                '#' => self.lex_include(),
                '@' => self.lex_misplaced_directive(),
                _ => self.lex_symbol(),
            }
        }
    }

    /// Consume a run of identifier characters and return it as a slice of the
    /// source text.
    fn take_word(&mut self) -> &'a str {
        let start = self.pos;
        while let Some(character) = self.peek() {
            if is_ident_continue(character) {
                self.pos += character.len_utf8();
            } else {
                break;
            }
        }
        &self.text[start..self.pos]
    }

    fn lex_identifier(&mut self) {
        let start = self.pos;
        let word = self.take_word();
        let span = Span::new(start, self.pos);
        let kind = lookup(self.mode, word).unwrap_or(TokenKind::Identifier);
        self.push_token(Token { kind, span });
    }

    fn lex_number(&mut self) {
        let start = self.pos;
        while matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
            self.pos += 1;
        }
        let mut is_float = false;
        if self.peek() == Some('.')
            && matches!(self.peek_nth(1), Some(character) if character.is_ascii_digit())
        {
            is_float = true;
            self.pos += 1;
            while matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        // Decimal exponent: `1e9`, `1.5E-3`. Only consume the exponent when it
        // is well-formed so `1e` remains an integer followed by an identifier.
        let exponent_follows = match self.peek() {
            Some('e' | 'E') => match self.peek_nth(1) {
                Some(character) if character.is_ascii_digit() => true,
                Some('+' | '-') => {
                    matches!(self.peek_nth(2), Some(character) if character.is_ascii_digit())
                }
                _ => false,
            },
            _ => false,
        };
        if exponent_follows {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(character) if character.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        let text = self.text[start..self.pos].to_string();
        let kind = if is_float {
            TokenKind::FloatLiteral { text }
        } else {
            TokenKind::IntegerLiteral { text }
        };
        self.push_token(Token {
            kind,
            span: Span::new(start, self.pos),
        });
    }

    fn lex_string(&mut self) {
        let start = self.pos;
        self.pos += 1; // opening quote
        let mut value = String::new();
        loop {
            match self.peek() {
                None => {
                    self.report(
                        LexMessage::UnterminatedStringEof,
                        Span::new(start, self.pos),
                    );
                    break;
                }
                Some('\n') => {
                    self.report(
                        LexMessage::UnterminatedStringEol,
                        Span::new(start, self.pos),
                    );
                    break;
                }
                Some('"') => {
                    self.pos += 1;
                    break;
                }
                Some('\\') => {
                    let escape_start = self.pos;
                    self.pos += 1;
                    match self.peek() {
                        None => {
                            self.report(
                                LexMessage::UnterminatedStringEof,
                                Span::new(start, self.pos),
                            );
                            break;
                        }
                        Some(escaped) => {
                            self.pos += escaped.len_utf8();
                            match escaped {
                                'n' => value.push('\n'),
                                't' => value.push('\t'),
                                'r' => value.push('\r'),
                                '\\' => value.push('\\'),
                                '"' => value.push('"'),
                                '\'' => value.push('\''),
                                '0' => value.push('\0'),
                                other => {
                                    self.report(
                                        LexMessage::UnknownEscape {
                                            escaped: other.escape_debug().to_string(),
                                        },
                                        Span::new(escape_start, self.pos),
                                    );
                                    value.push(other);
                                }
                            }
                        }
                    }
                }
                Some(character) => {
                    self.pos += character.len_utf8();
                    value.push(character);
                }
            }
        }
        self.push_token(Token {
            kind: TokenKind::StringLiteral { value },
            span: Span::new(start, self.pos),
        });
    }

    fn lex_character(&mut self) {
        let start = self.pos;
        self.pos += 1; // opening quote
        let mut value: Option<char> = None;

        match self.peek() {
            None => {
                self.report(
                    LexMessage::UnterminatedCharacterLiteralEof,
                    Span::new(start, self.pos),
                );
            }
            Some('\n') => {
                self.report(
                    LexMessage::UnterminatedCharacterLiteralEol,
                    Span::new(start, self.pos),
                );
            }
            Some('\'') => {
                self.pos += 1;
                self.report(
                    LexMessage::EmptyCharacterLiteral,
                    Span::new(start, self.pos),
                );
            }
            Some('\\') => {
                let escape_start = self.pos;
                self.pos += 1;
                match self.peek() {
                    None => {
                        self.report(
                            LexMessage::UnterminatedCharacterLiteralEof,
                            Span::new(start, self.pos),
                        );
                    }
                    Some(escaped) => {
                        self.pos += escaped.len_utf8();
                        let decoded = match escaped {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            '\\' => '\\',
                            '"' => '"',
                            '\'' => '\'',
                            '0' => '\0',
                            other => {
                                self.report(
                                    LexMessage::UnknownEscape {
                                        escaped: other.escape_debug().to_string(),
                                    },
                                    Span::new(escape_start, self.pos),
                                );
                                other
                            }
                        };
                        value = Some(decoded);
                    }
                }
            }
            Some(character) => {
                self.pos += character.len_utf8();
                value = Some(character);
            }
        }

        if value.is_some() {
            match self.peek() {
                Some('\'') => {
                    self.pos += 1;
                }
                Some('\n') => {
                    self.report(
                        LexMessage::UnterminatedCharacterLiteralEol,
                        Span::new(start, self.pos),
                    );
                }
                None => {
                    self.report(
                        LexMessage::UnterminatedCharacterLiteralEof,
                        Span::new(start, self.pos),
                    );
                }
                Some(_) => {
                    self.report(
                        LexMessage::MultiCharacterLiteral,
                        Span::new(start, self.pos),
                    );
                    while let Some(character) = self.peek() {
                        if character == '\'' {
                            self.pos += 1;
                            break;
                        }
                        if character == '\n' {
                            break;
                        }
                        self.pos += character.len_utf8();
                    }
                }
            }
        }

        self.push_token(Token {
            kind: TokenKind::CharacterLiteral {
                value: value.unwrap_or('\0'),
            },
            span: Span::new(start, self.pos),
        });
    }

    fn lex_include(&mut self) {
        let start = self.pos;
        self.pos += 1; // '#'
        self.skip_hspace();
        let word = self.take_word();
        let expected = match self.mode {
            LanguageMode::French => "inclure",
            LanguageMode::English => "include",
        };

        if word != expected {
            let found = if word.is_empty() {
                None
            } else {
                Some(word.to_string())
            };
            self.report(
                LexMessage::WrongIncludeKeyword {
                    expected,
                    found,
                    source_mode: self.mode,
                },
                Span::new(start, self.pos),
            );
            self.recover_include();
            return;
        }

        self.skip_hspace();
        let quoted = if self.eat('<') {
            false
        } else if self.eat('"') {
            true
        } else {
            self.report(
                LexMessage::MissingIncludeOpenAngle { expected },
                Span::new(start, self.pos),
            );
            self.recover_include();
            return;
        };

        let path_start = self.pos;
        let mut terminated = false;
        let closing = if quoted { '"' } else { '>' };
        while let Some(character) = self.peek() {
            if character == closing {
                terminated = true;
                break;
            }
            if character == '\n' {
                break;
            }
            if quoted && character == '\\' {
                // Keep paths literal; backslash is an ordinary path character.
            }
            self.pos += character.len_utf8();
        }
        let path = self.text[path_start..self.pos].trim().to_string();
        if terminated {
            self.pos += 1;
        } else {
            self.report(
                LexMessage::UnterminatedIncludePath { expected },
                Span::new(start, self.pos),
            );
        }
        if path.is_empty() {
            self.report(
                LexMessage::EmptyIncludePath,
                Span::new(path_start, self.pos),
            );
        }

        self.push_token(Token {
            kind: TokenKind::IncludeDirective { path, quoted },
            span: Span::new(start, self.pos),
        });
    }

    fn recover_include(&mut self) {
        while let Some(character) = self.peek() {
            if character == '>' || character == '"' {
                self.pos += 1;
                return;
            }
            if character == '\n' {
                return;
            }
            self.pos += character.len_utf8();
        }
    }

    fn lex_symbol(&mut self) {
        let start = self.pos;
        let Some(character) = self.bump() else {
            return;
        };
        let kind = match character {
            '{' => TokenKind::OpenBrace,
            '}' => TokenKind::CloseBrace,
            '(' => TokenKind::OpenParen,
            ')' => TokenKind::CloseParen,
            '[' => TokenKind::OpenBracket,
            ']' => TokenKind::CloseBracket,
            ';' => TokenKind::Semicolon,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '.' => TokenKind::Dot,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '^' => TokenKind::Caret,
            '~' => TokenKind::Tilde,
            '=' => {
                if self.eat('=') {
                    TokenKind::Equal
                } else {
                    TokenKind::Assign
                }
            }
            '!' => {
                if self.eat('=') {
                    TokenKind::NotEqual
                } else {
                    TokenKind::Bang
                }
            }
            '<' => {
                if self.eat('=') {
                    TokenKind::LessEqual
                } else if self.eat('<') {
                    TokenKind::ShiftLeft
                } else {
                    TokenKind::Less
                }
            }
            '>' => {
                if self.eat('=') {
                    TokenKind::GreaterEqual
                } else if self.eat('>') {
                    TokenKind::ShiftRight
                } else {
                    TokenKind::Greater
                }
            }
            '&' => {
                if self.eat('&') {
                    TokenKind::AndAnd
                } else {
                    TokenKind::Amp
                }
            }
            '|' => {
                if self.eat('|') {
                    TokenKind::OrOr
                } else {
                    TokenKind::Pipe
                }
            }
            _ => {
                self.report(
                    LexMessage::UnexpectedCharacter {
                        character: character.escape_debug().to_string(),
                    },
                    Span::new(start, self.pos),
                );
                return;
            }
        };
        self.push_token(Token {
            kind,
            span: Span::new(start, self.pos),
        });
    }
}

fn is_ident_start(character: char) -> bool {
    character.is_alphabetic() || character == '_'
}

fn is_ident_continue(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::{Locale, SourceFile, Span};

    use super::{decode_source, lex_str, lex_str_with_options, LexOptions, LexOutput, MAX_TOKENS};
    use crate::token::{LanguageMode, TokenKind};

    const FRENCH_REFERENCE: &str = r##"@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentC, texte argumentV[]) {
    definir entier age = 19;
    definir texte nom = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    afficher nom;
    afficher age;

    returner 0;
}
"##;

    const ENGLISH_REFERENCE: &str = r##"@lang en;
#include<lib.eh>

function main(integer argumentC, string argumentV[]) {
    define integer age = 19;
    define string name = "Ansfidine";

    define Pointer<integer> ptr = PointerAddress(age);

    PointerValue(ptr) = 20;

    display name;
    display age;

    return 0;
}
"##;

    fn output(source: &str) -> LexOutput {
        lex_str(source)
    }

    fn tokens(source: &str) -> Vec<TokenKind> {
        let output = output(source);
        assert!(
            output.diagnostics.is_empty(),
            "unexpected diagnostics: {:?}",
            output.diagnostics
        );
        output.tokens.into_iter().map(|token| token.kind).collect()
    }

    fn codes(output: &LexOutput) -> Vec<&'static str> {
        output.diagnostics.iter().map(|d| d.code).collect()
    }

    #[test]
    fn lexes_french_reference_program() {
        let expected = vec![
            TokenKind::LanguageDirective(LanguageMode::French),
            TokenKind::IncludeDirective {
                path: "lib.eh".to_string(),
                quoted: false,
            },
            TokenKind::Function,
            TokenKind::EntryPoint,
            TokenKind::OpenParen,
            TokenKind::TypeInteger,
            TokenKind::Identifier,
            TokenKind::Comma,
            TokenKind::TypeString,
            TokenKind::Identifier,
            TokenKind::OpenBracket,
            TokenKind::CloseBracket,
            TokenKind::CloseParen,
            TokenKind::OpenBrace,
            TokenKind::Define,
            TokenKind::TypeInteger,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::IntegerLiteral {
                text: "19".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Define,
            TokenKind::TypeString,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::StringLiteral {
                value: "Ansfidine".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Define,
            TokenKind::Pointer,
            TokenKind::Less,
            TokenKind::TypeInteger,
            TokenKind::Greater,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::PointerAddress,
            TokenKind::OpenParen,
            TokenKind::Identifier,
            TokenKind::CloseParen,
            TokenKind::Semicolon,
            TokenKind::PointerValue,
            TokenKind::OpenParen,
            TokenKind::Identifier,
            TokenKind::CloseParen,
            TokenKind::Assign,
            TokenKind::IntegerLiteral {
                text: "20".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Display,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Display,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Return,
            TokenKind::IntegerLiteral {
                text: "0".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::CloseBrace,
        ];
        assert_eq!(tokens(FRENCH_REFERENCE), expected);
    }

    #[test]
    fn lexes_english_reference_program() {
        let expected = vec![
            TokenKind::LanguageDirective(LanguageMode::English),
            TokenKind::IncludeDirective {
                path: "lib.eh".to_string(),
                quoted: false,
            },
            TokenKind::Function,
            TokenKind::EntryPoint,
            TokenKind::OpenParen,
            TokenKind::TypeInteger,
            TokenKind::Identifier,
            TokenKind::Comma,
            TokenKind::TypeString,
            TokenKind::Identifier,
            TokenKind::OpenBracket,
            TokenKind::CloseBracket,
            TokenKind::CloseParen,
            TokenKind::OpenBrace,
            TokenKind::Define,
            TokenKind::TypeInteger,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::IntegerLiteral {
                text: "19".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Define,
            TokenKind::TypeString,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::StringLiteral {
                value: "Ansfidine".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Define,
            TokenKind::Pointer,
            TokenKind::Less,
            TokenKind::TypeInteger,
            TokenKind::Greater,
            TokenKind::Identifier,
            TokenKind::Assign,
            TokenKind::PointerAddress,
            TokenKind::OpenParen,
            TokenKind::Identifier,
            TokenKind::CloseParen,
            TokenKind::Semicolon,
            TokenKind::PointerValue,
            TokenKind::OpenParen,
            TokenKind::Identifier,
            TokenKind::CloseParen,
            TokenKind::Assign,
            TokenKind::IntegerLiteral {
                text: "20".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::Display,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Display,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Return,
            TokenKind::IntegerLiteral {
                text: "0".to_string(),
            },
            TokenKind::Semicolon,
            TokenKind::CloseBrace,
        ];
        assert_eq!(tokens(ENGLISH_REFERENCE), expected);
    }

    #[test]
    fn reference_programs_have_identical_token_kinds_after_directive() {
        let french = tokens(FRENCH_REFERENCE);
        let english = tokens(ENGLISH_REFERENCE);
        assert_eq!(french.len(), english.len());
        assert_eq!(
            french[0],
            TokenKind::LanguageDirective(LanguageMode::French)
        );
        assert_eq!(
            english[0],
            TokenKind::LanguageDirective(LanguageMode::English)
        );
        assert_eq!(&french[1..], &english[1..]);
    }

    #[test]
    fn display_and_file_write_keywords_are_distinct() {
        let french = output("@lang fr;\nafficher x;\necrire x;\n");
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        let french_kinds: Vec<&TokenKind> = french.tokens.iter().map(|t| &t.kind).collect();
        assert_eq!(french_kinds[1], &TokenKind::Display);
        assert_eq!(french_kinds[4], &TokenKind::Write);

        let english = output("@lang en;\ndisplay x;\nwrite x;\n");
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        let english_kinds: Vec<&TokenKind> = english.tokens.iter().map(|t| &t.kind).collect();
        assert_eq!(english_kinds[1], &TokenKind::Display);
        assert_eq!(english_kinds[4], &TokenKind::Write);
        assert_ne!(TokenKind::Display, TokenKind::Write);
    }

    #[test]
    fn detects_language_modes() {
        assert_eq!(output("@lang fr;\n").mode, LanguageMode::French);
        assert_eq!(output("@lang en;\n").mode, LanguageMode::English);
    }

    #[test]
    fn missing_directive_reports_error_and_falls_back_to_english() {
        let out = output("function main() { return 0; }\n");
        assert_eq!(codes(&out), vec!["E-L0001"]);
        assert_eq!(out.mode, LanguageMode::English);
        assert_eq!(out.tokens[0].kind, TokenKind::Function);
    }

    #[test]
    fn unsupported_language_tag_is_rejected() {
        let out = output("@lang xx;\nfunction main() { return 0; }\n");
        assert_eq!(codes(&out), vec!["E-L0003"]);
        assert_eq!(out.mode, LanguageMode::English);
        assert_eq!(out.tokens[0].kind, TokenKind::Function);
    }

    #[test]
    fn missing_semicolon_is_reported_and_mode_is_kept() {
        let out = output("@lang fr\nfonction principal() { returner 0; }\n");
        assert_eq!(codes(&out), vec!["E-L0002"]);
        assert_eq!(out.mode, LanguageMode::French);
        assert_eq!(out.tokens[0].kind, TokenKind::Function);
    }

    #[test]
    fn malformed_directive_without_tag_is_reported() {
        let out = output("@lang;\nfunction main() {}\n");
        assert_eq!(codes(&out), vec!["E-L0002"]);
    }

    #[test]
    fn malformed_directive_word_is_reported() {
        let out = output("@language fr;\nfunction main() {}\n");
        assert_eq!(codes(&out), vec!["E-L0002"]);
    }

    #[test]
    fn misplaced_directive_is_rejected() {
        let out = output("function main() { return 0; }\n@lang fr;\n");
        let found = codes(&out);
        assert!(found.contains(&"E-L0001"));
        assert!(found.contains(&"E-L0005"));
    }

    #[test]
    fn duplicate_language_directive_is_rejected() {
        let out = output("@lang fr;\n@lang en;\n");
        assert_eq!(codes(&out), vec!["E-L0005"]);
    }

    #[test]
    fn comments_are_skipped() {
        let source =
            "@lang fr;\n// line comment\n/* block\ncomment */\ndefinir entier x = 1; // trailing\n";
        assert_eq!(
            tokens(source),
            vec![
                TokenKind::LanguageDirective(LanguageMode::French),
                TokenKind::Define,
                TokenKind::TypeInteger,
                TokenKind::Identifier,
                TokenKind::Assign,
                TokenKind::IntegerLiteral {
                    text: "1".to_string(),
                },
                TokenKind::Semicolon,
            ]
        );
    }

    #[test]
    fn unterminated_block_comment_is_reported() {
        let out = output("@lang fr;\n/* never closed\n");
        assert_eq!(codes(&out), vec!["E-L0101"]);
    }

    #[test]
    fn string_escapes_are_decoded() {
        let out = output("@lang en;\ndefine string s = \"a\\nb\\tc\\\\d\\\"e\";\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(out.tokens.iter().any(|token| token.kind
            == TokenKind::StringLiteral {
                value: "a\nb\tc\\d\"e".to_string()
            }));
    }

    #[test]
    fn unknown_escape_is_reported_but_literal_is_kept() {
        let out = output("@lang en;\ndefine string s = \"a\\qb\";\n");
        assert_eq!(codes(&out), vec!["E-L0203"]);
        assert!(out.tokens.iter().any(|token| matches!(
            &token.kind,
            TokenKind::StringLiteral { value } if value == "aqb"
        )));
    }

    #[test]
    fn unterminated_string_at_end_of_line_is_reported() {
        let out = output("@lang en;\ndefine string s = \"abc\n");
        assert_eq!(codes(&out), vec!["E-L0202"]);
    }

    #[test]
    fn unterminated_string_at_end_of_file_is_reported() {
        let out = output("@lang en;\ndefine string s = \"abc");
        assert_eq!(codes(&out), vec!["E-L0201"]);
    }

    #[test]
    fn escape_at_end_of_file_is_reported() {
        let out = output("@lang en;\ndefine string s = \"abc\\");
        assert_eq!(codes(&out), vec!["E-L0201"]);
    }

    #[test]
    fn character_literals_are_decoded() {
        let out = output("@lang en;\ndefine character c = 'A';\ndefine character n = '\\n';\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        let characters: Vec<char> = out
            .tokens
            .iter()
            .filter_map(|token| match &token.kind {
                TokenKind::CharacterLiteral { value } => Some(*value),
                _ => None,
            })
            .collect();
        assert_eq!(characters, vec!['A', '\n']);
    }

    #[test]
    fn empty_character_literal_is_reported() {
        let out = output("@lang en;\ndefine character c = '';\n");
        assert_eq!(codes(&out), vec!["E-L0204"]);
    }

    #[test]
    fn multi_character_literal_is_reported() {
        let out = output("@lang en;\ndefine character c = 'ab';\n");
        assert_eq!(codes(&out), vec!["E-L0205"]);
    }

    #[test]
    fn unterminated_character_literal_is_reported() {
        let out = output("@lang en;\ndefine character c = 'a\n");
        assert_eq!(codes(&out), vec!["E-L0206"]);
    }

    #[test]
    fn escape_at_end_of_file_in_character_literal_is_reported() {
        let out = output("@lang en;\ndefine character c = '\\");
        assert_eq!(codes(&out), vec!["E-L0206"]);
    }

    #[test]
    fn numbers_are_classified() {
        let out = output(
            "@lang en;\ndefine integer a = 42;\ndefine decimal b = 3.14;\ndefine decimal c = 19.;\ndefine double d = 1e9;\ndefine double e = 1.5E-3;\n",
        );
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        let integers: Vec<&str> = out
            .tokens
            .iter()
            .filter_map(|token| match &token.kind {
                TokenKind::IntegerLiteral { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        let floats: Vec<&str> = out
            .tokens
            .iter()
            .filter_map(|token| match &token.kind {
                TokenKind::FloatLiteral { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(integers, vec!["42", "19"]);
        assert_eq!(floats, vec!["3.14", "1e9", "1.5E-3"]);
    }

    #[test]
    fn huge_integer_literal_is_one_token() {
        let digits = "9".repeat(400);
        let source = format!("@lang en;\ndefine integer x = {digits};\n");
        let out = output(&source);
        assert!(out.diagnostics.is_empty());
        let literals: Vec<&str> = out
            .tokens
            .iter()
            .filter_map(|token| match &token.kind {
                TokenKind::IntegerLiteral { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(literals, vec![digits.as_str()]);
    }

    #[test]
    fn unexpected_characters_are_reported_with_spans() {
        let out = output("@lang en;\ndefine integer a = 1 ? 2;\n");
        assert_eq!(codes(&out), vec!["E-L0100"]);
        let span = out.diagnostics.as_slice()[0].span.expect("span");
        assert_eq!(span, Span::new(31, 32));
    }

    #[test]
    fn all_errors_are_reported() {
        let out = output("@lang en;\n? ? ?\n");
        assert_eq!(codes(&out), vec!["E-L0100", "E-L0100", "E-L0100"]);
    }

    #[test]
    fn quoted_project_imports_are_lexed_with_spaces_and_unicode() {
        let english = output("@lang en;\n#include \"sub dir/café.eh\"\n");
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert_eq!(
            english.tokens[1].kind,
            TokenKind::IncludeDirective {
                path: "sub dir/café.eh".to_string(),
                quoted: true,
            }
        );
        let french = output("@lang fr;\n#inclure \"calcul.eh\"\n");
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert_eq!(
            french.tokens[1].kind,
            TokenKind::IncludeDirective {
                path: "calcul.eh".to_string(),
                quoted: true,
            }
        );
    }

    #[test]
    fn include_directive_is_bilingual() {
        let french = output("@lang fr;\n#inclure<lib.eh>\n");
        let english = output("@lang en;\n#include<lib.eh>\n");
        assert!(french.diagnostics.is_empty());
        assert!(english.diagnostics.is_empty());
        assert_eq!(
            french.tokens[1].kind,
            TokenKind::IncludeDirective {
                path: "lib.eh".to_string(),
                quoted: false,
            }
        );
        assert_eq!(english.tokens[1].kind, french.tokens[1].kind);
    }

    #[test]
    fn include_path_is_trimmed() {
        let out = output("@lang en;\n#include <  lib.eh  >\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(
            out.tokens[1].kind,
            TokenKind::IncludeDirective {
                path: "lib.eh".to_string(),
                quoted: false,
            }
        );
    }

    #[test]
    fn include_with_wrong_mode_keyword_is_reported() {
        let out = output("@lang en;\n#inclure<lib.eh>\n");
        assert_eq!(codes(&out), vec!["E-L0110"]);
    }

    #[test]
    fn include_without_angle_brackets_is_reported() {
        let out = output("@lang en;\n#include lib.eh\n");
        assert_eq!(codes(&out), vec!["E-L0111"]);
    }

    #[test]
    fn unterminated_include_path_is_reported() {
        let out = output("@lang en;\n#include<lib.eh\n");
        assert_eq!(codes(&out), vec!["E-L0112"]);
    }

    #[test]
    fn unterminated_include_at_end_of_file_is_reported() {
        let out = output("@lang en;\n#include<lib");
        assert_eq!(codes(&out), vec!["E-L0112"]);
    }

    #[test]
    fn empty_include_path_is_reported() {
        let out = output("@lang en;\n#include<>\n");
        assert_eq!(codes(&out), vec!["E-L0113"]);
    }

    #[test]
    fn identifiers_accept_unicode_letters() {
        let out = output("@lang fr;\ndefinir entier prénom = 1;\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(out
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::Identifier));
    }

    #[test]
    fn keyword_case_and_accents_are_significant() {
        let source = "@lang fr;\nFonction principal; pointeur; Pointeur; caractere; caractère;\n";
        let out = output(source);
        assert!(out.diagnostics.is_empty());
        let kinds: Vec<&TokenKind> = out.tokens.iter().map(|token| &token.kind).collect();
        assert_eq!(kinds[1], &TokenKind::Identifier);
        assert_eq!(kinds[2], &TokenKind::EntryPoint);
        assert_eq!(kinds[4], &TokenKind::Identifier);
        assert_eq!(kinds[6], &TokenKind::Pointer);
        assert_eq!(kinds[8], &TokenKind::TypeCharacter);
        assert_eq!(kinds[10], &TokenKind::Identifier);
    }

    #[test]
    fn cross_mode_keywords_are_identifiers() {
        let out = output("@lang en;\nfonction x = 1;\ndefine integer y = 2;\n");
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens[1].kind, TokenKind::Identifier);
    }

    #[test]
    fn nested_pointer_closers_lex_as_shift_right() {
        // The parser must split `ShiftRight` in type position; this test locks
        // the lexer-side contract (ADR-005, OQ-16).
        let out = output("@lang en;\ndefine Pointer<Pointer<integer>> p = q;\n");
        assert!(out.diagnostics.is_empty());
        assert!(out
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::ShiftRight));
    }

    #[test]
    fn crlf_sources_are_supported() {
        let out = output("@lang fr;\r\nfonction principal() {\r\n    returner 0;\r\n}\r\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(out.mode, LanguageMode::French);
        assert_eq!(out.tokens[1].kind, TokenKind::Function);
    }

    #[test]
    fn crlf_error_positions_are_correct() {
        let out = output("@lang en;\r\n?");
        assert_eq!(codes(&out), vec!["E-L0100"]);
        let source = SourceFile::new("test.e", "@lang en;\r\n?");
        let span = out.diagnostics.as_slice()[0].span.expect("span");
        assert_eq!(source.line_col(span.start), (2, 1));
    }

    #[test]
    fn unicode_error_positions_are_character_based() {
        let source_text = "@lang en;\ndefine string s = \"é😀\"; ?\n";
        let out = output(source_text);
        assert_eq!(codes(&out), vec!["E-L0100"]);
        let source = SourceFile::new("test.e", source_text);
        let span = out.diagnostics.as_slice()[0].span.expect("span");
        assert_eq!(source.line_col(span.start), (2, 25));
    }

    #[test]
    fn bom_is_ignored() {
        let out = output("\u{feff}@lang fr;\ndefinir entier x = 1;\u{feff}\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(
            out.tokens[0].kind,
            TokenKind::LanguageDirective(LanguageMode::French)
        );
    }

    #[test]
    fn empty_file_reports_missing_directive() {
        let out = output("");
        assert_eq!(codes(&out), vec!["E-L0001"]);
        assert!(out.tokens.is_empty());
    }

    #[test]
    fn comments_only_file_reports_missing_directive() {
        let out = output("// only a comment\n");
        assert_eq!(codes(&out), vec!["E-L0001"]);
    }

    #[test]
    fn token_spans_track_positions() {
        let out = output("@lang fr;\ndefinir entier âge = 19;\n");
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens[1].span, Span::new(10, 17));
        let age = out
            .tokens
            .iter()
            .find(|token| token.kind == TokenKind::Identifier)
            .expect("identifier");
        assert_eq!(age.span, Span::new(25, 29));
    }

    // --- Bilingual diagnostics -------------------------------------------

    #[test]
    fn french_sources_get_french_diagnostics() {
        let out = output("@lang fr;\ndefinir entier x = 1 ? 2;\n");
        assert_eq!(codes(&out), vec!["E-L0100"]);
        assert!(
            out.diagnostics.as_slice()[0]
                .message
                .contains("caractère inattendu"),
            "{}",
            out.diagnostics.as_slice()[0].message
        );
    }

    #[test]
    fn english_sources_get_english_diagnostics() {
        let out = output("@lang en;\ndefine integer x = 1 ? 2;\n");
        assert_eq!(codes(&out), vec!["E-L0100"]);
        assert!(
            out.diagnostics.as_slice()[0]
                .message
                .contains("unexpected character"),
            "{}",
            out.diagnostics.as_slice()[0].message
        );
    }

    #[test]
    fn equivalent_errors_keep_identical_spans() {
        let french = output("@lang fr;\n?\n");
        let english = output("@lang en;\n?\n");
        assert_eq!(
            french.diagnostics.as_slice()[0].span,
            english.diagnostics.as_slice()[0].span
        );
        assert_ne!(
            french.diagnostics.as_slice()[0].message,
            english.diagnostics.as_slice()[0].message
        );
    }

    #[test]
    fn explicit_locale_applies_when_directive_is_missing() {
        let french = lex_str_with_options(
            "function main() {}\n",
            LexOptions {
                diagnostic_locale: Locale::French,
            },
        );
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("directive de langue manquante"));
        assert_eq!(french.diagnostic_locale, Locale::French);

        let english = output("function main() {}\n");
        assert!(english.diagnostics.as_slice()[0]
            .message
            .contains("missing language directive"));
    }

    #[test]
    fn unsupported_tag_uses_explicit_locale() {
        let french = lex_str_with_options(
            "@lang de;\nfunction main() {}\n",
            LexOptions {
                diagnostic_locale: Locale::French,
            },
        );
        assert_eq!(codes(&french), vec!["E-L0003"]);
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("non prise en charge"));
    }

    #[test]
    fn unknown_escape_renders_localized_suggestion() {
        let french = output("@lang fr;\ndefinir texte s = \"a\\qb\";\n");
        assert!(french.diagnostics.as_slice()[0]
            .notes
            .iter()
            .any(|note| note.contains("séquences prises en charge")));
        let english = output("@lang en;\ndefine string s = \"a\\qb\";\n");
        assert!(english.diagnostics.as_slice()[0]
            .notes
            .iter()
            .any(|note| note.contains("supported escapes")));
    }

    #[test]
    fn decode_source_accepts_valid_utf8() {
        let text = decode_source(vec![b'@', b'l', b'a', b'n', b'g'], Locale::English)
            .expect("valid UTF-8");
        assert_eq!(text, "@lang");
    }

    #[test]
    fn decode_source_rejects_invalid_utf8_with_localized_message() {
        let english = decode_source(vec![b'a', 0xFF], Locale::English).expect_err("invalid UTF-8");
        assert_eq!(english.code, "E-L0004");
        assert!(english.message.contains("not valid UTF-8"));
        assert!(english.span.is_none());

        let french = decode_source(vec![b'a', 0xFF], Locale::French).expect_err("invalid UTF-8");
        assert!(french.message.contains("UTF-8 valide"));
    }

    #[test]
    fn null_spellings_are_exact_and_case_sensitive() {
        let french = output(
            "@lang fr;\nfonction principal() { definir Pointeur<entier> p = nul; returner 0; }\n",
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert!(french
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::Null));

        let english =
            output("@lang en;\nfunction main() { define Pointer<integer> p = null; return 0; }\n");
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert!(english
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::Null));

        for spelling in ["Null", "NUL", "Nul"] {
            let source = format!(
                "@lang en;\nfunction main() {{ define integer {spelling} = 1; return 0; }}\n"
            );
            let out = output(&source);
            assert!(
                out.diagnostics.is_empty(),
                "{spelling}: {:?}",
                out.diagnostics
            );
            assert!(
                out.tokens
                    .iter()
                    .any(|token| token.kind == TokenKind::Identifier),
                "{spelling} must remain an identifier"
            );
        }

        let wrong_mode = output(
            "@lang fr;\nfonction principal() { definir Pointeur<entier> p = null; returner 0; }\n",
        );
        assert!(!wrong_mode
            .tokens
            .iter()
            .any(|token| token.kind == TokenKind::Null));
    }

    #[test]
    fn token_limit_is_reported_without_unbounded_growth() {
        let mut source = String::from("@lang en;\n");
        for _ in 0..=MAX_TOKENS {
            source.push_str("a ");
        }
        let out = lex_str(&source);
        assert!(out
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-L0114"));
        assert_eq!(out.tokens.len(), MAX_TOKENS);
    }

    #[test]
    fn hostile_inputs_do_not_panic() {
        let mut inputs = vec![
            "\0".to_string(),
            "/*".to_string(),
            "/*/".to_string(),
            "\"".to_string(),
            "'".to_string(),
            "\\".to_string(),
            "@".to_string(),
            "@lang".to_string(),
            "@lang fr".to_string(),
            "@lang fr;".to_string(),
            "@lang fr;\n@lang en;".to_string(),
            "#".to_string(),
            "#include".to_string(),
            "#include<".to_string(),
            "\u{feff}@lang fr;\n".to_string(),
            "é😀".to_string(),
            "a".repeat(10_000),
            "9".repeat(10_000),
        ];
        inputs.push(String::from("/* ") + &"x".repeat(5_000));
        for input in inputs {
            let _ = lex_str(&input);
        }
    }
}
