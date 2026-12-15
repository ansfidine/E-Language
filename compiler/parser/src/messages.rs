//! Localized message catalog for parser (syntax) diagnostics.
//!
//! Same architecture as the lexical catalog: one engine, stable codes,
//! localized text and notes, identical spans/severities/exit codes.

use ec_diagnostics::{Diagnostic, Locale, Span};
use ec_lexer::{keywords, LanguageMode, TokenKind};

/// The category of token a production expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExpectedWhat {
    Item,
    FunctionName,
    Type,
    Identifier,
    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    CloseBracket,
    Semicolon,
    Equals,
    Colon,
    OpenAngle,
    CloseAngle,
    Expression,
    Statement,
}

/// A parser diagnostic message before localization.
#[derive(Debug, Clone)]
pub(crate) enum ParserMessage {
    Expected { what: ExpectedWhat, found: String },
    ExpectedLoopWord { expected: String, found: String },
    UnsupportedControlFlow { keyword: String },
    UnsupportedStructure { keyword: String },
    UnsupportedConst,
    UnsupportedBinaryOperator { operator: String },
    UnsupportedTopLevelDeclaration,
    InvalidAssignmentTarget,
    IncorrectKeywordCapitalization { found: String, expected: String },
    ExpressionTooComplex,
    NestingTooDeep,
    ExternalAbiInvalid { found: String },
    ExternalFunctionExpected { found: String },
    ExternalBodyNotAllowed,
    ExternalAliasStringExpected { found: String },
}

impl ParserMessage {
    /// Stable, language-independent diagnostic code.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::Expected { .. } | Self::ExpectedLoopWord { .. } => "E-P0001",
            Self::UnsupportedControlFlow { .. } => "E-P0101",
            Self::UnsupportedStructure { .. } => "E-P0102",
            Self::UnsupportedConst => "E-P0103",
            Self::UnsupportedBinaryOperator { .. } => "E-P0106",
            Self::UnsupportedTopLevelDeclaration => "E-P0108",
            Self::InvalidAssignmentTarget => "E-P0111",
            Self::IncorrectKeywordCapitalization { .. } => "E-P0112",
            Self::ExpressionTooComplex => "E-P0113",
            Self::NestingTooDeep => "E-P0110",
            Self::ExternalAbiInvalid { .. } => "E-P0114",
            Self::ExternalFunctionExpected { .. } => "E-P0115",
            Self::ExternalBodyNotAllowed => "E-P0116",
            Self::ExternalAliasStringExpected { .. } => "E-P0117",
        }
    }

    /// Render the message in `locale`.
    pub(crate) fn render(&self, locale: Locale) -> String {
        match locale {
            Locale::English => self.render_english(),
            Locale::French => self.render_french(),
        }
    }

    /// Build a diagnostic with a stable code and localized text.
    pub(crate) fn to_diagnostic(
        &self,
        locale: Locale,
        span: impl Into<Option<Span>>,
    ) -> Diagnostic {
        Diagnostic::error(self.code(), self.render(locale), span)
    }

    fn render_english(&self) -> String {
        match self {
            Self::Expected { what, found } => format!(
                "expected {}, found {found}",
                expected_english(*what)
            ),
            Self::ExpectedLoopWord { expected, found } => {
                format!("expected `{expected}` in the loop header, found {found}")
            }
            Self::UnsupportedControlFlow { keyword } => format!(
                "`{keyword}` is not supported in this control-flow subset (switch/case is deferred)"
            ),
            Self::UnsupportedStructure { keyword } => format!(
                "`{keyword}` declarations are not supported yet (data structures are planned for M09)"
            ),
            Self::UnsupportedConst => {
                "constant declarations are not supported yet (grammar pending)".to_string()
            }
            Self::UnsupportedBinaryOperator { operator } => format!(
                "operator `{operator}` is not supported yet (only arithmetic operators `+ - * / %` are implemented)"
            ),
            Self::UnsupportedTopLevelDeclaration => {
                "top-level declarations are not supported; declare variables inside a function (open question OQ-12)".to_string()
            }
            Self::InvalidAssignmentTarget => {
                "this expression cannot be assigned to; expected a variable, field, array element or pointer dereference".to_string()
            }
            Self::IncorrectKeywordCapitalization { found, expected } => format!(
                "incorrect keyword: {found}. Did you mean '{expected}'?"
            ),
            Self::ExpressionTooComplex => {
                "expression is too long or too complex to parse safely".to_string()
            }
            Self::NestingTooDeep => {
                "nesting too deep: expression, type or block nesting exceeds the compiler limit".to_string()
            }
            Self::ExternalAbiInvalid { found } => format!(
                "external declaration ABI must be the string \"C\", found {found}"
            ),
            Self::ExternalFunctionExpected { found } => format!(
                "expected a declaration-only external function, found {found}"
            ),
            Self::ExternalBodyNotAllowed => {
                "external functions are declarations only; a body is not allowed".to_string()
            }
            Self::ExternalAliasStringExpected { found } => {
                format!("expected a native symbol string after the alias keyword, found {found}")
            }
        }
    }

    fn render_french(&self) -> String {
        match self {
            Self::Expected { what, found } => {
                format!("attendu {}, trouvé {found}", expected_french(*what))
            }
            Self::ExpectedLoopWord { expected, found } => format!(
                "attendu `{expected}` dans l'en-tête de boucle, trouvé {found}"
            ),
            Self::UnsupportedControlFlow { keyword } => format!(
                "`{keyword}` n'est pas pris en charge dans ce sous-ensemble de flux de contrôle (choisir/cas est différé)"
            ),
            Self::UnsupportedStructure { keyword } => format!(
                "les déclarations `{keyword}` ne sont pas encore prises en charge (structures prévues pour M09)"
            ),
            Self::UnsupportedConst => {
                "les déclarations de constantes ne sont pas encore prises en charge (grammaire en attente)".to_string()
            }
            Self::UnsupportedBinaryOperator { operator } => format!(
                "l'opérateur `{operator}` n'est pas encore pris en charge (seuls les opérateurs arithmétiques `+ - * / %` sont implémentés)"
            ),
            Self::UnsupportedTopLevelDeclaration => {
                "les déclarations au niveau racine ne sont pas prises en charge ; déclarez les variables dans une fonction (question ouverte OQ-12)".to_string()
            }
            Self::InvalidAssignmentTarget => {
                "cette expression n'est pas assignable ; attendez une variable, un champ, un élément de tableau ou un déréférencement".to_string()
            }
            Self::IncorrectKeywordCapitalization { found, expected } => format!(
                "Mot-clé incorrect : {found}. Vouliez-vous dire « {expected} » ?"
            ),
            Self::ExpressionTooComplex => {
                "l'expression est trop longue ou trop complexe pour être analysée sans risque".to_string()
            }
            Self::NestingTooDeep => {
                "imbrication trop profonde : la limite du compilateur pour les expressions, types ou blocs est dépassée".to_string()
            }
            Self::ExternalAbiInvalid { found } => format!(
                "l'ABI d'une déclaration externe doit être la chaîne \"C\", trouvé {found}"
            ),
            Self::ExternalFunctionExpected { found } => format!(
                "attendu une fonction externe déclarative, trouvé {found}"
            ),
            Self::ExternalBodyNotAllowed => {
                "les fonctions externes sont des déclarations ; un corps n'est pas autorisé".to_string()
            }
            Self::ExternalAliasStringExpected { found } => format!(
                "attendu une chaîne de symbole natif après le mot-clé d'alias, trouvé {found}"
            ),
        }
    }
}

