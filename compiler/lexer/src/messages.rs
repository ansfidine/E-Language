//! Localized message catalog for lexical diagnostics.
//!
//! A single engine produces diagnostics; only the wording depends on the
//! selected [`Locale`]. Codes, severities and spans are language-independent.

use ec_diagnostics::{Diagnostic, Locale, Span};

use crate::token::LanguageMode;

/// A lexical diagnostic message before localization.
#[derive(Debug, Clone)]
pub(crate) enum LexMessage {
    MissingLanguageDirective,
    MalformedLanguageDirective,
    MissingLanguageTag,
    MissingDirectiveTerminator {
        tag: String,
    },
    UnsupportedLanguageTag {
        tag: String,
    },
    InvalidUtf8 {
        offset: usize,
    },
    MisplacedLanguageDirective,
    UnexpectedCharacter {
        character: String,
    },
    UnterminatedBlockComment,
    UnexpectedAt,
    WrongIncludeKeyword {
        expected: &'static str,
        found: Option<String>,
        source_mode: LanguageMode,
    },
    MissingIncludeOpenAngle {
        expected: &'static str,
    },
    UnterminatedIncludePath {
        expected: &'static str,
    },
    EmptyIncludePath,
    TooManyTokens,
    UnterminatedStringEof,
    UnterminatedStringEol,
    UnknownEscape {
        escaped: String,
    },
    EmptyCharacterLiteral,
    MultiCharacterLiteral,
    UnterminatedCharacterLiteralEof,
    UnterminatedCharacterLiteralEol,
}

/// Rendered message text and localized notes.
#[derive(Debug, Clone)]
pub(crate) struct Localized {
    pub message: String,
    pub notes: Vec<String>,
}

