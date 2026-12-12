//! Reusable standard-library module registry.
//!
//! DO016 includes one specialized standard module (`elib.memory`). Future
//! mathematics, string, file, time, random, collection and system modules can
//! register here without redesigning header resolution.

use crate::memory::{MEMORY_HEADER_ENGLISH, MEMORY_HEADER_FRENCH, MEMORY_MODULE_CANONICAL};

/// A resolved built-in standard-library module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardModule {
    Memory,
}

impl StandardModule {
    /// Canonical module identity.
    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Memory => MEMORY_MODULE_CANONICAL,
        }
    }

    /// French public header.
    pub const fn french_header(self) -> &'static str {
        match self {
            Self::Memory => MEMORY_HEADER_FRENCH,
        }
    }

    /// English public header.
    pub const fn english_header(self) -> &'static str {
        match self {
            Self::Memory => MEMORY_HEADER_ENGLISH,
        }
    }
}

/// Resolve an exact angle-bracket standard header path.
pub fn resolve(path: &str) -> Option<StandardModule> {
    match path {
        MEMORY_HEADER_FRENCH | MEMORY_HEADER_ENGLISH => Some(StandardModule::Memory),
        _ => None,
    }
}