fn expected_english(what: ExpectedWhat) -> &'static str {
    match what {
        ExpectedWhat::Item => "an include directive or a function declaration",
        ExpectedWhat::FunctionName => "a function name",
        ExpectedWhat::Type => "a type",
        ExpectedWhat::Identifier => "an identifier",
        ExpectedWhat::OpenParen => "`(`",
        ExpectedWhat::CloseParen => "`)`",
        ExpectedWhat::OpenBrace => "`{`",
        ExpectedWhat::CloseBrace => "`}`",
        ExpectedWhat::CloseBracket => "`]`",
        ExpectedWhat::Semicolon => "`;`",
        ExpectedWhat::Equals => "`=`",
        ExpectedWhat::Colon => "`:`",
        ExpectedWhat::OpenAngle => "`<`",
        ExpectedWhat::CloseAngle => "`>`",
        ExpectedWhat::Expression => "an expression",
        ExpectedWhat::Statement => "a statement",
    }
}

fn expected_french(what: ExpectedWhat) -> &'static str {
    match what {
        ExpectedWhat::Item => "une directive d'inclusion ou une déclaration de fonction",
        ExpectedWhat::FunctionName => "un nom de fonction",
        ExpectedWhat::Type => "un type",
        ExpectedWhat::Identifier => "un identifiant",
        ExpectedWhat::OpenParen => "`(`",
        ExpectedWhat::CloseParen => "`)`",
        ExpectedWhat::OpenBrace => "`{`",
        ExpectedWhat::CloseBrace => "`}`",
        ExpectedWhat::CloseBracket => "`]`",
        ExpectedWhat::Semicolon => "`;`",
        ExpectedWhat::Equals => "`=`",
        ExpectedWhat::Colon => "`:`",
        ExpectedWhat::OpenAngle => "`<`",
        ExpectedWhat::CloseAngle => "`>`",
        ExpectedWhat::Expression => "une expression",
        ExpectedWhat::Statement => "une instruction",
    }
}

