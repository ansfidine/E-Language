//! Localized semantic diagnostics (M04.1).
//!
//! Stable codes: `E-S0001` duplicate declaration, `E-S0002` undefined
//! identifier, `E-S0003` entry-point parameter count, `E-S0004` entry-point
//! parameter type. Type-checking codes (`E-T`) arrive with M04.2.

use ec_diagnostics::{Diagnostic, Locale, Span};

use crate::symbols::SymbolKind;

/// A semantic diagnostic message before localization.
#[derive(Debug, Clone)]
pub(crate) enum SemanticMessage {
    DuplicateDeclaration { name: String, category: SymbolKind },
    UndefinedIdentifier { name: String },
    EntryPointParameterCount { found: usize },
    EntryPointFirstParameterType,
    EntryPointSecondParameterType,
}

impl SemanticMessage {
    /// Stable, language-independent code.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::DuplicateDeclaration { .. } => "E-S0001",
            Self::UndefinedIdentifier { .. } => "E-S0002",
            Self::EntryPointParameterCount { .. } => "E-S0003",
            Self::EntryPointFirstParameterType => "E-S0004",
            Self::EntryPointSecondParameterType => "E-S0004",
        }
    }

    /// Render the message in `locale`.
    pub(crate) fn render(&self, locale: Locale) -> String {
        match locale {
            Locale::English => self.render_english(),
            Locale::French => self.render_french(),
        }
    }

    /// Build a localized diagnostic.
    pub(crate) fn to_diagnostic(
        &self,
        locale: Locale,
        span: impl Into<Option<Span>>,
    ) -> Diagnostic {
        Diagnostic::error(self.code(), self.render(locale), span)
    }

    fn render_english(&self) -> String {
        match self {
            Self::DuplicateDeclaration { name, category } => format!(
                "duplicate {} `{name}` in the same scope",
                category_english(*category)
            ),
            Self::UndefinedIdentifier { name } => {
                format!("undefined identifier `{name}`")
            }
            Self::EntryPointParameterCount { found } => format!(
                "the entry point must take no parameters or exactly two parameters (`argumentC`, `argumentV`), found {found}"
            ),
            Self::EntryPointFirstParameterType => {
                "the first entry-point parameter (`argumentC`) must have type `integer`".to_string()
            }
            Self::EntryPointSecondParameterType => {
                "the second entry-point parameter (`argumentV`) must be an array of `string` (`texte argumentV[]`)".to_string()
            }
        }
    }

    fn render_french(&self) -> String {
        match self {
            Self::DuplicateDeclaration { name, category } => format!(
                "déclaration en double : {} `{name}` dans la même portée",
                category_french(*category)
            ),
            Self::UndefinedIdentifier { name } => {
                format!("identifiant `{name}` non défini")
            }
            Self::EntryPointParameterCount { found } => format!(
                "le point d'entrée doit prendre aucun paramètre ou exactement deux paramètres (`argumentC`, `argumentV`), trouvé {found}"
            ),
            Self::EntryPointFirstParameterType => {
                "le premier paramètre du point d'entrée (`argumentC`) doit avoir le type `entier`".to_string()
            }
            Self::EntryPointSecondParameterType => {
                "le second paramètre du point d'entrée (`argumentV`) doit être un tableau de `texte` (`texte argumentV[]`)".to_string()
            }
        }
    }
}

fn category_english(category: SymbolKind) -> &'static str {
    match category {
        SymbolKind::Variable => "variable",
        SymbolKind::Parameter => "parameter",
        SymbolKind::Function => "function",
        SymbolKind::EntryPoint => "entry point",
    }
}

fn category_french(category: SymbolKind) -> &'static str {
    match category {
        SymbolKind::Variable => "variable",
        SymbolKind::Parameter => "paramètre",
        SymbolKind::Function => "fonction",
        SymbolKind::EntryPoint => "point d'entrée",
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::Locale;

    use super::SemanticMessage;
    use crate::symbols::SymbolKind;

    #[test]
    fn codes_are_stable() {
        assert_eq!(
            SemanticMessage::DuplicateDeclaration {
                name: "x".to_string(),
                category: SymbolKind::Variable
            }
            .code(),
            "E-S0001"
        );
        assert_eq!(
            SemanticMessage::UndefinedIdentifier {
                name: "x".to_string()
            }
            .code(),
            "E-S0002"
        );
        assert_eq!(
            SemanticMessage::EntryPointParameterCount { found: 1 }.code(),
            "E-S0003"
        );
        assert_eq!(
            SemanticMessage::EntryPointFirstParameterType.code(),
            "E-S0004"
        );
    }

    #[test]
    fn messages_are_localized() {
        let duplicate = SemanticMessage::DuplicateDeclaration {
            name: "x".to_string(),
            category: SymbolKind::Variable,
        };
        assert!(duplicate
            .render(Locale::English)
            .contains("duplicate variable `x`"));
        assert!(duplicate
            .render(Locale::French)
            .contains("déclaration en double"));
        assert!(duplicate.render(Locale::French).contains("variable `x`"));

        let undefined = SemanticMessage::UndefinedIdentifier {
            name: "inconnu".to_string(),
        };
        assert!(undefined
            .render(Locale::English)
            .contains("undefined identifier"));
        assert!(undefined.render(Locale::French).contains("non défini"));
    }

    #[test]
    fn entry_point_messages_are_localized() {
        let count = SemanticMessage::EntryPointParameterCount { found: 1 };
        assert!(count
            .render(Locale::English)
            .contains("no parameters or exactly two"));
        assert!(count
            .render(Locale::French)
            .contains("aucun paramètre ou exactement deux"));
    }
}
