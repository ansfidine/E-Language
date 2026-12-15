//! Recursive-descent parser for E Language.
//!
//! Implemented scope:
//! - program, include, function and entry-point declarations,
//! - typed variables, assignment, display, return, conditionals and loops,
//! - arithmetic, relational, equality and logical expressions,
//! - break/continue, integer/float/boolean/character/string/null literals,
//! - pointer types (`Pointer<T>`) and the approved pointer intrinsics,
//! - arrays, structures, named initializers and simplified range loops,
//! - source spans and syntax error recovery.
//!
//! Switch, bitwise operators and other deferred forms are rejected explicitly
//! with dedicated localized diagnostics, never silently accepted.
//!
//! Nested pointer types such as `Pointer<Pointer<integer>>` end with `>>`,
//! which the lexer emits as one `ShiftRight` token. In type position the parser
//! splits it into two closing `>` tokens with adjusted spans (ADR-005, OQ-16).

use ec_ast::{
    ArrayDimension, AssignStmt, AssignTarget, BinaryOp, Block, BreakStmt, ContinueStmt, DefineStmt,
    DisplayStmt, DoWhileStmt, ElseBranch, Expr, ExternalBlock, ExternalFunctionDecl, FieldDecl,
    ForInitializer, ForStmt, FunctionDecl, IfStmt, IncludeDecl, Item, LoopCounterDecl, NamedField,
    Param, Program, PrototypeDecl, ReturnStmt, SimplifiedLoopStmt, Stmt, StructDecl, TypeKind,
    TypeRef, UnaryOp, WhileStmt,
};
use ec_diagnostics::{Diagnostics, Locale, Span};
use ec_lexer::{keywords, ContextualIdentity, LanguageMode, Token, TokenKind};

use crate::messages::{describe_token, ExpectedWhat, ParserMessage};

/// Maximum combined nesting depth for expressions, types and blocks.
///
/// The parser is recursive; this guard turns stack exhaustion into a stable
/// localized diagnostic (`E-P0110`) instead of a crash.
const MAX_NESTING_DEPTH: usize = 96;

/// Maximum operators in one binary chain and elements in one initializer list.
/// These caps keep AST construction and later traversal bounded.
const MAX_BINARY_CHAIN: usize = 256;
const MAX_INITIALIZER_ELEMENTS: usize = 4096;
const MAX_FUNCTION_PARAMETERS: usize = 1024;
const MAX_STRUCT_FIELDS: usize = 4096;

/// Result of parsing a token stream.
#[derive(Debug)]
pub struct ParseOutput {
    /// Parsed program; may be partial when syntax errors were recovered.
    pub program: Program,
    /// Syntax diagnostics.
    pub diagnostics: Diagnostics,
}

/// Parse a token stream produced by `ec-lexer`.
///
/// `source` must be the same text the tokens were lexed from; identifier names
/// are recovered from token spans.
pub fn parse(
    source: &str,
    tokens: Vec<Token>,
    language: LanguageMode,
    diagnostic_locale: Locale,
) -> ParseOutput {
    Parser::new(source, tokens, language, diagnostic_locale).run()
}

struct Parser<'s> {
    source: &'s str,
    tokens: Vec<Token>,
    index: usize,
    depth: usize,
    language: LanguageMode,
    locale: Locale,
    items: Vec<Item>,
    diagnostics: Diagnostics,
}

impl<'s> Parser<'s> {
    fn new(source: &'s str, tokens: Vec<Token>, language: LanguageMode, locale: Locale) -> Self {
        Self {
            source,
            tokens,
            index: 0,
            depth: 0,
            language,
            locale,
            items: Vec::new(),
            diagnostics: Diagnostics::new(),
        }
    }

    fn run(mut self) -> ParseOutput {
        // A leading directive establishes the mode in the lexer; skip it here.
        while matches!(
            self.peek().map(|token| &token.kind),
            Some(TokenKind::LanguageDirective(_))
        ) {
            self.bump();
        }
        while !self.at_end() {
            let before = self.index;
            self.parse_item();
            if self.index == before {
                self.bump();
            }
        }
        ParseOutput {
            program: Program {
                language: self.language,
                items: self.items,
            },
            diagnostics: self.diagnostics,
        }
    }