/// Describe a token for diagnostics, localized and mode-aware.
pub(crate) fn describe_token(
    locale: Locale,
    language: LanguageMode,
    kind: Option<&TokenKind>,
) -> String {
    let Some(kind) = kind else {
        return match locale {
            Locale::English => "end of file".to_string(),
            Locale::French => "la fin du fichier".to_string(),
        };
    };

    if let Some(symbol) = symbol_text(kind) {
        return format!("`{symbol}`");
    }

    match kind {
        TokenKind::Identifier => match locale {
            Locale::English => "an identifier".to_string(),
            Locale::French => "un identifiant".to_string(),
        },
        TokenKind::IntegerLiteral { .. } => match locale {
            Locale::English => "an integer literal".to_string(),
            Locale::French => "un littéral entier".to_string(),
        },
        TokenKind::FloatLiteral { .. } => match locale {
            Locale::English => "a floating-point literal".to_string(),
            Locale::French => "un littéral flottant".to_string(),
        },
        TokenKind::StringLiteral { .. } => match locale {
            Locale::English => "a string literal".to_string(),
            Locale::French => "une chaîne de caractères".to_string(),
        },
        TokenKind::CharacterLiteral { .. } => match locale {
            Locale::English => "a character literal".to_string(),
            Locale::French => "un caractère littéral".to_string(),
        },
        TokenKind::LanguageDirective(_) => match locale {
            Locale::English => "a language directive".to_string(),
            Locale::French => "une directive de langue".to_string(),
        },
        TokenKind::IncludeDirective { .. } => match locale {
            Locale::English => "an include directive".to_string(),
            Locale::French => "une directive d'inclusion".to_string(),
        },
        _ => {
            if let Some(spelling) = keywords::spelling(language, kind) {
                format!("`{spelling}`")
            } else {
                match locale {
                    Locale::English => "a token".to_string(),
                    Locale::French => "un jeton".to_string(),
                }
            }
        }
    }
}

fn symbol_text(kind: &TokenKind) -> Option<&'static str> {
    match kind {
        TokenKind::OpenBrace => Some("{"),
        TokenKind::CloseBrace => Some("}"),
        TokenKind::OpenParen => Some("("),
        TokenKind::CloseParen => Some(")"),
        TokenKind::OpenBracket => Some("["),
        TokenKind::CloseBracket => Some("]"),
        TokenKind::Semicolon => Some(";"),
        TokenKind::Comma => Some(","),
        TokenKind::Colon => Some(":"),
        TokenKind::Dot => Some("."),
        TokenKind::Assign => Some("="),
        TokenKind::Equal => Some("=="),
        TokenKind::NotEqual => Some("!="),
        TokenKind::Less => Some("<"),
        TokenKind::LessEqual => Some("<="),
        TokenKind::Greater => Some(">"),
        TokenKind::GreaterEqual => Some(">="),
        TokenKind::Plus => Some("+"),
        TokenKind::Minus => Some("-"),
        TokenKind::Star => Some("*"),
        TokenKind::Slash => Some("/"),
        TokenKind::Percent => Some("%"),
        TokenKind::AndAnd => Some("&&"),
        TokenKind::OrOr => Some("||"),
        TokenKind::Bang => Some("!"),
        TokenKind::Amp => Some("&"),
        TokenKind::Pipe => Some("|"),
        TokenKind::Caret => Some("^"),
        TokenKind::Tilde => Some("~"),
        TokenKind::ShiftLeft => Some("<<"),
        TokenKind::ShiftRight => Some(">>"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::Locale;
    use ec_lexer::LanguageMode;

    use super::{describe_token, ExpectedWhat, ParserMessage};

    #[test]
    fn expected_messages_are_localized() {
        let message = ParserMessage::Expected {
            what: ExpectedWhat::Semicolon,
            found: "`}`".to_string(),
        };
        assert_eq!(message.render(Locale::English), "expected `;`, found `}`");
        assert_eq!(message.render(Locale::French), "attendu `;`, trouvé `}`");
    }

    #[test]
    fn unsupported_messages_are_localized() {
        let message = ParserMessage::UnsupportedControlFlow {
            keyword: "si".to_string(),
        };
        assert!(message.render(Locale::English).contains("not supported"));
        assert!(message
            .render(Locale::French)
            .contains("n'est pas pris en charge"));
    }

    #[test]
    fn describe_token_uses_mode_spelling_for_keywords() {
        let english = describe_token(
            Locale::English,
            LanguageMode::English,
            Some(&ec_lexer::TokenKind::Function),
        );
        assert_eq!(english, "`function`");
        let french = describe_token(
            Locale::French,
            LanguageMode::French,
            Some(&ec_lexer::TokenKind::Function),
        );
        assert_eq!(french, "`fonction`");
    }

    #[test]
    fn describe_token_labels_identifiers_and_eof() {
        assert_eq!(
            describe_token(Locale::English, LanguageMode::English, None),
            "end of file"
        );
        assert_eq!(
            describe_token(Locale::French, LanguageMode::French, None),
            "la fin du fichier"
        );
        assert_eq!(
            describe_token(
                Locale::English,
                LanguageMode::English,
                Some(&ec_lexer::TokenKind::Identifier)
            ),
            "an identifier"
        );
    }

    #[test]
    fn codes_are_stable() {
        assert_eq!(
            ParserMessage::Expected {
                what: ExpectedWhat::Type,
                found: "x".to_string()
            }
            .code(),
            "E-P0001"
        );
        assert_eq!(ParserMessage::UnsupportedConst.code(), "E-P0103");
        assert_eq!(
            ParserMessage::UnsupportedTopLevelDeclaration.code(),
            "E-P0108"
        );
        assert_eq!(ParserMessage::NestingTooDeep.code(), "E-P0110");
    }
}
