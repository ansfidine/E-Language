//! Reusable standard-library module resolution derived from authoritative ELib
//! metadata. The compiler embeds validated module contracts at build time.

use crate::memory::{ElibModuleSpec, ELIB_MODULES};

/// A resolved built-in standard-library module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardModule {
    Memory,
    Collection,
    File,
    String,
    Input,
    Math,
}

impl StandardModule {
    fn spec(self) -> &'static ElibModuleSpec {
        let canonical = match self {
            Self::Memory => "elib.memory",
            Self::Collection => "elib.collection",
            Self::File => "elib.file",
            Self::String => "elib.string",
            Self::Input => "elib.input",
            Self::Math => "elib.math",
        };
        ELIB_MODULES
            .iter()
            .find(|module| module.canonical == canonical)
            .expect("standard module metadata")
    }

    /// Canonical module identity.
    pub fn canonical(self) -> &'static str {
        self.spec().canonical
    }

    /// French public header.
    pub fn french_header(self) -> &'static str {
        self.spec().french_header
    }

    /// English public header.
    pub fn english_header(self) -> &'static str {
        self.spec().english_header
    }
}

/// Resolve an exact angle-bracket standard header path.
pub fn resolve(path: &str) -> Option<StandardModule> {
    let module = ELIB_MODULES
        .iter()
        .find(|module| module.french_header == path || module.english_header == path)?;
    match module.canonical {
        "elib.memory" => Some(StandardModule::Memory),
        "elib.collection" => Some(StandardModule::Collection),
        "elib.file" => Some(StandardModule::File),
        "elib.string" => Some(StandardModule::String),
        "elib.input" => Some(StandardModule::Input),
        "elib.math" => Some(StandardModule::Math),
        _ => None,
    }
}
