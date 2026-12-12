//! Authoritative bilingual dynamic-array collection contract.
//!
//! Names and metadata are generated from `elib/collection/module.toml`; this
//! module maps the stable internal operation identities to those contracts.
//! General user-defined generics remain deferred.

use ec_lexer::LanguageMode;

pub use crate::memory::{
    COLLECTION_EXPORTS, COLLECTION_HEADER, COLLECTION_MODULE_CANONICAL, COLLECTION_TYPE_ENGLISH,
    COLLECTION_TYPE_FRENCH, ELIB_EXPORTS,
};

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
    fn key(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Append => "append",
            Self::Length => "length",
            Self::Capacity => "capacity",
            Self::Resize => "resize",
            Self::Free => "free",
        }
    }

    fn export(self) -> &'static crate::memory::ElibExportSpec {
        ELIB_EXPORTS
            .iter()
            .find(|export| {
                export.module_canonical == COLLECTION_MODULE_CANONICAL
                    && export.operation == self.key()
            })
            .expect("collection operation metadata")
    }

    /// French spelling from authoritative metadata.
    pub fn french(self) -> &'static str {
        self.export().french
    }

    /// English spelling from authoritative metadata.
    pub fn english(self) -> &'static str {
        self.export().english
    }

    /// Exact spelling in one language mode.
    pub fn spelling(self, language: LanguageMode) -> &'static str {
        match language {
            LanguageMode::French => self.french(),
            LanguageMode::English => self.english(),
        }
    }
}

/// All approved operations in deterministic metadata order.
pub const COLLECTION_OPERATIONS: [CollectionOperation; 6] = [
    CollectionOperation::Create,
    CollectionOperation::Append,
    CollectionOperation::Length,
    CollectionOperation::Capacity,
    CollectionOperation::Resize,
    CollectionOperation::Free,
];

/// Authoritative collection export metadata.
pub fn exports() -> &'static [crate::memory::ElibExportSpec] {
    COLLECTION_EXPORTS
}

/// Resolve an exact operation spelling in one language mode.
pub fn operation(name: &str, language: LanguageMode) -> Option<CollectionOperation> {
    COLLECTION_OPERATIONS
        .into_iter()
        .find(|operation| operation.spelling(language) == name)
}

/// Resolve the descriptor type spelling in one language mode.
pub fn type_name(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => COLLECTION_TYPE_FRENCH,
        LanguageMode::English => COLLECTION_TYPE_ENGLISH,
    }
}
