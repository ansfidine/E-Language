//! Approved DO022 standard-input vocabulary and operation metadata.

use ec_lexer::LanguageMode;

/// Canonical module identity.
pub const INPUT_MODULE_CANONICAL: &str = "elib.input";

/// Approved beginner console-input operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOperation {
    Input,
}

impl InputOperation {
    pub const ALL: [InputOperation; 1] = [Self::Input];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Input => "elib.input.input",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Input => "saisir",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Input => "input",
        }
    }

    pub const fn name(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french_name(),
            LanguageMode::English => self.english_name(),
        }
    }
}

/// Resolve an exact approved input operation spelling.
pub fn operation(name: &str, language: LanguageMode) -> Option<InputOperation> {
    InputOperation::ALL
        .iter()
        .copied()
        .find(|operation| operation.name(language) == name)
}
