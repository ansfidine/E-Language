//! Authoritative bilingual dynamic-array collection contract.
//!
//! The public surface is intentionally restricted to the approved vocabulary.
//! General user-defined generics remain deferred.

use ec_lexer::LanguageMode;

/// Canonical module identity.
pub const COLLECTION_MODULE_CANONICAL: &str = "elib.collection";
/// Public header name in both language modes.
pub const COLLECTION_HEADER: &str = "collection.eh";

/// French descriptor type spelling.
pub const DYNAMIC_ARRAY_FRENCH: &str = "TableauDynamique";
/// English descriptor type spelling.
pub const DYNAMIC_ARRAY_ENGLISH: &str = "DynamicArray";

/// Approved public operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionOperation {
    Create,
    Append,
    Length,
    Capacity,
    Resize,
    Free,
}

impl CollectionOperation {
    /// French spelling.
    pub const fn french(self) -> &'static str {
        match self {
            Self::Create => "TableauCreer",
            Self::Append => "TableauAjouter",
            Self::Length => "TableauTaille",
            Self::Capacity => "TableauCapacite",
            Self::Resize => "TableauRedimensionner",
            Self::Free => "TableauLiberer",
        }
    }

    /// English spelling.
    pub const fn english(self) -> &'static str {
        match self {
            Self::Create => "ArrayCreate",
            Self::Append => "ArrayAppend",
            Self::Length => "ArrayLength",
            Self::Capacity => "ArrayCapacity",
            Self::Resize => "ArrayResize",
            Self::Free => "ArrayFree",
        }
    }

    /// Exact spelling in one language mode.
    pub const fn spelling(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french(),
            LanguageMode::English => self.english(),
        }
    }
}

/// All approved operations in deterministic order.
pub const COLLECTION_OPERATIONS: [CollectionOperation; 6] = [
    CollectionOperation::Create,
    CollectionOperation::Append,
    CollectionOperation::Length,
    CollectionOperation::Capacity,
    CollectionOperation::Resize,
    CollectionOperation::Free,
];

/// Resolve an exact operation spelling in one language mode.
pub fn operation(name: &str, language: LanguageMode) -> Option<CollectionOperation> {
    COLLECTION_OPERATIONS
        .into_iter()
        .find(|operation| operation.spelling(language) == name)
}

/// Resolve the descriptor type spelling in one language mode.
pub fn type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => DYNAMIC_ARRAY_FRENCH,
        LanguageMode::English => DYNAMIC_ARRAY_ENGLISH,
    }
}