impl LexMessage {
    /// Stable, language-independent diagnostic code.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::MissingLanguageDirective => "E-L0001",
            Self::MalformedLanguageDirective
            | Self::MissingLanguageTag
            | Self::MissingDirectiveTerminator { .. } => "E-L0002",
            Self::UnsupportedLanguageTag { .. } => "E-L0003",
            Self::InvalidUtf8 { .. } => "E-L0004",
            Self::MisplacedLanguageDirective => "E-L0005",
            Self::UnexpectedCharacter { .. } => "E-L0100",
            Self::UnterminatedBlockComment => "E-L0101",
            Self::UnexpectedAt => "E-L0102",
            Self::WrongIncludeKeyword { .. } => "E-L0110",
            Self::MissingIncludeOpenAngle { .. } => "E-L0111",
            Self::UnterminatedIncludePath { .. } => "E-L0112",
            Self::EmptyIncludePath => "E-L0113",
            Self::TooManyTokens => "E-L0114",
            Self::UnterminatedStringEof => "E-L0201",
            Self::UnterminatedStringEol => "E-L0202",
            Self::UnknownEscape { .. } => "E-L0203",
            Self::EmptyCharacterLiteral => "E-L0204",
            Self::MultiCharacterLiteral => "E-L0205",
            Self::UnterminatedCharacterLiteralEof | Self::UnterminatedCharacterLiteralEol => {
                "E-L0206"
            }
        }
    }

    /// Render the message and notes in `locale`.
    pub(crate) fn render(&self, locale: Locale) -> Localized {
        match locale {
            Locale::English => self.render_english(),
            Locale::French => self.render_french(),
        }
    }

    /// Build a structured diagnostic with a stable code and localized text.
    pub(crate) fn to_diagnostic(
        &self,
        locale: Locale,
        span: impl Into<Option<Span>>,
    ) -> Diagnostic {
        let localized = self.render(locale);
        let mut diagnostic = Diagnostic::error(self.code(), localized.message, span);
        for note in localized.notes {
            diagnostic = diagnostic.with_note(note);
        }
        diagnostic
    }

    fn render_english(&self) -> Localized {
        let (message, notes): (String, Vec<String>) = match self {
            Self::MissingLanguageDirective => (
                "missing language directive: every source file must begin with `@lang fr;` or `@lang en;`".to_string(),
                vec!["add `@lang en;` at the top of the file, or `@lang fr;` for French.".to_string()],
            ),
            Self::MalformedLanguageDirective => (
                "malformed language directive: expected `@lang fr;` or `@lang en;`".to_string(),
                Vec::new(),
            ),
            Self::MissingLanguageTag => (
                "malformed language directive: expected a language tag (`fr` or `en`) after `@lang`".to_string(),
                Vec::new(),
            ),
            Self::MissingDirectiveTerminator { tag } => (
                format!("malformed language directive: missing `;` after `@lang {tag}`"),
                Vec::new(),
            ),
            Self::UnsupportedLanguageTag { tag } => (
                format!("unsupported language tag `{tag}`: expected `fr` or `en`"),
                Vec::new(),
            ),
            Self::InvalidUtf8 { offset } => (
                format!("source file is not valid UTF-8 (invalid byte sequence at offset {offset})"),
                vec!["save the file as UTF-8 and try again.".to_string()],
            ),
            Self::MisplacedLanguageDirective => (
                "misplaced language directive: `@lang` is only allowed once, at the beginning of the file".to_string(),
                Vec::new(),
            ),
            Self::UnexpectedCharacter { character } => (
                format!("unexpected character `{character}`"),
                Vec::new(),
            ),
            Self::UnterminatedBlockComment => (
                "unterminated block comment: expected `*/` before end of file".to_string(),
                Vec::new(),
            ),
            Self::UnexpectedAt => (
                "unexpected character `@`; language directives look like `@lang fr;` or `@lang en;`".to_string(),
                Vec::new(),
            ),
            Self::WrongIncludeKeyword {
                expected,
                found,
                source_mode,
            } => {
                let message = match found {
                    Some(found) => format!(
                        "expected `#{expected}` in {} mode, found `#{found}`",
                        source_mode.display_name()
                    ),
                    None => format!("expected `#{expected}` after `#`"),
                };
                (message, Vec::new())
            }
            Self::MissingIncludeOpenAngle { expected } => (
                format!("expected `<` or `\"` after `#{expected}` (for example `#{expected}<lib.eh>` or `#{expected}\"lib.eh\"`)"),
                Vec::new(),
            ),
            Self::UnterminatedIncludePath { expected } => (
                format!("unterminated `#{expected}` include path: missing `>` or `\"`"),
                Vec::new(),
            ),
            Self::EmptyIncludePath => (
                "include path must not be empty".to_string(),
                Vec::new(),
            ),
            Self::TooManyTokens => (
                "token count exceeds the compiler limit; further tokens were discarded"
                    .to_string(),
                Vec::new(),
            ),
            Self::UnterminatedStringEof => (
                "unterminated string literal: missing closing `\"`".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedStringEol => (
                "unterminated string literal: missing closing `\"` before end of line".to_string(),
                Vec::new(),
            ),
            Self::UnknownEscape { escaped } => (
                format!("unknown escape sequence `\\{escaped}`"),
                vec![r#"supported escapes: \n, \t, \r, \\, \", \', \0"#.to_string()],
            ),
            Self::EmptyCharacterLiteral => (
                "empty character literal: expected exactly one character between quotes".to_string(),
                Vec::new(),
            ),
            Self::MultiCharacterLiteral => (
                "character literal must contain exactly one character".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedCharacterLiteralEof => (
                "unterminated character literal: missing closing `'`".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedCharacterLiteralEol => (
                "unterminated character literal: missing closing `'` before end of line".to_string(),
                Vec::new(),
            ),
        };
        Localized { message, notes }
    }

    fn render_french(&self) -> Localized {
        let (message, notes): (String, Vec<String>) = match self {
            Self::MissingLanguageDirective => (
                "directive de langue manquante : chaque fichier source doit commencer par `@lang fr;` ou `@lang en;`".to_string(),
                vec!["ajoutez `@lang en;` en tête du fichier, ou `@lang fr;` pour le français.".to_string()],
            ),
            Self::MalformedLanguageDirective => (
                "directive de langue mal formée : attendu `@lang fr;` ou `@lang en;`".to_string(),
                Vec::new(),
            ),
            Self::MissingLanguageTag => (
                "directive de langue mal formée : balise de langue attendue (`fr` ou `en`) après `@lang`".to_string(),
                Vec::new(),
            ),
            Self::MissingDirectiveTerminator { tag } => (
                format!("directive de langue mal formée : `;` manquant après `@lang {tag}`"),
                Vec::new(),
            ),
            Self::UnsupportedLanguageTag { tag } => (
                format!("balise de langue non prise en charge `{tag}` : attendu `fr` ou `en`"),
                Vec::new(),
            ),
            Self::InvalidUtf8 { offset } => (
                format!("le fichier source n'est pas en UTF-8 valide (séquence d'octets invalide à l'offset {offset})"),
                vec!["enregistrez le fichier en UTF-8 puis réessayez.".to_string()],
            ),
            Self::MisplacedLanguageDirective => (
                "directive de langue mal placée : `@lang` n'est autorisée qu'une seule fois, au début du fichier".to_string(),
                Vec::new(),
            ),
            Self::UnexpectedCharacter { character } => (
                format!("caractère inattendu `{character}`"),
                Vec::new(),
            ),
            Self::UnterminatedBlockComment => (
                "commentaire de bloc non terminé : `*/` attendu avant la fin du fichier".to_string(),
                Vec::new(),
            ),
            Self::UnexpectedAt => (
                "caractère `@` inattendu ; une directive de langue ressemble à `@lang fr;` ou `@lang en;`".to_string(),
                Vec::new(),
            ),
            Self::WrongIncludeKeyword {
                expected,
                found,
                source_mode,
            } => {
                let mode = match source_mode {
                    LanguageMode::French => "français",
                    LanguageMode::English => "anglais",
                };
                let message = match found {
                    Some(found) => {
                        format!("attendu `#{expected}` en mode {mode}, trouvé `#{found}`")
                    }
                    None => format!("attendu `#{expected}` après `#`"),
                };
                (message, Vec::new())
            }
            Self::MissingIncludeOpenAngle { expected } => (
                format!("attendu `<` ou `\"` après `#{expected}` (par exemple `#{expected}<lib.eh>` ou `#{expected}\"lib.eh\"`)"),
                Vec::new(),
            ),
            Self::UnterminatedIncludePath { expected } => (
                format!("chemin d'inclusion `#{expected}` non terminé : `>` ou `\"` manquant"),
                Vec::new(),
            ),
            Self::EmptyIncludePath => (
                "le chemin d'inclusion ne doit pas être vide".to_string(),
                Vec::new(),
            ),
            Self::TooManyTokens => (
                "le nombre de jetons dépasse la limite du compilateur ; les jetons suivants ont été ignorés"
                    .to_string(),
                Vec::new(),
            ),
            Self::UnterminatedStringEof => (
                "chaîne de caractères non terminée : guillemet fermant `\"` manquant".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedStringEol => (
                "chaîne de caractères non terminée : guillemet fermant `\"` manquant avant la fin de la ligne".to_string(),
                Vec::new(),
            ),
            Self::UnknownEscape { escaped } => (
                format!("séquence d'échappement inconnue `\\{escaped}`"),
                vec![r#"séquences prises en charge : \n, \t, \r, \\, \", \', \0"#.to_string()],
            ),
            Self::EmptyCharacterLiteral => (
                "caractère littéral vide : exactement un caractère est attendu entre les apostrophes".to_string(),
                Vec::new(),
            ),
            Self::MultiCharacterLiteral => (
                "un caractère littéral doit contenir exactement un caractère".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedCharacterLiteralEof => (
                "caractère littéral non terminé : apostrophe fermante `'` manquante".to_string(),
                Vec::new(),
            ),
            Self::UnterminatedCharacterLiteralEol => (
                "caractère littéral non terminé : apostrophe fermante `'` manquante avant la fin de la ligne".to_string(),
                Vec::new(),
            ),
        };
        Localized { message, notes }
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::Locale;

    use super::LexMessage;
    use crate::token::LanguageMode;

    #[test]
    fn codes_are_language_independent() {
        assert_eq!(LexMessage::MissingLanguageDirective.code(), "E-L0001");
        assert_eq!(
            LexMessage::UnsupportedLanguageTag {
                tag: "xx".to_string()
            }
            .code(),
            "E-L0003"
        );
        assert_eq!(LexMessage::InvalidUtf8 { offset: 1 }.code(), "E-L0004");
        assert_eq!(
            LexMessage::WrongIncludeKeyword {
                expected: "include",
                found: None,
                source_mode: LanguageMode::English
            }
            .code(),
            "E-L0110"
        );
    }

    #[test]
    fn missing_directive_is_localized_with_suggestion() {
        let english = LexMessage::MissingLanguageDirective.render(Locale::English);
        assert!(english.message.contains("missing language directive"));
        assert!(english.notes[0].contains("@lang en;"));
        let french = LexMessage::MissingLanguageDirective.render(Locale::French);
        assert!(french.message.contains("directive de langue manquante"));
        assert!(french.notes[0].contains("@lang fr;"));
    }

    #[test]
    fn unsupported_tag_is_localized() {
        let message = LexMessage::UnsupportedLanguageTag {
            tag: "de".to_string(),
        };
        assert!(message
            .render(Locale::English)
            .message
            .contains("unsupported"));
        assert!(message
            .render(Locale::French)
            .message
            .contains("non prise en charge"));
    }

    #[test]
    fn include_errors_name_the_mode_specific_keyword() {
        let message = LexMessage::WrongIncludeKeyword {
            expected: "inclure",
            found: Some("include".to_string()),
            source_mode: LanguageMode::French,
        };
        assert!(message
            .render(Locale::English)
            .message
            .contains("French mode"));
        assert!(message
            .render(Locale::French)
            .message
            .contains("mode français"));
    }

    #[test]
    fn unknown_escape_lists_supported_sequences() {
        let message = LexMessage::UnknownEscape {
            escaped: "q".to_string(),
        };
        let english = message.render(Locale::English);
        assert!(english.message.contains("unknown escape"));
        assert!(english.notes[0].contains("supported escapes"));
        let french = message.render(Locale::French);
        assert!(french.message.contains("échappement inconnue"));
        assert!(french.notes[0].contains("séquences prises en charge"));
    }
}
