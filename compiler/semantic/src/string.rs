//! Restricted `elib.string` vocabulary and canonical owned-text identities.

use ec_lexer::LanguageMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StringOperation {
    Create,
    Append,
    Length,
    Capacity,
    Reserve,
    Clear,
    Free,
    Compare,
}

impl StringOperation {
    pub const ALL: [StringOperation; 8] = [
        Self::Create,
        Self::Append,
        Self::Length,
        Self::Capacity,
        Self::Reserve,
        Self::Clear,
        Self::Free,
        Self::Compare,
    ];

    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Create => "elib.string.create",
            Self::Append => "elib.string.append",
            Self::Length => "elib.string.length",
            Self::Capacity => "elib.string.capacity",
            Self::Reserve => "elib.string.reserve",
            Self::Clear => "elib.string.clear",
            Self::Free => "elib.string.free",
            Self::Compare => "elib.string.compare",
        }
    }

    pub const fn french_name(self) -> &'static str {
        match self {
            Self::Create => "TexteCreer",
            Self::Append => "TexteAjouter",
            Self::Length => "TexteLongueur",
            Self::Capacity => "TexteCapacite",
            Self::Reserve => "TexteReserver",
            Self::Clear => "TexteVider",
            Self::Free => "TexteLiberer",
            Self::Compare => "TexteComparer",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Create => "StringCreate",
            Self::Append => "StringAppend",
            Self::Length => "StringLength",
            Self::Capacity => "StringCapacity",
            Self::Reserve => "StringReserve",
            Self::Clear => "StringClear",
            Self::Free => "StringFree",
            Self::Compare => "StringCompare",
        }
    }

    pub const fn name(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french_name(),
            LanguageMode::English => self.english_name(),
        }
    }
}

pub fn operation(name: &str, language: LanguageMode) -> Option<StringOperation> {
    StringOperation::ALL
        .iter()
        .copied()
        .find(|operation| operation.name(language) == name)
}

pub const fn type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => "TexteDynamique",
        LanguageMode::English => "DynamicString",
    }
}
