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
//! Lexical defaults that are not yet frozen in the specification (comments,
//! escapes, identifiers) are recorded in ADR-009 and must be approved or
//! amended by the project owner.

use ec_diagnostics::{Diagnostic, Diagnostics, SourceFile, Span};

use crate::keywords::lookup;
use crate::token::{LanguageMode, Token, TokenKind};

/// Result of lexing one source file.
#[derive(Debug)]
pub struct LexOutput {
    /// Language mode selected by the directive (English fallback on error).
    pub mode: LanguageMode,
    /// Tokens in source order, including the language directive token.
    pub tokens: Vec<Token>,
    /// Lexical diagnostics.
    pub diagnostics: Diagnostics,
}

/// Lex a source file.
pub fn lex(source: &SourceFile) -> LexOutput {
    Lexer::new(source.text()).run()
}

/// Lex a string slice. Convenience for tests and tooling.
pub fn lex_str(text: &str) -> LexOutput {
    Lexer::new(text).run()
}

struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    mode: LanguageMode,
    tokens: Vec<Token>,
    diagnostics: Diagnostics,
}

impl<'a> Lexer<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            pos: 0,
            mode: LanguageMode::English,
            tokens: Vec::new(),
            diagnostics: Diagnostics::new(),
        }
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

    fn error(&mut self, code: &'static str, message: impl Into<String>, span: Span) {
        self.diagnostics
            .push(Diagnostic::error(code, message, span));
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
                    self.error(
                        "E-L0101",
                        "unterminated block comment: expected `*/` before end of file",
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
    /// accepted program.
    fn lex_language_directive(&mut self) {
        let start = self.pos;
        let looks_like_directive = self.starts_with("@lang")
            && !matches!(self.peek_nth(5), Some(character) if is_ident_continue(character));

        if !looks_like_directive {
            if self.starts_with("@") {
                self.error(
                    "E-L0002",
                    "malformed language directive: expected `@lang fr;` or `@lang en;`",
                    Span::new(start, (start + 5).min(self.text.len())),
                );
                self.recover_directive();
            } else {
                self.error(
                    "E-L0001",
                    "missing language directive: every source file must begin with `@lang fr;` or `@lang en;`",
                    Span::empty(start),
                );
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
                if semicolon {
                    self.tokens.push(Token {
                        kind: TokenKind::LanguageDirective(mode),
                        span: directive_span,
                    });
                } else {
                    self.error(
                        "E-L0002",
                        format!("malformed language directive: missing `;` after `@lang {tag}`"),
                        directive_span,
                    );
                    self.recover_directive();
                }
            }
            "" => {
                self.error(
                    "E-L0002",
                    "malformed language directive: expected a language tag (`fr` or `en`) after `@lang`",
                    directive_span,
                );
                if !semicolon {
                    self.recover_directive();
                }
            }
            other => {
                self.error(
                    "E-L0003",
                    format!("unsupported language tag `{other}`: expected `fr` or `en`"),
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
            self.error(
                "E-L0005",
                "misplaced language directive: `@lang` is only allowed once, at the beginning of the file",
                Span::new(start, self.pos),
            );
            self.recover_directive();
        } else {
            self.pos += 1;
            self.error(
                "E-L0102",
                "unexpected character `@`; language directives look like `@lang fr;` or `@lang en;`",
                Span::new(start, self.pos),
            );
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
        self.tokens.push(Token { kind, span });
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
        let text = self.text[start..self.pos].to_string();
        let kind = if is_float {
            TokenKind::FloatLiteral { text }
        } else {
            TokenKind::IntegerLiteral { text }
        };
        self.tokens.push(Token {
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
                    self.error(
                        "E-L0201",
                        "unterminated string literal: missing closing `\"`",
                        Span::new(start, self.pos),
                    );
                    break;
                }
                Some('\n') => {
                    self.error(
                        "E-L0202",
                        "unterminated string literal: missing closing `\"` before end of line",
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
                            self.error(
                                "E-L0201",
                                "unterminated string literal: missing closing `\"`",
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
                                    self.error(
                                        "E-L0203",
                                        format!(
                                            "unknown escape sequence `\\{}`; supported escapes are `\\n`, `\\t`, `\\r`, `\\\\`, `\\\"`, `\\'` and `\\0`",
                                            other.escape_debug()
                                        ),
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
        self.tokens.push(Token {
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
                self.error(
                    "E-L0206",
                    "unterminated character literal: missing closing `'`",
                    Span::new(start, self.pos),
                );
            }
            Some('\n') => {
                self.error(
                    "E-L0206",
                    "unterminated character literal: missing closing `'` before end of line",
                    Span::new(start, self.pos),
                );
            }
            Some('\'') => {
                self.pos += 1;
                self.error(
                    "E-L0204",
                    "empty character literal: expected exactly one character between quotes",
                    Span::new(start, self.pos),
                );
            }
            Some('\\') => {
                let escape_start = self.pos;
                self.pos += 1;
                match self.peek() {
                    None => {
                        self.error(
                            "E-L0206",
                            "unterminated character literal: missing closing `'`",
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
                                self.error(
                                    "E-L0203",
                                    format!("unknown escape sequence `\\{}`", other.escape_debug()),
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
                    self.error(
                        "E-L0206",
                        "unterminated character literal: missing closing `'` before end of line",
                        Span::new(start, self.pos),
                    );
                }
                None => {
                    self.error(
                        "E-L0206",
                        "unterminated character literal: missing closing `'`",
                        Span::new(start, self.pos),
                    );
                }
                Some(_) => {
                    self.error(
                        "E-L0205",
                        "character literal must contain exactly one character",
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

        self.tokens.push(Token {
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
        let word_start = self.pos;
        let word = self.take_word();
        let expected = match self.mode {
            LanguageMode::French => "inclure",
            LanguageMode::English => "include",
        };

        if word != expected {
            if word.is_empty() {
                self.error(
                    "E-L0110",
                    format!("expected `#{expected}` after `#`"),
                    Span::new(start, word_start),
                );
            } else {
                self.error(
                    "E-L0110",
                    format!(
                        "expected `#{expected}` in {} mode, found `#{word}`",
                        self.mode.display_name()
                    ),
                    Span::new(start, self.pos),
                );
            }
            self.recover_include();
            return;
        }

        self.skip_hspace();
        if !self.eat('<') {
            self.error(
                "E-L0111",
                format!("expected `<` after `#{expected}` (for example `#{expected}<lib.eh>`)"),
                Span::new(start, self.pos),
            );
            self.recover_include();
            return;
        }

        let path_start = self.pos;
        let mut terminated = false;
        while let Some(character) = self.peek() {
            if character == '>' {
                terminated = true;
                break;
            }
            if character == '\n' {
                break;
            }
            self.pos += character.len_utf8();
        }
        let path = self.text[path_start..self.pos].trim().to_string();
        if terminated {
            self.pos += 1; // '>'
        } else {
            self.error(
                "E-L0112",
                format!("unterminated `#{expected}` include path: missing `>`"),
                Span::new(start, self.pos),
            );
        }
        if path.is_empty() {
            self.error(
                "E-L0113",
                "include path must not be empty",
                Span::new(path_start, self.pos),
            );
        }

        self.tokens.push(Token {
            kind: TokenKind::IncludeDirective { path },
            span: Span::new(start, self.pos),
        });
    }

    fn recover_include(&mut self) {
        while let Some(character) = self.peek() {
            if character == '>' {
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
                self.error(
                    "E-L0100",
                    format!("unexpected character `{}`", character.escape_debug()),
                    Span::new(start, self.pos),
                );
                return;
            }
        };
        self.tokens.push(Token {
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
    use ec_diagnostics::Span;

    use super::{lex_str, LexOutput};
    use crate::token::{LanguageMode, TokenKind};

    const FRENCH_REFERENCE: &str = r##"@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentA, texte argumentB[]) {
    definir entier age = 19;
    definir texte nom = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    ecrire nom;
    ecrire age;

    returner 0;
}
"##;

    const ENGLISH_REFERENCE: &str = r##"@lang en;
#include<lib.eh>

function main(integer argumentA, string argumentB[]) {
    define integer age = 19;
    define string name = "Ansfidine";

    define Pointer<integer> ptr = PointerAddress(age);

    PointerValue(ptr) = 20;

    write name;
    write age;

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
            TokenKind::Write,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Write,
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
            TokenKind::Write,
            TokenKind::Identifier,
            TokenKind::Semicolon,
            TokenKind::Write,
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
    fn numbers_are_classified() {
        let out = output(
            "@lang en;\ndefine integer a = 42;\ndefine decimal b = 3.14;\ndefine decimal c = 19.;\n",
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
        assert_eq!(floats, vec!["3.14"]);
    }

    #[test]
    fn unexpected_characters_are_reported_with_spans() {
        let out = output("@lang en;\ndefine integer a = 1 ? 2;\n");
        assert_eq!(codes(&out), vec!["E-L0100"]);
        let span = out.diagnostics.as_slice()[0].span.expect("span");
        assert_eq!(span, Span::new(31, 32));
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
                path: "lib.eh".to_string()
            }
        );
        assert_eq!(english.tokens[1].kind, french.tokens[1].kind);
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
    fn cross_mode_keywords_are_identifiers() {
        let out = output("@lang en;\nfonction x = 1;\ndefine integer y = 2;\n");
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens[1].kind, TokenKind::Identifier);
    }

    #[test]
    fn crlf_sources_are_supported() {
        let out = output("@lang fr;\r\nfonction principal() {\r\n    returner 0;\r\n}\r\n");
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert_eq!(out.mode, LanguageMode::French);
        assert_eq!(out.tokens[1].kind, TokenKind::Function);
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
}