    // --- Token helpers -----------------------------------------------------

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.index)
    }

    fn peek_kind_at(&self, offset: usize) -> Option<&TokenKind> {
        self.tokens
            .get(self.index + offset)
            .map(|token| &token.kind)
    }

    fn at_end(&self) -> bool {
        self.index >= self.tokens.len()
    }

    fn bump(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.index).cloned();
        if token.is_some() {
            self.index += 1;
        }
        token
    }

    fn check(&self, kind: &TokenKind) -> bool {
        self.peek()
            .map(|token| &token.kind == kind)
            .unwrap_or(false)
    }

    fn peek_span(&self) -> Span {
        self.peek()
            .map(|token| token.span)
            .unwrap_or_else(|| self.eof_span())
    }

    fn eof_span(&self) -> Span {
        Span::empty(self.tokens.last().map(|token| token.span.end).unwrap_or(0))
    }

    fn text(&self, span: Span) -> &'s str {
        self.source.get(span.start..span.end).unwrap_or("")
    }

    fn report(&mut self, message: ParserMessage, span: Span) {
        let diagnostic = message.to_diagnostic(self.locale, span);
        self.diagnostics.push(diagnostic);
    }

    fn describe_here(&self) -> String {
        describe_token(
            self.locale,
            self.language,
            self.peek().map(|token| &token.kind),
        )
    }

    /// Enter one nesting level or report `E-P0110` at the limit.
    fn enter_nesting(&mut self) -> bool {
        if self.depth >= MAX_NESTING_DEPTH {
            let span = self.peek_span();
            self.report(ParserMessage::NestingTooDeep, span);
            return false;
        }
        self.depth += 1;
        true
    }

    fn keyword_spelling(&self) -> String {
        self.peek()
            .and_then(|token| keywords::spelling(self.language, &token.kind))
            .unwrap_or("?")
            .to_string()
    }

    /// The current identifier and the officially specified keyword spelling it
    /// differs from only by capitalization, if any.
    fn keyword_variant(&self) -> Option<(&'static str, String)> {
        let token = self.peek()?;
        if !matches!(token.kind, TokenKind::Identifier) {
            return None;
        }
        let word = self.text(token.span);
        keywords::case_variant(self.language, word).map(|expected| (expected, word.to_string()))
    }

    fn report_keyword_variant(&mut self) -> bool {
        let Some((expected, found)) = self.keyword_variant() else {
            return false;
        };
        let span = self.peek_span();
        self.report(
            ParserMessage::IncorrectKeywordCapitalization {
                found,
                expected: expected.to_string(),
            },
            span,
        );
        self.bump();
        true
    }

    fn report_keyword_variant_matching(&mut self, kind: &TokenKind) -> bool {
        let Some(expected_spelling) = keywords::spelling(self.language, kind) else {
            return false;
        };
        let Some((expected, _)) = self.keyword_variant() else {
            return false;
        };
        if expected != expected_spelling {
            return false;
        }
        self.report_keyword_variant();
        true
    }

    /// A statement beginning with an identifier is an assignment when the next
    /// token is `=`, `[` or `.`. Such identifiers are legitimate names even
    /// when they resemble a keyword with different capitalization.
    fn statement_starts_like_assignment(&self) -> bool {
        matches!(
            self.peek_kind_at(1),
            Some(TokenKind::Assign | TokenKind::OpenBracket | TokenKind::Dot)
        )
    }

    fn expected(&mut self, what: ExpectedWhat) {
        let found = self.describe_here();
        let span = self.peek_span();
        self.report(ParserMessage::Expected { what, found }, span);
    }

    fn expect(&mut self, kind: TokenKind, what: ExpectedWhat) -> Option<Token> {
        if self.check(&kind) {
            self.bump()
        } else {
            if let Some(expected_spelling) = keywords::spelling(self.language, &kind) {
                if self
                    .keyword_variant()
                    .map(|(expected, _)| expected == expected_spelling)
                    .unwrap_or(false)
                {
                    self.report_keyword_variant();
                    return None;
                }
            }
            self.expected(what);
            None
        }
    }

    fn expect_identifier(&mut self, what: ExpectedWhat) -> Option<(String, Span)> {
        if self.check(&TokenKind::Identifier) {
            let token = self.bump()?;
            Some((self.text(token.span).to_string(), token.span))
        } else {
            self.expected(what);
            None
        }
    }

    // --- Error recovery ---------------------------------------------------

    /// Skip to the end of the current statement (`;` consumed) or stop before
    /// a closing brace / end of file.
    fn synchronize_statement(&mut self) {
        while let Some(kind) = self.peek().map(|token| token.kind.clone()) {
            match kind {
                TokenKind::Semicolon => {
                    self.bump();
                    return;
                }
                TokenKind::CloseBrace => return,
                _ => {
                    self.bump();
                }
            }
        }
    }

    /// Skip to the next top-level item.
    fn synchronize_item(&mut self) {
        while let Some(kind) = self.peek().map(|token| token.kind.clone()) {
            match kind {
                TokenKind::Function
                | TokenKind::IncludeDirective { .. }
                | TokenKind::LanguageDirective(_) => return,
                _ => {
                    self.bump();
                }
            }
        }
    }

    // --- Items ------------------------------------------------------------

    fn parse_item(&mut self) {
        let Some(kind) = self.peek().map(|token| token.kind.clone()) else {
            return;
        };
        match kind {
            TokenKind::LanguageDirective(_) => {
                self.bump();
            }
            TokenKind::IncludeDirective { path, quoted } => {
                let Some(token) = self.bump() else { return };
                self.items.push(Item::Include(IncludeDecl {
                    path,
                    quoted,
                    span: token.span,
                }));
            }
            TokenKind::Struct => {
                if let Some(declaration) = self.parse_struct() {
                    self.items.push(Item::Struct(declaration));
                }
            }
            TokenKind::Identifier if self.external_block_ahead() => {
                if let Some(block) = self.parse_external_block() {
                    self.items.push(Item::ExternalBlock(block));
                }
            }
            TokenKind::Function => {
                if let Some(item) = self.parse_function() {
                    self.items.push(item);
                }
            }
            TokenKind::Define => {
                self.report(
                    ParserMessage::UnsupportedTopLevelDeclaration,
                    self.peek_span(),
                );
                self.synchronize_item();
            }
            _ => {
                if self.report_keyword_variant() {
                    self.synchronize_item();
                    return;
                }
                let found = self.describe_here();
                let span = self.peek_span();
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::Item,
                        found,
                    },
                    span,
                );
                self.synchronize_item();
            }
        }
    }

    fn external_block_ahead(&self) -> bool {
        let external = match self.language {
            LanguageMode::French => "externe",
            LanguageMode::English => "extern",
        };
        self.peek()
            .filter(|token| token.kind == TokenKind::Identifier)
            .map(|token| self.text(token.span) == external)
            .unwrap_or(false)
            && matches!(self.peek_kind_at(1), Some(TokenKind::StringLiteral { .. }))
    }

    fn parse_external_block(&mut self) -> Option<ExternalBlock> {
        let start = self.bump()?.span;
        let abi_span = self.peek_span();
        let abi = match self.peek().map(|token| token.kind.clone()) {
            Some(TokenKind::StringLiteral { value }) => {
                self.bump();
                value
            }
            _ => {
                let found = self.describe_here();
                self.report(ParserMessage::ExternalAbiInvalid { found }, abi_span);
                self.synchronize_item();
                return None;
            }
        };
        if abi != "C" {
            self.report(
                ParserMessage::ExternalAbiInvalid {
                    found: format!("\"{abi}\""),
                },
                abi_span,
            );
        }
        self.expect(TokenKind::OpenBrace, ExpectedWhat::OpenBrace)?;
        let mut functions = Vec::new();
        while !self.at_end() && !self.check(&TokenKind::CloseBrace) {
            if !self.check(&TokenKind::Function) {
                let found = self.describe_here();
                let span = self.peek_span();
                self.report(ParserMessage::ExternalFunctionExpected { found }, span);
                while !self.at_end() && !self.check(&TokenKind::CloseBrace) {
                    self.bump();
                }
                break;
            }
            let function_start = self.bump()?.span;
            let return_type = self.parse_type()?;
            if self.check(&TokenKind::OpenBracket) {
                let found = "array return type".to_string();
                self.report(
                    ParserMessage::ExternalAbiInvalid { found },
                    self.peek_span(),
                );
                self.synchronize_item();
                return None;
            }
            let (name, name_span) = self.expect_identifier(ExpectedWhat::FunctionName)?;
            if !self.check(&TokenKind::OpenParen) {
                let found = self.describe_here();
                let span = self.peek_span();
                self.report(
                    ParserMessage::ExternalAbiInvalid {
                        found: format!("expected `(`, found {found}"),
                    },
                    span,
                );
                self.synchronize_item();
                return None;
            }
            self.bump();
            let Some(params) = self.parse_params() else {
                self.synchronize_item();
                return None;
            };
            let alias_word = match self.language {
                LanguageMode::French => "symbole",
                LanguageMode::English => "symbol",
            };
            let mut native_symbol = None;
            let mut native_symbol_span = None;
            if self
                .peek()
                .filter(|token| token.kind == TokenKind::Identifier)
                .map(|token| self.text(token.span) == alias_word)
                .unwrap_or(false)
            {
                self.bump();
                let span = self.peek_span();
                match self.peek().map(|token| token.kind.clone()) {
                    Some(TokenKind::StringLiteral { value }) => {
                        self.bump();
                        native_symbol = Some(value);
                        native_symbol_span = Some(span);
                    }
                    _ => {
                        let found = self.describe_here();
                        self.report(ParserMessage::ExternalAliasStringExpected { found }, span);
                        self.synchronize_item();
                        return None;
                    }
                }
            }
            if self.check(&TokenKind::OpenBrace) {
                self.report(ParserMessage::ExternalBodyNotAllowed, self.peek_span());
                let _ = self.parse_block();
                continue;
            }
            let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
            let span = Span::new(function_start.start, semicolon.span.end);
            functions.push(ExternalFunctionDecl {
                name,
                name_span,
                params,
                return_type,
                native_symbol,
                native_symbol_span,
                span,
            });
        }
        let close = self.expect(TokenKind::CloseBrace, ExpectedWhat::CloseBrace)?;
        if self.check(&TokenKind::Semicolon) {
            self.bump();
        }
        Some(ExternalBlock {
            abi,
            abi_span,
            functions,
            span: Span::new(start.start, close.span.end),
        })
    }

    fn parse_struct(&mut self) -> Option<StructDecl> {
        let start = self.bump()?.span;
        let (name, name_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
        self.expect(TokenKind::OpenBrace, ExpectedWhat::OpenBrace)?;
        let mut fields = Vec::new();
        let mut overflow_reported = false;
        while !self.at_end() && !self.check(&TokenKind::CloseBrace) {
            let ty = self.parse_type()?;
            let (field_name, field_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
            let array_dimensions = self.parse_array_dimensions()?;
            let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
            let span = Span::new(field_span.start, semicolon.span.end);
            if fields.len() < MAX_STRUCT_FIELDS {
                fields.push(FieldDecl {
                    ty,
                    name: field_name,
                    name_span: field_span,
                    array_dimensions,
                    span,
                });
            } else if !overflow_reported {
                self.report(ParserMessage::ExpressionTooComplex, span);
                overflow_reported = true;
            }
        }
        let close = self.expect(TokenKind::CloseBrace, ExpectedWhat::CloseBrace)?;
        // An optional trailing semicolon is accepted for C familiarity.
        if self.check(&TokenKind::Semicolon) {
            self.bump();
        }
        Some(StructDecl {
            name,
            name_span,
            fields,
            span: Span::new(start.start, close.span.end),
        })
    }

    fn parse_array_dimensions(&mut self) -> Option<Vec<ArrayDimension>> {
        let mut dimensions = Vec::new();
        while self.check(&TokenKind::OpenBracket) {
            let open = self.bump()?.span;
            let value = self.parse_expr()?;
            let close = self.expect(TokenKind::CloseBracket, ExpectedWhat::CloseBracket)?;
            dimensions.push(ArrayDimension {
                value,
                span: Span::new(open.start, close.span.end),
            });
        }
        Some(dimensions)
    }

    fn parse_function(&mut self) -> Option<Item> {
        let start = self.bump()?.span;

        let (name, name_span, is_entry_point, return_type, return_array_dimensions) = if matches!(
            self.peek().map(|token| &token.kind),
            Some(TokenKind::EntryPoint)
        ) {
            let token = self.bump()?;
            ("main".to_string(), token.span, true, None, Vec::new())
        } else {
            let Some(return_type) = self.parse_type() else {
                self.synchronize_item();
                return None;
            };
            let Some(return_array_dimensions) = self.parse_array_dimensions() else {
                self.synchronize_item();
                return None;
            };
            let Some((name, name_span)) = self.expect_identifier(ExpectedWhat::FunctionName) else {
                self.synchronize_item();
                return None;
            };
            (
                name,
                name_span,
                false,
                Some(return_type),
                return_array_dimensions,
            )
        };

        let Some(_open) = self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen) else {
            self.synchronize_item();
            return None;
        };
        let Some(params) = self.parse_params() else {
            self.synchronize_item();
            return None;
        };
        if self.check(&TokenKind::Semicolon) {
            let semicolon = self.bump()?.span;
            if is_entry_point {
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::OpenBrace,
                        found: "`;`".to_string(),
                    },
                    semicolon,
                );
                return None;
            }
            let return_type = return_type?;
            return Some(Item::Prototype(PrototypeDecl {
                name,
                name_span,
                params,
                return_type,
                return_array_dimensions,
                span: Span::new(start.start, semicolon.end),
            }));
        }

        let Some(body) = self.parse_block() else {
            self.synchronize_item();
            return None;
        };

        let span = Span::new(start.start, body.span.end);
        Some(Item::Function(FunctionDecl {
            name,
            is_entry_point,
            name_span,
            params,
            return_type,
            return_array_dimensions,
            body,
            span,
        }))
    }

    fn parse_params(&mut self) -> Option<Vec<Param>> {
        let mut params = Vec::new();

        if self.check(&TokenKind::CloseParen) {
            self.bump();
            return Some(params);
        }

        // `principal(vide)` / `main(void)`: explicit "no parameters".
        let void_single = self.check(&TokenKind::TypeVoid)
            && matches!(self.peek_kind_at(1), Some(TokenKind::CloseParen));
        if void_single {
            self.bump();
            self.bump();
            return Some(params);
        }

        loop {
            if params.len() >= MAX_FUNCTION_PARAMETERS {
                let span = self.peek_span();
                self.report(ParserMessage::ExpressionTooComplex, span);
                while !self.at_end() && !self.check(&TokenKind::CloseParen) {
                    self.bump();
                }
                break;
            }
            let ty = self.parse_type()?;
            let (name, name_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
            let mut is_array = false;
            let mut array_dimensions = Vec::new();
            let mut end = name_span.end;
            if self.check(&TokenKind::OpenBracket) {
                is_array = true;
                let open = self.bump()?.span;
                if self.check(&TokenKind::CloseBracket) {
                    let close = self.bump()?.span;
                    end = close.end;
                } else {
                    loop {
                        let value = self.parse_expr()?;
                        let close =
                            self.expect(TokenKind::CloseBracket, ExpectedWhat::CloseBracket)?;
                        array_dimensions.push(ArrayDimension {
                            value,
                            span: Span::new(open.start, close.span.end),
                        });
                        end = close.span.end;
                        if self.check(&TokenKind::OpenBracket) {
                            self.bump();
                            continue;
                        }
                        break;
                    }
                }
            }
            params.push(Param {
                name,
                name_span,
                span: Span::new(ty.span.start, end),
                ty,
                is_array,
                array_dimensions,
            });
            if self.check(&TokenKind::Comma) {
                self.bump();
                continue;
            }
            break;
        }

        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        Some(params)
    }

    fn parse_block(&mut self) -> Option<Block> {
        if !self.enter_nesting() {
            return None;
        }
        let result = self.parse_block_inner();
        self.depth -= 1;
        result
    }

    fn parse_block_inner(&mut self) -> Option<Block> {
        let open = self.expect(TokenKind::OpenBrace, ExpectedWhat::OpenBrace)?;
        let mut statements = Vec::new();
        while !self.at_end() && !self.check(&TokenKind::CloseBrace) {
            let before = self.index;
            if let Some(statement) = self.parse_statement() {
                statements.push(statement);
            }
            if self.index == before {
                self.bump();
            }
        }
        let close = self.expect(TokenKind::CloseBrace, ExpectedWhat::CloseBrace)?;
        Some(Block {
            statements,
            span: Span::new(open.span.start, close.span.end),
        })
    }

    // --- Statements -------------------------------------------------------

    fn parse_statement(&mut self) -> Option<Stmt> {
        let kind = self.peek().map(|token| token.kind.clone())?;
        if matches!(kind, TokenKind::Identifier)
            && !self.statement_starts_like_assignment()
            && self.report_keyword_variant()
        {
            self.synchronize_statement();
            return None;
        }
        match kind {
            TokenKind::Define => self.parse_define().map(Stmt::Define),
            TokenKind::Display => self.parse_display().map(Stmt::Display),
            TokenKind::Return => self.parse_return().map(Stmt::Return),
            TokenKind::OpenBrace => self.parse_block().map(Stmt::Block),
            TokenKind::If => self.parse_if().map(Stmt::If),
            TokenKind::While => self.parse_while().map(Stmt::While),
            TokenKind::For => self
                .parse_for()
                .map(|statement| Stmt::For(Box::new(statement))),
            TokenKind::Do => self.parse_do_while().map(Stmt::DoWhile),
            TokenKind::Loop => self
                .parse_simplified_loop()
                .map(|statement| Stmt::SimplifiedLoop(Box::new(statement))),
            TokenKind::Break => self.parse_break().map(Stmt::Break),
            TokenKind::Continue => self.parse_continue().map(Stmt::Continue),
            TokenKind::Identifier => {
                if self.call_statement_ahead() {
                    let expression = self.parse_expr()?;
                    self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
                    Some(Stmt::Expression(expression))
                } else {
                    self.parse_assignment().map(Stmt::Assign)
                }
            }
            TokenKind::PointerValue => self.parse_assignment().map(Stmt::Assign),
            TokenKind::Write => {
                let expression = self.parse_expr()?;
                self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
                Some(Stmt::Expression(expression))
            }
            TokenKind::Const => {
                let span = self.peek_span();
                self.report(ParserMessage::UnsupportedConst, span);
                self.synchronize_statement();
                None
            }
            TokenKind::Read => {
                let expression = self.parse_expr()?;
                self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
                Some(Stmt::Expression(expression))
            }
            TokenKind::Else | TokenKind::Switch | TokenKind::Case | TokenKind::Default => {
                let keyword = self.keyword_spelling();
                let span = self.peek_span();
                self.report(ParserMessage::UnsupportedControlFlow { keyword }, span);
                self.synchronize_statement();
                None
            }
            TokenKind::Struct | TokenKind::Enum | TokenKind::Union | TokenKind::Alias => {
                let keyword = self.keyword_spelling();
                let span = self.peek_span();
                self.report(ParserMessage::UnsupportedStructure { keyword }, span);
                self.synchronize_statement();
                None
            }
            _ => {
                let found = self.describe_here();
                let span = self.peek_span();
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::Statement,
                        found,
                    },
                    span,
                );
                self.synchronize_statement();
                None
            }
        }
    }

    fn parse_define(&mut self) -> Option<DefineStmt> {
        let result = self.parse_define_inner();
        if result.is_none() {
            self.synchronize_statement();
        }
        result
    }

    fn parse_define_inner(&mut self) -> Option<DefineStmt> {
        let start = self.bump()?.span;
        let ty = self.parse_type()?;
        let (name, name_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
        let array_dimensions = self.parse_array_dimensions()?;
        let value = if self.check(&TokenKind::Assign) {
            self.bump();
            Some(self.parse_expr()?)
        } else {
            None
        };
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(DefineStmt {
            ty,
            name,
            name_span,
            array_dimensions,
            value,
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    fn parse_display(&mut self) -> Option<DisplayStmt> {
        let result = self.parse_display_inner();
        if result.is_none() {
            self.synchronize_statement();
        }
        result
    }

    fn parse_display_inner(&mut self) -> Option<DisplayStmt> {
        let start = self.bump()?.span;
        let value = self.parse_expr()?;
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(DisplayStmt {
            value,
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    fn parse_return(&mut self) -> Option<ReturnStmt> {
        let result = self.parse_return_inner();
        if result.is_none() {
            self.synchronize_statement();
        }
        result
    }

    fn parse_return_inner(&mut self) -> Option<ReturnStmt> {
        let start = self.bump()?.span;
        let value = if self.check(&TokenKind::Semicolon) {
            None
        } else {
            Some(self.parse_expr()?)
        };
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(ReturnStmt {
            value,
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    fn call_statement_ahead(&self) -> bool {
        if !matches!(
            self.peek_kind_at(1),
            Some(TokenKind::OpenParen | TokenKind::Less)
        ) {
            return false;
        }
        // A call is an expression statement only when the whole call is
        // terminated by `;`. `example() = 2;` must stay an assignment target
        // error, and `(a + b) = 2;` must not be mistaken for a call.
        let mut depth = 0usize;
        for offset in 1..=256 {
            match self.peek_kind_at(offset) {
                Some(TokenKind::OpenParen) => depth += 1,
                Some(TokenKind::CloseParen) => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return matches!(self.peek_kind_at(offset + 1), Some(TokenKind::Semicolon));
                    }
                }
                Some(
                    TokenKind::Semicolon
                    | TokenKind::OpenBrace
                    | TokenKind::CloseBrace
                    | TokenKind::Assign,
                ) if depth == 0 => return false,
                None => return false,
                _ => {}
            }
        }
        false
    }

    fn looks_like_typed_call(&self) -> bool {
        self.looks_like_typed_call_from(0)
    }

    fn looks_like_typed_call_from(&self, less_offset: usize) -> bool {
        let mut depth = 1usize;
        for offset in (less_offset + 1)..=(less_offset + 256) {
            let Some(kind) = self.peek_kind_at(offset) else {
                return false;
            };
            match kind {
                TokenKind::Less => depth += 1,
                TokenKind::Greater => {
                    if depth == 1 {
                        return matches!(self.peek_kind_at(offset + 1), Some(TokenKind::OpenParen));
                    }
                    depth -= 1;
                }
                TokenKind::ShiftRight => {
                    if depth <= 2 {
                        return matches!(self.peek_kind_at(offset + 1), Some(TokenKind::OpenParen));
                    }
                    depth -= 2;
                }
                TokenKind::Semicolon
                | TokenKind::OpenBrace
                | TokenKind::CloseBrace
                | TokenKind::Assign => return false,
                _ => {}
            }
        }
        false
    }

    fn parse_call_after_callee(
        &mut self,
        name: String,
        callee_span: Span,
        type_arguments: Vec<TypeRef>,
    ) -> Option<Expr> {
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let mut args = Vec::new();
        if !self.check(&TokenKind::CloseParen) {
            loop {
                args.push(self.parse_expr()?);
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
        }
        let close = self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        Some(Expr::Call {
            callee: name,
            callee_span,
            type_arguments,
            args,
            span: Span::new(callee_span.start, close.span.end),
        })
    }

    fn try_parse_typed_call(&mut self, name: &str, callee_span: Span) -> Option<Option<Expr>> {
        if !self.looks_like_typed_call() {
            return None;
        }
        let saved_index = self.index;
        let saved_diagnostics = self.diagnostics.len();
        self.bump();
        let mut type_arguments = Vec::new();
        let parsed = loop {
            let Some(ty) = self.parse_type() else {
                break false;
            };
            type_arguments.push(ty);
            if self.check(&TokenKind::Comma) {
                self.bump();
                continue;
            }
            break self.expect_type_close().is_some();
        };
        if parsed && self.check(&TokenKind::OpenParen) {
            return Some(self.parse_call_after_callee(
                name.to_string(),
                callee_span,
                type_arguments,
            ));
        }
        self.index = saved_index;
        self.diagnostics.truncate(saved_diagnostics);
        None
    }

    fn parse_assignment(&mut self) -> Option<AssignStmt> {
        let result = self.parse_assignment_inner();
        if result.is_none() {
            self.synchronize_statement();
        }
        result
    }

    fn parse_assignment_inner(&mut self) -> Option<AssignStmt> {
        let start = self.peek_span();
        let target = self.parse_assign_target()?;
        self.expect(TokenKind::Assign, ExpectedWhat::Equals)?;
        let value = self.parse_expr()?;
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(AssignStmt {
            target,
            value,
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    /// Parse an assignment in a `for` update clause, where the terminator is
    /// `)` rather than `;`.
    fn parse_assignment_no_semicolon(&mut self) -> Option<AssignStmt> {
        let start = self.peek_span();
        let target = self.parse_assign_target()?;
        self.expect(TokenKind::Assign, ExpectedWhat::Equals)?;
        let value = self.parse_expr()?;
        let end = value.span().end;
        Some(AssignStmt {
            target,
            value,
            span: Span::new(start.start, end),
        })
    }

    fn parse_assign_target(&mut self) -> Option<AssignTarget> {
        let expression = self.parse_postfix()?;
        let span = expression.span();
        match expression {
            Expr::Identifier { name, span } => Some(AssignTarget::Variable { name, span }),
            Expr::PointerValue { operand, span } => {
                Some(AssignTarget::PointerValue { operand, span })
            }
            Expr::Index { .. } | Expr::Member { .. } => Some(AssignTarget::Expression {
                expression: Box::new(expression),
                span,
            }),
            _ => {
                self.report(ParserMessage::InvalidAssignmentTarget, span);
                None
            }
        }
    }

    fn parse_if(&mut self) -> Option<IfStmt> {
        let start = self.bump()?.span;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let condition = self.parse_expr()?;
        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let then_block = self.parse_block()?;
        let else_branch = if self.check(&TokenKind::Else) {
            self.bump();
            if self.check(&TokenKind::If) {
                Some(ElseBranch::If(Box::new(self.parse_if()?)))
            } else {
                Some(ElseBranch::Block(self.parse_block()?))
            }
        } else {
            None
        };
        let end = match &else_branch {
            Some(ElseBranch::Block(block)) => block.span.end,
            Some(ElseBranch::If(statement)) => statement.span.end,
            None => then_block.span.end,
        };
        Some(IfStmt {
            condition,
            then_block,
            else_branch,
            span: Span::new(start.start, end),
        })
    }

    fn parse_while(&mut self) -> Option<WhileStmt> {
        let start = self.bump()?.span;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let condition = self.parse_expr()?;
        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let body = self.parse_block()?;
        let span = Span::new(start.start, body.span.end);
        Some(WhileStmt {
            condition,
            body,
            span,
        })
    }

    fn parse_do_while(&mut self) -> Option<DoWhileStmt> {
        let start = self.bump()?.span;
        let body = self.parse_block()?;
        self.expect(TokenKind::While, ExpectedWhat::Statement)?;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let condition = self.parse_expr()?;
        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(DoWhileStmt {
            body,
            condition,
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    fn parse_for(&mut self) -> Option<ForStmt> {
        let start = self.bump()?.span;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;

        let initializer = if self.check(&TokenKind::Semicolon) {
            self.bump();
            None
        } else {
            match self.peek().map(|token| token.kind.clone()) {
                Some(TokenKind::Define) => Some(ForInitializer::Define(self.parse_define_inner()?)),
                Some(TokenKind::Identifier) | Some(TokenKind::PointerValue) => {
                    Some(ForInitializer::Assign(self.parse_assignment_inner()?))
                }
                _ => {
                    self.expected(ExpectedWhat::Statement);
                    return None;
                }
            }
        };

        let condition = if self.check(&TokenKind::Semicolon) {
            self.bump();
            None
        } else {
            let condition = self.parse_expr()?;
            self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
            Some(condition)
        };

        let update = if self.check(&TokenKind::CloseParen) {
            None
        } else {
            Some(self.parse_assignment_no_semicolon()?)
        };
        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let body = self.parse_block()?;
        let span = Span::new(start.start, body.span.end);
        Some(ForStmt {
            initializer,
            condition,
            update,
            body,
            span,
        })
    }

    fn parse_simplified_loop(&mut self) -> Option<SimplifiedLoopStmt> {
        let loop_token = self.bump()?;
        let loop_span = loop_token.span;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let counter = if self.check(&TokenKind::Define) {
            let declaration_start = self.bump()?.span;
            let counter = self.parse_loop_counter(declaration_start)?;
            self.expect_contextual(ContextualIdentity::RangeStart)?;
            Some(counter)
        } else if self.report_keyword_variant_matching(&TokenKind::Define) {
            let declaration_start = self.peek_span();
            let counter = self.parse_loop_counter(declaration_start)?;
            self.expect_contextual(ContextualIdentity::RangeStart)?;
            Some(counter)
        } else {
            self.expect_contextual(ContextualIdentity::RangeStart)?;
            None
        };
        let start = self.parse_expr()?;
        self.expect_contextual(ContextualIdentity::RangeEnd)?;
        let end = self.parse_expr()?;
        let step = if self.at_contextual(ContextualIdentity::RangeStep) {
            self.bump();
            Some(self.parse_expr()?)
        } else if self
            .contextual_variant(ContextualIdentity::RangeStep)
            .is_some()
        {
            self.report_contextual_variant(ContextualIdentity::RangeStep);
            self.bump();
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let body = self.parse_block()?;
        let span = Span::new(loop_span.start, body.span.end);
        Some(SimplifiedLoopStmt {
            counter,
            start,
            end,
            step,
            body,
            loop_span,
            span,
        })
    }

    fn parse_loop_counter(&mut self, declaration_start: Span) -> Option<LoopCounterDecl> {
        let ty = self.parse_type()?;
        let (name, name_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
        Some(LoopCounterDecl {
            ty,
            name,
            name_span,
            span: Span::new(declaration_start.start, name_span.end),
        })
    }

    fn contextual_spelling(&self, identity: ContextualIdentity) -> &'static str {
        keywords::contextual_spelling(self.language, identity).unwrap_or("?")
    }

    fn at_contextual(&self, identity: ContextualIdentity) -> bool {
        self.peek()
            .map(|token| {
                matches!(token.kind, TokenKind::Identifier)
                    && self.text(token.span) == self.contextual_spelling(identity)
            })
            .unwrap_or(false)
    }

    fn contextual_variant(&self, identity: ContextualIdentity) -> Option<String> {
        let token = self.peek()?;
        if !matches!(token.kind, TokenKind::Identifier) {
            return None;
        }
        let found = self.text(token.span);
        let expected = self.contextual_spelling(identity);
        (found != expected && found.eq_ignore_ascii_case(expected)).then(|| found.to_string())
    }

    fn report_contextual_variant(&mut self, identity: ContextualIdentity) {
        let expected = self.contextual_spelling(identity);
        let found = self
            .contextual_variant(identity)
            .unwrap_or_else(|| self.text(self.peek_span()).to_string());
        self.report(
            ParserMessage::IncorrectKeywordCapitalization {
                found,
                expected: expected.to_string(),
            },
            self.peek_span(),
        );
    }

    fn expect_contextual(&mut self, identity: ContextualIdentity) -> Option<Span> {
        if self.at_contextual(identity) {
            return self.bump().map(|token| token.span);
        }
        if self.contextual_variant(identity).is_some() {
            self.report_contextual_variant(identity);
            self.bump();
            return None;
        }
        let expected = self.contextual_spelling(identity).to_string();
        let found = self.describe_here();
        let span = self.peek_span();
        self.report(ParserMessage::ExpectedLoopWord { expected, found }, span);
        None
    }

    fn parse_break(&mut self) -> Option<BreakStmt> {
        let start = self.bump()?.span;
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(BreakStmt {
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    fn parse_continue(&mut self) -> Option<ContinueStmt> {
        let start = self.bump()?.span;
        let semicolon = self.expect(TokenKind::Semicolon, ExpectedWhat::Semicolon)?;
        Some(ContinueStmt {
            span: Span::new(start.start, semicolon.span.end),
        })
    }

    // --- Expressions ------------------------------------------------------

    fn parse_expr(&mut self) -> Option<Expr> {
        if !self.enter_nesting() {
            return None;
        }
        let result = self.parse_expr_inner();
        self.depth -= 1;
        result
    }

    fn parse_expr_inner(&mut self) -> Option<Expr> {
        let expression = self.parse_logical_or()?;
        while let Some(operator) = self.unsupported_bitwise_operator() {
            let span = self.peek_span();
            self.report(ParserMessage::UnsupportedBinaryOperator { operator }, span);
            self.bump();
            let _ = self.parse_logical_or();
        }
        Some(expression)
    }

    fn binary_chain(
        &mut self,
        next: fn(&mut Self) -> Option<Expr>,
        operators: &[(TokenKind, BinaryOp)],
    ) -> Option<Expr> {
        let mut left = next(self)?;
        let mut count = 0usize;
        while let Some(op) = self
            .peek()
            .and_then(|token| operators.iter().find(|(kind, _)| &token.kind == kind))
            .map(|(_, op)| *op)
        {
            if count >= MAX_BINARY_CHAIN {
                self.report(ParserMessage::ExpressionTooComplex, self.peek_span());
                while let Some(_op) = self
                    .peek()
                    .and_then(|token| operators.iter().find(|(kind, _)| &token.kind == kind))
                    .map(|(_, op)| *op)
                {
                    self.bump();
                    let _ = next(self);
                }
                break;
            }
            self.bump();
            let right = next(self)?;
            count += 1;
            let span = left.span().merge(right.span());
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Some(left)
    }

    fn parse_logical_or(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_logical_and,
            &[(TokenKind::OrOr, BinaryOp::LogicalOr)],
        )
    }

    fn parse_logical_and(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_equality,
            &[(TokenKind::AndAnd, BinaryOp::LogicalAnd)],
        )
    }

    fn parse_equality(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_relational,
            &[
                (TokenKind::Equal, BinaryOp::Equal),
                (TokenKind::NotEqual, BinaryOp::NotEqual),
            ],
        )
    }

    fn parse_relational(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_additive,
            &[
                (TokenKind::Less, BinaryOp::Less),
                (TokenKind::LessEqual, BinaryOp::LessEqual),
                (TokenKind::Greater, BinaryOp::Greater),
                (TokenKind::GreaterEqual, BinaryOp::GreaterEqual),
            ],
        )
    }

    fn parse_additive(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_multiplicative,
            &[
                (TokenKind::Plus, BinaryOp::Add),
                (TokenKind::Minus, BinaryOp::Subtract),
            ],
        )
    }

    fn parse_multiplicative(&mut self) -> Option<Expr> {
        self.binary_chain(
            Self::parse_unary,
            &[
                (TokenKind::Star, BinaryOp::Multiply),
                (TokenKind::Slash, BinaryOp::Divide),
                (TokenKind::Percent, BinaryOp::Remainder),
            ],
        )
    }

    fn parse_unary(&mut self) -> Option<Expr> {
        match self.peek().map(|token| &token.kind) {
            Some(TokenKind::Plus) => {
                let start = self.bump()?.span;
                let operand = self.parse_unary()?;
                let span = Span::new(start.start, operand.span().end);
                Some(Expr::Unary {
                    op: UnaryOp::Plus,
                    operand: Box::new(operand),
                    span,
                })
            }
            Some(TokenKind::Minus) => {
                let start = self.bump()?.span;
                let operand = self.parse_unary()?;
                let span = Span::new(start.start, operand.span().end);
                Some(Expr::Unary {
                    op: UnaryOp::Negate,
                    operand: Box::new(operand),
                    span,
                })
            }
            Some(TokenKind::Bang) => {
                let start = self.bump()?.span;
                let operand = self.parse_unary()?;
                let span = Span::new(start.start, operand.span().end);
                Some(Expr::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                    span,
                })
            }
            Some(TokenKind::Tilde) => {
                let operator = self.text(self.peek_span()).to_string();
                let span = self.peek_span();
                self.report(ParserMessage::UnsupportedBinaryOperator { operator }, span);
                self.bump();
                let _ = self.parse_unary();
                None
            }
            _ => self.parse_postfix(),
        }
    }

    #[inline(never)]
    fn parse_named_initializer(&mut self, type_name: String, type_span: Span) -> Option<Expr> {
        self.bump();
        let mut fields = Vec::new();
        let mut overflow_reported = false;
        if !self.check(&TokenKind::CloseBrace) {
            loop {
                let (name, name_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
                self.expect(TokenKind::Colon, ExpectedWhat::Colon)?;
                let value = self.parse_expr()?;
                let span = Span::new(name_span.start, value.span().end);
                if fields.len() < MAX_INITIALIZER_ELEMENTS {
                    fields.push(NamedField {
                        name,
                        name_span,
                        value,
                        span,
                    });
                } else if !overflow_reported {
                    self.report(ParserMessage::ExpressionTooComplex, span);
                    overflow_reported = true;
                }
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
        }
        let close = self.expect(TokenKind::CloseBrace, ExpectedWhat::CloseBrace)?;
        Some(Expr::NamedInitializer {
            type_name,
            type_span,
            fields,
            span: Span::new(type_span.start, close.span.end),
        })
    }

    #[inline(never)]
    fn parse_initializer_list(&mut self, open: Span) -> Option<Expr> {
        self.bump();
        let mut elements = Vec::new();
        let mut overflow_reported = false;
        if !self.check(&TokenKind::CloseBrace) {
            loop {
                let element = self.parse_expr()?;
                if elements.len() < MAX_INITIALIZER_ELEMENTS {
                    elements.push(element);
                } else if !overflow_reported {
                    self.report(ParserMessage::ExpressionTooComplex, self.peek_span());
                    overflow_reported = true;
                }
                if self.check(&TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
        }
        let close = self.expect(TokenKind::CloseBrace, ExpectedWhat::CloseBrace)?;
        Some(Expr::InitializerList {
            elements,
            span: Span::new(open.start, close.span.end),
        })
    }

    #[inline(always)]
    fn parse_postfix(&mut self) -> Option<Expr> {
        let mut expression = self.parse_primary()?;
        loop {
            if self.check(&TokenKind::OpenBracket) {
                self.bump();
                let index = self.parse_expr()?;
                let close = self.expect(TokenKind::CloseBracket, ExpectedWhat::CloseBracket)?;
                let span = Span::new(expression.span().start, close.span.end);
                expression = Expr::Index {
                    base: Box::new(expression),
                    index: Box::new(index),
                    span,
                };
            } else if self.check(&TokenKind::Dot) {
                self.bump();
                let (field, field_span) = self.expect_identifier(ExpectedWhat::Identifier)?;
                let span = Span::new(expression.span().start, field_span.end);
                expression = Expr::Member {
                    base: Box::new(expression),
                    field,
                    field_span,
                    span,
                };
            } else {
                break;
            }
        }
        Some(expression)
    }

    fn unsupported_bitwise_operator(&self) -> Option<String> {
        let token = self.peek()?;
        let is_operator = matches!(
            &token.kind,
            TokenKind::Amp
                | TokenKind::Pipe
                | TokenKind::Caret
                | TokenKind::ShiftLeft
                | TokenKind::ShiftRight
        );
        if is_operator {
            Some(self.text(token.span).to_string())
        } else {
            None
        }
    }

    fn parse_primary(&mut self) -> Option<Expr> {
        let Some(token) = self.peek().cloned() else {
            let found = describe_token(self.locale, self.language, None);
            let span = self.eof_span();
            self.report(
                ParserMessage::Expected {
                    what: ExpectedWhat::Expression,
                    found,
                },
                span,
            );
            return None;
        };

        match &token.kind {
            TokenKind::IntegerLiteral { text } => {
                let text = text.clone();
                self.bump();
                Some(Expr::IntegerLiteral {
                    text,
                    span: token.span,
                })
            }
            TokenKind::FloatLiteral { text } => {
                let text = text.clone();
                self.bump();
                Some(Expr::FloatLiteral {
                    text,
                    span: token.span,
                })
            }
            TokenKind::True => {
                self.bump();
                Some(Expr::BooleanLiteral {
                    value: true,
                    span: token.span,
                })
            }
            TokenKind::False => {
                self.bump();
                Some(Expr::BooleanLiteral {
                    value: false,
                    span: token.span,
                })
            }
            TokenKind::CharacterLiteral { value } => {
                let value = *value;
                self.bump();
                Some(Expr::CharacterLiteral {
                    value,
                    span: token.span,
                })
            }
            TokenKind::StringLiteral { value } => {
                let value = value.clone();
                self.bump();
                Some(Expr::StringLiteral {
                    value,
                    span: token.span,
                })
            }
            TokenKind::Write | TokenKind::Read => {
                let name = self.keyword_spelling().to_string();
                self.bump();
                if self.check(&TokenKind::OpenParen) {
                    self.parse_call_after_callee(name, token.span, Vec::new())
                } else {
                    self.report(
                        ParserMessage::Expected {
                            what: ExpectedWhat::OpenParen,
                            found: self.describe_here(),
                        },
                        token.span,
                    );
                    None
                }
            }
            TokenKind::Identifier => {
                let name = self.text(token.span).to_string();
                self.bump();
                if let Some(call) = self.try_parse_typed_call(&name, token.span) {
                    call
                } else if self.check(&TokenKind::OpenParen) {
                    self.parse_call_after_callee(name, token.span, Vec::new())
                } else if self.check(&TokenKind::OpenBrace) {
                    self.parse_named_initializer(name, token.span)
                } else {
                    Some(Expr::Identifier {
                        name,
                        span: token.span,
                    })
                }
            }
            TokenKind::Convert => self.parse_conversion(),
            TokenKind::PointerAddress => self.parse_intrinsic(true),
            TokenKind::PointerValue => self.parse_intrinsic(false),
            TokenKind::OpenParen => {
                self.bump();
                let inner = self.parse_expr()?;
                let close = self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
                Some(Expr::Parenthesized {
                    inner: Box::new(inner),
                    span: Span::new(token.span.start, close.span.end),
                })
            }
            TokenKind::OpenBrace => self.parse_initializer_list(token.span),
            TokenKind::Null => {
                self.bump();
                Some(Expr::NullLiteral { span: token.span })
            }
            _ => {
                let found = describe_token(self.locale, self.language, Some(&token.kind));
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::Expression,
                        found,
                    },
                    token.span,
                );
                None
            }
        }
    }

    fn parse_conversion(&mut self) -> Option<Expr> {
        let keyword = self.bump()?;
        self.expect(TokenKind::Less, ExpectedWhat::OpenAngle)?;
        let ty = self.parse_type()?;
        let _ = self.expect_type_close()?;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let value = self.parse_expr()?;
        let close = self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        Some(Expr::Convert {
            ty,
            value: Box::new(value),
            span: Span::new(keyword.span.start, close.span.end),
        })
    }

    fn parse_intrinsic(&mut self, is_address: bool) -> Option<Expr> {
        let keyword = self.bump()?;
        self.expect(TokenKind::OpenParen, ExpectedWhat::OpenParen)?;
        let operand = self.parse_expr()?;
        let close = self.expect(TokenKind::CloseParen, ExpectedWhat::CloseParen)?;
        let span = Span::new(keyword.span.start, close.span.end);
        Some(if is_address {
            Expr::PointerAddress {
                operand: Box::new(operand),
                span,
            }
        } else {
            Expr::PointerValue {
                operand: Box::new(operand),
                span,
            }
        })
    }

    // --- Types ------------------------------------------------------------

    fn parse_type(&mut self) -> Option<TypeRef> {
        if !self.enter_nesting() {
            return None;
        }
        let result = self.parse_type_inner();
        self.depth -= 1;
        result
    }

    fn parse_type_inner(&mut self) -> Option<TypeRef> {
        let Some(token) = self.peek().cloned() else {
            let found = describe_token(self.locale, self.language, None);
            let span = self.eof_span();
            self.report(
                ParserMessage::Expected {
                    what: ExpectedWhat::Type,
                    found,
                },
                span,
            );
            return None;
        };

        let kind = match &token.kind {
            TokenKind::TypeInteger => Some(TypeKind::Integer),
            TokenKind::TypeDecimal => Some(TypeKind::Decimal),
            TokenKind::TypeDouble => Some(TypeKind::Double),
            TokenKind::TypeCharacter => Some(TypeKind::Character),
            TokenKind::TypeString => Some(TypeKind::String),
            TokenKind::TypeBoolean => Some(TypeKind::Boolean),
            TokenKind::TypeVoid => Some(TypeKind::Void),
            TokenKind::TypeByte => Some(TypeKind::Byte),
            TokenKind::TypeShort => Some(TypeKind::Short),
            TokenKind::TypeLong => Some(TypeKind::Long),
            TokenKind::Pointer => None,
            TokenKind::Identifier => {
                let name = self.text(token.span).to_string();
                if matches!(self.peek_kind_at(1), Some(TokenKind::Less)) {
                    if let Some(expected) = keywords::case_variant(self.language, &name) {
                        if Some(expected) == keywords::spelling(self.language, &TokenKind::Pointer)
                        {
                            self.report(
                                ParserMessage::IncorrectKeywordCapitalization {
                                    found: name,
                                    expected: expected.to_string(),
                                },
                                token.span,
                            );
                            self.bump();
                            return None;
                        }
                    }
                }
                self.bump();
                if self.check(&TokenKind::Less) {
                    self.bump();
                    let mut arguments = Vec::new();
                    if !self.check(&TokenKind::Greater) && !self.check(&TokenKind::ShiftRight) {
                        loop {
                            let argument = self.parse_type()?;
                            arguments.push(argument);
                            if self.check(&TokenKind::Comma) {
                                self.bump();
                                continue;
                            }
                            break;
                        }
                    }
                    let close = self.expect_type_close()?;
                    return Some(TypeRef {
                        kind: TypeKind::Generic { name, arguments },
                        span: Span::new(token.span.start, close.end),
                    });
                }
                return Some(TypeRef {
                    kind: TypeKind::Named(name),
                    span: token.span,
                });
            }
            _ => {
                let found = describe_token(self.locale, self.language, Some(&token.kind));
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::Type,
                        found,
                    },
                    token.span,
                );
                return None;
            }
        };

        if let Some(kind) = kind {
            self.bump();
            return Some(TypeRef {
                kind,
                span: token.span,
            });
        }

        // Pointer type: Pointer<Type>.
        self.bump();
        self.expect(TokenKind::Less, ExpectedWhat::OpenAngle)?;
        let inner = self.parse_type()?;
        let close = self.expect_type_close()?;
        Some(TypeRef {
            kind: TypeKind::Pointer(Box::new(inner)),
            span: Span::new(token.span.start, close.end),
        })
    }

    /// Consume one `>`. A `ShiftRight` (`>>`) is split into two closing angles:
    /// the first `>` is consumed and the remaining token becomes `Greater`
    /// with an adjusted span. This makes nested pointer types unambiguous
    /// with shift operators (ADR-005, OQ-16).
    fn expect_type_close(&mut self) -> Option<Span> {
        let Some(token) = self.peek().cloned() else {
            let found = describe_token(self.locale, self.language, None);
            let span = self.eof_span();
            self.report(
                ParserMessage::Expected {
                    what: ExpectedWhat::CloseAngle,
                    found,
                },
                span,
            );
            return None;
        };

        match &token.kind {
            TokenKind::Greater => {
                self.bump();
                Some(token.span)
            }
            TokenKind::ShiftRight => {
                let start = token.span.start;
                let end = token.span.end;
                if let Some(current) = self.tokens.get_mut(self.index) {
                    *current = Token {
                        kind: TokenKind::Greater,
                        span: Span::new(start + 1, end),
                    };
                }
                Some(Span::new(start, start + 1))
            }
            _ => {
                let found = describe_token(self.locale, self.language, Some(&token.kind));
                self.report(
                    ParserMessage::Expected {
                        what: ExpectedWhat::CloseAngle,
                        found,
                    },
                    token.span,
                );
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::Locale;
    use ec_lexer::LanguageMode;

    use super::{parse, ParseOutput};

    const FRENCH_REFERENCE: &str = r##"@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentC, texte argumentV[]) {
    definir entier age = 19;
    definir texte name = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    afficher name;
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

    fn parse_source(source: &str) -> ParseOutput {
        let lexed = ec_lexer::lex_str(source);
        assert!(
            lexed.diagnostics.is_empty(),
            "unexpected lexical diagnostics: {:?}",
            lexed.diagnostics
        );
        parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale)
    }

    fn parse_lenient(source: &str) -> ParseOutput {
        let lexed = ec_lexer::lex_str(source);
        parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale)
    }

    /// Parser recursion is bounded at 96 levels but needs more than the
    /// 2 MiB default test-harness stack on some platforms; the CLI runs on
    /// the process main stack (8 MiB on macOS/Linux). Run deep-nesting tests
    /// with the same headroom so the assertion measures the parser, not the
    /// harness thread.
    fn parse_source_with_large_stack(source: &str) -> ParseOutput {
        let owned = source.to_string();
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || parse_source(&owned))
            .expect("spawn parser test thread")
            .join()
            .expect("parser test thread panicked")
    }

    fn codes(output: &ParseOutput) -> Vec<&'static str> {
        output.diagnostics.iter().map(|d| d.code).collect()
    }

    #[test]
    fn reference_programs_have_identical_canonical_ast() {
        let french = parse_source(FRENCH_REFERENCE);
        let english = parse_source(ENGLISH_REFERENCE);
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert_eq!(french.program.canonical(), english.program.canonical());
        assert_eq!(french.program.language, LanguageMode::French);
        assert_eq!(english.program.language, LanguageMode::English);
    }

    #[test]
    fn canonical_ast_has_expected_shape() {
        let output = parse_source(FRENCH_REFERENCE);
        let canonical = output.program.canonical();
        assert!(canonical.starts_with(
            "(program (include \"lib.eh\") (function main (params (param argumentC integer) (param argumentV (array string))) (returns none)"
        ));
        assert!(canonical.contains("(define integer age (int 19))"));
        assert!(canonical.contains("(define (pointer integer) ptr (address (id age)))"));
        assert!(canonical.contains("(assign (deref (id ptr)) (int 20))"));
    }

    #[test]
    fn void_entry_point_forms_are_equivalent() {
        let french = parse_source("@lang fr;\nfonction principal(vide) { returner 0; }\n");
        let english = parse_source("@lang en;\nfunction main(void) { return 0; }\n");
        assert!(french.diagnostics.is_empty());
        assert!(english.diagnostics.is_empty());
        assert_eq!(french.program.canonical(), english.program.canonical());
    }

    #[test]
    fn ordinary_functions_and_array_parameters_parse() {
        let source = "@lang en;\nfunction integer add(integer a, string args[]) { return a; }\n";
        let output = parse_source(source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(function add (params (param a integer) (param args (array string))) (returns integer)"));
    }

    #[test]
    fn external_declarations_parse_bilingually_with_aliases() {
        let english = parse_source(
            "@lang en;\nextern \"C\" {\n    function integer doubler(integer value);\n    function long addLong(long left, long right) symbol \"native_add\";\n    function void notify(integer value);\n}\n",
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        let canonical = english.program.canonical();
        assert!(canonical.contains("(extern \"C\""));
        assert!(canonical.contains(
            "(external-function doubler (params (param value integer)) (returns integer))"
        ));
        assert!(canonical.contains("(external-function addLong (params (param left long) (param right long)) (returns long) (symbol \"native_add\"))"));
        assert!(canonical
            .contains("(external-function notify (params (param value integer)) (returns void))"));

        let french = parse_source(
            "@lang fr;\nexterne \"C\" {\n    fonction entier doubler(entier valeur);\n    fonction long ajouterLong(long gauche, long droite) symbole \"native_add\";\n    fonction vide notifier(long valeur);\n}\n",
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert!(french.program.canonical().contains("(extern \"C\""));
        assert!(french
            .program
            .canonical()
            .contains("(symbol \"native_add\")"));
    }

    #[test]
    fn external_declarations_reject_bodies_and_invalid_abi_or_alias() {
        let body = parse_source(
            "@lang en;\nextern \"C\" { function integer f(integer x) { return x; } }\n",
        );
        assert!(codes(&body).contains(&"E-P0116"), "{:?}", body.diagnostics);

        let wrong_abi =
            parse_source("@lang en;\nextern \"C++\" { function integer f(integer x); }\n");
        assert!(
            codes(&wrong_abi).contains(&"E-P0114"),
            "{:?}",
            wrong_abi.diagnostics
        );

        let alias =
            parse_source("@lang en;\nextern \"C\" { function integer f(integer x) symbol 1; }\n");
        assert!(
            codes(&alias).contains(&"E-P0117"),
            "{:?}",
            alias.diagnostics
        );
    }

    #[test]
    fn nested_pointer_types_split_shift_right_tokens() {
        let source = "@lang en;\nfunction main() {\n    define Pointer<Pointer<integer>> pp = p;\n    return 0;\n}\n";
        let output = parse_source(source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output
            .program
            .canonical()
            .contains("(define (pointer (pointer integer)) pp (id p))"));
    }

    #[test]
    fn parentheses_are_preserved_in_canonical_form() {
        let parenthesized =
            parse_source("@lang en;\nfunction main() { define integer x = (1); return 0; }\n");
        let plain =
            parse_source("@lang en;\nfunction main() { define integer x = 1; return 0; }\n");
        assert_ne!(parenthesized.program.canonical(), plain.program.canonical());
        assert!(parenthesized
            .program
            .canonical()
            .contains("(paren (int 1))"));
    }

    #[test]
    fn missing_semicolon_reports_localized_expected_token() {
        let french = parse_source(
            "@lang fr;\nfonction principal() {\n    definir entier x = 1\n    returner 0;\n}\n",
        );
        assert_eq!(codes(&french), vec!["E-P0001"]);
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("attendu `;`"));

        let english = parse_source(
            "@lang en;\nfunction main() {\n    define integer x = 1\n    return 0;\n}\n",
        );
        assert_eq!(codes(&english), vec!["E-P0001"]);
        assert!(english.diagnostics.as_slice()[0]
            .message
            .contains("expected `;`"));
    }

    #[test]
    fn control_flow_parses_in_both_modes() {
        let french = parse_source(
            "@lang fr;\nfonction principal() {\n    definir entier i = 0;\n    si (i == 0) { afficher i; } sinon si (i < 0) { afficher 1; } sinon { afficher 2; }\n    tantque (i < 3) { i = i + 1; si (i == 1) { suivant; } si (i == 2) { arreter; } }\n    pour (definir entier j = 0; j < 2; j = j + 1) { afficher j; }\n    faire { i = i + 1; } tantque (i < 4);\n    returner 0;\n}\n",
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        let english = parse_source(
            "@lang en;\nfunction main() {\n    define integer i = 0;\n    if (i == 0) { display i; } else if (i < 0) { display 1; } else { display 2; }\n    while (i < 3) { i = i + 1; if (i == 1) { continue; } if (i == 2) { break; } }\n    for (define integer j = 0; j < 2; j = j + 1) { display j; }\n    do { i = i + 1; } while (i < 4);\n    return 0;\n}\n",
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert_eq!(french.program.canonical(), english.program.canonical());
        assert!(english.program.canonical().contains("(if "));
        assert!(english.program.canonical().contains("(while "));
        assert!(english.program.canonical().contains("(for "));
        assert!(english.program.canonical().contains("(do "));
        assert!(english.program.canonical().contains("(continue)"));
        assert!(english.program.canonical().contains("(break)"));
    }

    #[test]
    fn comparison_and_logical_precedence_is_canonical_and_bilingual() {
        let english = parse_source(
            "@lang en;\nfunction main() { define boolean x = 1 + 2 * 3 < 4 and not false or true; return 0; }\n",
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert_eq!(
            english.program.canonical(),
            "(program (function main (params) (returns none) (block (define boolean x (or (and (lt (add (int 1) (mul (int 2) (int 3))) (int 4)) (not (bool false))) (bool true))) (return (int 0)))))"
        );
        let french = parse_source(
            "@lang fr;\nfonction principal() { definir booleen x = 1 + 2 * 3 < 4 et non faux ou vrai; returner 0; }\n",
        );
        assert_eq!(english.program.canonical(), french.program.canonical());
        let symbolic = parse_source(
            "@lang en;\nfunction main() { define boolean x = 1 + 2 * 3 < 4 && !false || true; return 0; }\n",
        );
        assert_eq!(english.program.canonical(), symbolic.program.canonical());
    }

    #[test]
    fn unsupported_bitwise_operators_are_rejected() {
        for operator in ["&", "|", "^", "<<", ">>"] {
            let output = parse_source(&format!(
                "@lang en;\nfunction main() {{ define integer x = 1 {operator} 2; return 0; }}\n"
            ));
            assert!(codes(&output).contains(&"E-P0106"), "{operator}");
        }
    }

    #[test]
    fn float_literals_parse() {
        let output =
            parse_source("@lang en;\nfunction main() { define decimal x = 3.14; return 0; }\n");
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output.program.canonical().contains("(float 3.14)"));
    }

    #[test]
    fn null_literals_parse_and_share_one_canonical_node() {
        let french = parse_source(
            "@lang fr;\nfonction principal() { definir Pointeur<entier> p = nul; returner 0; }\n",
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert!(french.program.canonical().contains("(null)"));

        let english = parse_source(
            "@lang en;\nfunction main() { define Pointer<integer> p = null; return 0; }\n",
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert_eq!(french.program.canonical(), english.program.canonical());
    }

    #[test]
    fn boolean_character_and_arithmetic_expressions_parse() {
        let output = parse_source(
            "@lang en;\nfunction main() {\n    define boolean active = true;\n    define character letter = 'A';\n    define integer x = 10 + 5 * 2;\n    define integer y = (10 + 5) * 2;\n    define integer z = -x + +y;\n    return 0;\n}\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(bool true)"));
        assert!(canonical.contains("(char \"A\")"));
        assert!(canonical.contains("(add (int 10) (mul (int 5) (int 2)))"));
        assert!(canonical.contains("(mul (paren (add (int 10) (int 5))) (int 2))"));
        assert!(canonical.contains("(add (neg (id x)) (pos (id y)))"));
    }

    #[test]
    fn function_calls_and_conversions_parse() {
        let output = parse_source(
            "@lang en;\nfunction integer square(integer n) { return n * n; }\nfunction main() { define integer x = convert<integer>(square(5)); return 0; }\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(call square (int 5))"));
        assert!(canonical.contains("(convert integer (call square (int 5)))"));
    }

    #[test]
    fn top_level_declarations_are_rejected_explicitly() {
        let output = parse_source("@lang en;\ndefine integer x = 1;\n");
        assert_eq!(codes(&output), vec!["E-P0108"]);
    }

    #[test]
    fn parser_recovers_and_parses_following_functions() {
        let source = "@lang en;\nfunction main() { define integer a = 1 }\nfunction integer second() { return 2; }\n";
        let output = parse_source(source);
        assert!(codes(&output).contains(&"E-P0001"));
        assert_eq!(output.program.items.len(), 2);
    }

    #[test]
    fn cross_mode_keywords_are_not_silently_accepted() {
        let output =
            parse_lenient("@lang en;\nfunction main() { definir entier x = 1; return 0; }\n");
        assert!(!output.diagnostics.is_empty());
    }

    #[test]
    fn parse_is_resilient_to_missing_directive_tokens() {
        let lexed = ec_lexer::lex_str("function main() { return 0; }\n");
        let output = parse(
            "function main() { return 0; }\n",
            lexed.tokens,
            lexed.mode,
            Locale::English,
        );
        // The lexer reports E-L0001; the parser must not panic or duplicate it.
        assert!(output.diagnostics.is_empty());
        assert_eq!(output.program.items.len(), 1);
    }

    #[test]
    fn display_statements_accept_integers_and_strings() {
        let output =
            parse_source("@lang en;\nfunction main() { display 19; display \"ok\"; return 0; }\n");
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(display (int 19))"));
        assert!(canonical.contains("(display (str \"ok\"))"));
    }

    #[test]
    fn display_statements_have_bilingual_parity() {
        let french = parse_source(
            "@lang fr;\nfonction principal() { afficher 19; afficher \"ok\"; returner 0; }\n",
        );
        let english =
            parse_source("@lang en;\nfunction main() { display 19; display \"ok\"; return 0; }\n");
        assert!(french.diagnostics.is_empty());
        assert!(english.diagnostics.is_empty());
        assert_eq!(french.program.canonical(), english.program.canonical());
    }

    #[test]
    fn nested_display_statements_parse() {
        let output = parse_source("@lang en;\nfunction main() { { display 1; } return 0; }\n");
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert!(output
            .program
            .canonical()
            .contains("(block (display (int 1)))"));
    }

    #[test]
    fn file_writing_calls_parse_in_both_modes() {
        let french = parse_source(
            "@lang fr;\nfonction principal() { si (non ecrire(\"data.txt\", \"ok\")) { returner 1; } returner 0; }\n",
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        assert!(french.program.canonical().contains("(call ecrire"));

        let english = parse_source(
            "@lang en;\nfunction main() { if (not write(\"data.txt\", \"ok\")) { return 1; } return 0; }\n",
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert!(english.program.canonical().contains("(call write"));
    }

    #[test]
    fn display_without_expression_is_rejected() {
        let french = parse_source("@lang fr;\nfonction principal() { afficher; returner 0; }\n");
        assert_eq!(codes(&french), vec!["E-P0001"]);
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("attendu une expression"));

        let english = parse_source("@lang en;\nfunction main() { display; return 0; }\n");
        assert_eq!(codes(&english), vec!["E-P0001"]);
        assert!(english.diagnostics.as_slice()[0]
            .message
            .contains("expected an expression"));
    }

    #[test]
    fn missing_display_semicolon_is_reported_in_both_modes() {
        let french = parse_source("@lang fr;\nfonction principal() { afficher 1\n returner 0; }\n");
        assert_eq!(codes(&french), vec!["E-P0001"]);
        assert!(french.diagnostics.as_slice()[0]
            .message
            .contains("attendu `;`"));

        let english = parse_source("@lang en;\nfunction main() { display 1\n return 0; }\n");
        assert_eq!(codes(&english), vec!["E-P0001"]);
        assert!(english.diagnostics.as_slice()[0]
            .message
            .contains("expected `;`"));
    }

    #[test]
    fn deeply_nested_expressions_report_a_nesting_limit() {
        let nested = format!("{}1{}", "(".repeat(300), ")".repeat(300));
        let source =
            format!("@lang en;\nfunction main() {{ define integer x = {nested}; return 0; }}\n");
        let output = parse_source_with_large_stack(&source);
        assert!(codes(&output).contains(&"E-P0110"));
    }

    #[test]
    fn deeply_nested_blocks_report_a_nesting_limit() {
        let source = format!(
            "@lang en;\nfunction main() {{\n{}{}\n    return 0;\n}}\n",
            "{".repeat(300),
            "}".repeat(300)
        );
        let output = parse_source(&source);
        assert!(codes(&output).contains(&"E-P0110"));
    }

    #[test]
    fn large_shallow_programs_parse_without_nesting_issues() {
        let mut body = String::new();
        for index in 0..1_000 {
            body.push_str(&format!("    define integer v{index} = 1;\n"));
        }
        let source = format!("@lang en;\nfunction main() {{\n{body}    return 0;\n}}\n");
        let output = parse_source(&source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    }

    #[test]
    fn incorrect_keyword_capitalization_is_suggested_contextually() {
        for (source, expected) in [
            (
                "@lang en;\nDefine integer value = 1;\nfunction main() { return 0; }\n",
                "define",
            ),
            (
                "@lang en;\nfunction main() { Display \"x\"; return 0; }\n",
                "display",
            ),
            (
                "@lang fr;\nfonction principal() { Definir entier valeur = 1; returner 0; }\n",
                "definir",
            ),
            (
                "@lang en;\nfunction main() { define pointer<integer> value = PointerAddress(value); return 0; }\n",
                "Pointer",
            ),
        ] {
            let output = parse_lenient(source);
            let diagnostic = output
                .diagnostics
                .iter()
                .find(|diagnostic| diagnostic.code == "E-P0112")
                .unwrap_or_else(|| panic!("missing E-P0112 for {source}: {:?}", output.diagnostics));
            assert!(
                diagnostic.message.contains(expected),
                "{}",
                diagnostic.message
            );
        }
    }

    #[test]
    fn keyword_like_identifiers_remain_case_sensitive_identifiers() {
        let variants = parse_lenient(
            "@lang en;\nfunction main() { define integer Define = 1; define integer Display = 2; Define = Display; display Define; return 0; }\n",
        );
        assert!(
            variants.diagnostics.is_empty(),
            "{:?}",
            variants.diagnostics
        );
        assert!(variants
            .program
            .canonical()
            .contains("(define integer Define"));
        assert!(variants
            .program
            .canonical()
            .contains("(define integer Display"));

        let contextual = parse_lenient(
            "@lang fr;\nfonction principal() { definir entier a = 1; definir entier de = 2; definir entier pas = 3; afficher a; returner 0; }\n",
        );
        assert!(
            contextual.diagnostics.is_empty(),
            "{:?}",
            contextual.diagnostics
        );
    }

    #[test]
    fn pointer_keyword_capitalization_is_preserved() {
        for source in [
            "@lang fr;\nfonction principal() { definir entier x = 1; definir Pointeur<entier> p = PointeurAdresse(x); returner 0; }\n",
            "@lang en;\nfunction main() { define integer x = 1; define Pointer<integer> p = PointerAddress(x); return 0; }\n",
        ] {
            let output = parse_source(source);
            assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
            assert!(output.program.canonical().contains("(pointer"));
        }
    }

    #[test]
    fn simplified_loops_parse_in_both_languages() {
        let french = parse_source(
            r#"@lang fr;
fonction principal() {
    boucle (de 0 a 4) { afficher counter; }
    boucle (definir entier i de 0 a 10 pas 2) { afficher i; }
    returner 0;
}
"#,
        );
        assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
        let english = parse_source(
            r#"@lang en;
function main() {
    loop (from 0 to 4) { display counter; }
    loop (define integer i from 0 to 10 step 2) { display i; }
    return 0;
}
"#,
        );
        assert!(english.diagnostics.is_empty(), "{:?}", english.diagnostics);
        assert!(french.program.canonical().contains("(range-loop"));
        assert!(french.program.canonical().contains("(counter"));
        assert!(french.program.canonical().contains("(implicit-counter)"));
        assert_eq!(french.program.canonical(), english.program.canonical());
    }

    #[test]
    fn contextual_loop_words_remain_identifiers_outside_headers() {
        let output = parse_source(
            "@lang en;\nfunction main() { define integer a = 1; define integer from = 2; define integer to = 3; define integer step = 4; display a + from + to + step; return 0; }\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    }

    #[test]
    fn simplified_loop_header_diagnostics_are_localized() {
        let english = parse_lenient(
            "@lang en;\nfunction main() { Loop (from 0 to 2) { display counter; } return 0; }\n",
        );
        assert!(codes(&english).contains(&"E-P0112"));
        let french = parse_lenient(
            "@lang fr;\nfonction principal() { boucle (De 0 a 2) { afficher compter; } returner 0; }\n",
        );
        assert!(codes(&french).contains(&"E-P0112"));
        let french_loop = parse_lenient(
            "@lang fr;\nfonction principal() { Boucle (de 0 a 2) { afficher compter; } returner 0; }\n",
        );
        assert!(codes(&french_loop).contains(&"E-P0112"));
        let english_define = parse_lenient(
            "@lang en;\nfunction main() { loop (Define integer i from 0 to 2) { display i; } return 0; }\n",
        );
        assert!(codes(&english_define).contains(&"E-P0112"));
        let french_define = parse_lenient(
            "@lang fr;\nfonction principal() { boucle (Definir entier i de 0 a 2) { afficher i; } returner 0; }\n",
        );
        assert!(codes(&french_define).contains(&"E-P0112"));
        let english_step = parse_lenient(
            "@lang en;\nfunction main() { loop (from 0 to 2 Step 1) { display counter; } return 0; }\n",
        );
        assert!(codes(&english_step).contains(&"E-P0112"));
        let french_step = parse_lenient(
            "@lang fr;\nfonction principal() { boucle (de 0 a 2 Pas 1) { afficher compter; } returner 0; }\n",
        );
        assert!(codes(&french_step).contains(&"E-P0112"));
        let english_end = parse_lenient(
            "@lang en;\nfunction main() { loop (from 0 To 2) { display counter; } return 0; }\n",
        );
        assert!(codes(&english_end).contains(&"E-P0112"));
        let missing = parse_lenient(
            "@lang en;\nfunction main() { loop (from 0 2) { display counter; } return 0; }\n",
        );
        assert!(codes(&missing).contains(&"E-P0001"));
    }
}

#[cfg(test)]
mod robustness_tests {
    use super::{parse, ParseOutput};

    fn parse_lenient(source: &str) -> ParseOutput {
        let lexed = ec_lexer::lex_str(source);
        parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale)
    }

    #[test]
    fn malformed_control_flow_reports_diagnostics_without_panicking() {
        for body in [
            "if { display 1; }",
            "if (true display 1; }",
            "while (true { display 1; }",
            "for (; ; { display 1; }",
            "do { display 1; } (true);",
            "else { display 1; }",
        ] {
            let source = format!("@lang en;\nfunction main() {{ {body} return 0; }}\n");
            let output = parse_lenient(&source);
            assert!(!output.diagnostics.is_empty(), "{body}");
        }
    }

    #[test]
    fn deeply_nested_control_flow_hits_the_nesting_guard() {
        let mut body = String::from("display 1;");
        for _ in 0..200 {
            body = format!("if (true) {{ {body} }}");
        }
        let source = format!("@lang en;\nfunction main() {{ {body} return 0; }}\n");
        let output = parse_lenient(&source);
        assert!(output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-P0110"));
    }

    #[test]
    fn oversized_parameter_and_field_lists_are_rejected_before_ast_growth() {
        let parameters = (0..=1024)
            .map(|index| format!("integer p{index}"))
            .collect::<Vec<_>>()
            .join(", ");
        let function = parse_lenient(&format!(
            "@lang en;\nfunction main({parameters}) {{ return 0; }}\n"
        ));
        assert!(function
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-P0113"));

        let fields = (0..=4096)
            .map(|index| format!("integer f{index};"))
            .collect::<Vec<_>>()
            .join("\n");
        let structure = parse_lenient(&format!(
            "@lang en;\nstruct Huge {{\n{fields}\n}}\nfunction main() {{ return 0; }}\n"
        ));
        assert!(structure
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-P0113"));
    }

    #[test]
    fn typed_memory_calls_and_comparisons_parse_without_ambiguity() {
        let typed = parse_lenient(
            "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); MemoryFree(null); return 0; }\n",
        );
        assert!(typed.diagnostics.is_empty(), "{:?}", typed.diagnostics);
        assert!(typed.program.canonical().contains("(type integer)"));
        assert!(typed.program.canonical().contains("(expr (call MemoryFree"));

        let comparison = parse_lenient(
            "@lang en;\nfunction main() { define integer a = 1; define integer b = 2; display a < b; return 0; }\n",
        );
        assert!(
            comparison.diagnostics.is_empty(),
            "{:?}",
            comparison.diagnostics
        );
        assert!(comparison.program.canonical().contains("(lt "));

        let malformed = parse_lenient(
            "@lang en;\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer(1); return 0; }\n",
        );
        assert!(!malformed.diagnostics.is_empty());
    }

    #[test]
    fn pathological_expression_and_initializer_sizes_are_diagnosed() {
        let mut expression = String::from("1");
        for _ in 0..5000 {
            expression.push_str(" + 1");
        }
        let source = format!("@lang en;\nfunction main() {{ display {expression}; return 0; }}\n");
        let output = parse_lenient(&source);
        assert!(output.diagnostics.iter().any(|d| d.code == "E-P0113"));

        let mut initializer = String::from("0");
        for _ in 0..5000 {
            initializer.push_str(", 0");
        }
        let source = format!(
            "@lang en;\nfunction main() {{ define integer values[5000] = {{{initializer}}}; return 0; }}\n"
        );
        let output = parse_lenient(&source);
        assert!(output.diagnostics.iter().any(|d| d.code == "E-P0113"));
    }

    #[test]
    fn large_statement_lists_parse_without_error() {
        let mut body = String::new();
        for index in 0..500 {
            body.push_str(&format!("define integer value{index} = {index};\n"));
        }
        let source = format!("@lang en;\nfunction main() {{\n{body}return 0;\n}}\n");
        let output = parse_lenient(&source);
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_eq!(output.program.canonical().matches("(define").count(), 500);
    }
    #[test]
    fn structures_arrays_and_member_access_parse() {
        let output = parse_lenient(
            r#"@lang en;
struct Point { integer x; integer y; integer marks[2]; }
function main() {
    define integer values[3] = {1, 2, 3};
    define Point points[2] = {{1, 2}, {3, 4}};
    values[0] = points[1].marks[0];
    points[0].x = values[2];
    return 0;
}
"#,
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(struct Point"));
        assert!(canonical.contains("(dim (int 2))"));
        assert!(canonical.contains("(index "));
        assert!(canonical.contains("(member "));
        assert!(canonical.contains("(init "));
    }

    #[test]
    fn aggregate_parameters_returns_and_named_initializers_parse() {
        let output = parse_lenient(
            r#"@lang en;
struct Point { integer x; integer y; }
function integer[3] values(integer input[3]) {
    define Point point = Point { y: 2, x: 1 };
    define integer result[3] = {input[0], point.x, point.y};
    return result;
}
"#,
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        let canonical = output.program.canonical();
        assert!(canonical.contains("(returns integer (dim (int 3)))"));
        assert!(canonical.contains("(param input (array integer) (dim (int 3)))"));
        assert!(canonical.contains("(named-init Point"));
    }

    #[test]
    fn aggregate_declarations_accept_default_initialization() {
        let output = parse_lenient(
            "@lang en;\nstruct Point { integer x; }\nfunction main() { define integer values[2]; define Point point; return 0; }\n",
        );
        assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
        assert_eq!(output.program.canonical().matches("(none)").count(), 2);
    }

    #[test]
    fn invalid_assignment_targets_are_rejected() {
        let output = parse_lenient("@lang en;\nfunction main() { example() = 2; return 0; }\n");
        assert!(output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "E-P0111"));
    }
}

#[cfg(test)]
fn parse_module_test(source: &str) -> ParseOutput {
    let lexed = ec_lexer::lex_str(source);
    assert!(lexed.diagnostics.is_empty(), "{:?}", lexed.diagnostics);
    crate::parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale)
}

#[test]
fn header_prototypes_and_quoted_imports_parse() {
    let output = parse_module_test(
        "@lang en;\n#include \"calculation.eh\"\nfunction integer square(integer number);\nfunction integer cube(integer number);\n",
    );
    assert!(output.diagnostics.is_empty(), "{:?}", output.diagnostics);
    let canonical = output.program.canonical();
    assert!(canonical.contains("(include \"calculation.eh\")"));
    assert!(canonical.contains("(prototype square"));
    assert!(canonical.contains("(prototype cube"));

    let french = parse_module_test(
        "@lang fr;\n#inclure \"calcul.eh\"\nfonction entier carre(entier nombre);\n",
    );
    assert!(french.diagnostics.is_empty(), "{:?}", french.diagnostics);
    assert!(french.program.canonical().contains("(prototype carre"));

    let missing_semicolon =
        parse_module_test("@lang en;\nfunction integer square(integer number)\n");
    assert!(!missing_semicolon.diagnostics.is_empty());
}

#[cfg(test)]
mod do019_parser_tests {
    use ec_lexer::lex_str;

    #[test]
    fn file_reading_calls_parse_in_both_modes() {
        for source in [
            "@lang en;\nfunction main() { if (not read(\"a.txt\", destination)) { return 1; } return 0; }\n",
            "@lang fr;\nfonction principal() { si (non lire(\"a.txt\", destination)) { returner 1; } returner 0; }\n",
        ] {
            let lexed = lex_str(source);
            let parsed = crate::parse(source, lexed.tokens, lexed.mode, lexed.diagnostic_locale);
            assert!(
                parsed.diagnostics.iter().all(|d| d.code != "E-P0104"),
                "{:?}",
                parsed.diagnostics
            );
            let call = if source.contains("@lang fr") { "(call lire" } else { "(call read" };
            assert!(parsed.program.canonical().contains(call));
        }
    }
}
