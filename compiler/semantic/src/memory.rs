//! Built-in `elib.memory` module contract (DO014).
//!
//! The authoritative declaration is `elib/memory/module.toml`. The crate build
//! script parses it and generates the constants and export specifications
//! included below. The compiler therefore embeds the contract at build time
//! and never reads module metadata from the user's working directory.
//!
//! The module is compiler-assisted: its native implementation is shared by
//! both language modes, while its public names remain ordinary ELib exports,
//! never lexer keywords.

use ec_lexer::LanguageMode;

include!(concat!(env!("OUT_DIR"), "/memory_contract.rs"));

/// Implemented export names, derived from the authoritative declaration order.
pub const MEMORY_ALLOCATE_FRENCH: &str = MEMORY_EXPORT_SPECS[0].french;
pub const MEMORY_ALLOCATE_ENGLISH: &str = MEMORY_EXPORT_SPECS[0].english;
pub const MEMORY_REALLOCATE_FRENCH: &str = MEMORY_EXPORT_SPECS[1].french;
pub const MEMORY_REALLOCATE_ENGLISH: &str = MEMORY_EXPORT_SPECS[1].english;
pub const MEMORY_FREE_FRENCH: &str = MEMORY_EXPORT_SPECS[2].french;
pub const MEMORY_FREE_ENGLISH: &str = MEMORY_EXPORT_SPECS[2].english;
pub const MEMORY_SIZE_FRENCH: &str = MEMORY_EXPORT_SPECS[3].french;
pub const MEMORY_SIZE_ENGLISH: &str = MEMORY_EXPORT_SPECS[3].english;
pub const MEMORY_COPY_FRENCH: &str = MEMORY_EXPORT_SPECS[4].french;
pub const MEMORY_COPY_ENGLISH: &str = MEMORY_EXPORT_SPECS[4].english;
pub const MEMORY_MOVE_FRENCH: &str = MEMORY_EXPORT_SPECS[5].french;
pub const MEMORY_MOVE_ENGLISH: &str = MEMORY_EXPORT_SPECS[5].english;
pub const MEMORY_FILL_FRENCH: &str = MEMORY_EXPORT_SPECS[6].french;
pub const MEMORY_FILL_ENGLISH: &str = MEMORY_EXPORT_SPECS[6].english;

/// Public operation represented by an exported memory-module name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryExport {
    Allocate,
    Free,
    Reallocate,
    Size,
    Copy,
    Move,
    Fill,
}

/// Header expected for a program language.
pub const fn expected_header(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => MEMORY_HEADER_FRENCH,
        LanguageMode::English => MEMORY_HEADER_ENGLISH,
    }
}

/// Implemented exported names for a program language:
/// `(allocate, free, reallocate)`.
pub const fn exports(language: LanguageMode) -> [(&'static str, MemoryExport); 7] {
    match language {
        LanguageMode::French => [
            (MEMORY_ALLOCATE_FRENCH, MemoryExport::Allocate),
            (MEMORY_FREE_FRENCH, MemoryExport::Free),
            (MEMORY_REALLOCATE_FRENCH, MemoryExport::Reallocate),
            (MEMORY_SIZE_FRENCH, MemoryExport::Size),
            (MEMORY_COPY_FRENCH, MemoryExport::Copy),
            (MEMORY_MOVE_FRENCH, MemoryExport::Move),
            (MEMORY_FILL_FRENCH, MemoryExport::Fill),
        ],
        LanguageMode::English => [
            (MEMORY_ALLOCATE_ENGLISH, MemoryExport::Allocate),
            (MEMORY_FREE_ENGLISH, MemoryExport::Free),
            (MEMORY_REALLOCATE_ENGLISH, MemoryExport::Reallocate),
            (MEMORY_SIZE_ENGLISH, MemoryExport::Size),
            (MEMORY_COPY_ENGLISH, MemoryExport::Copy),
            (MEMORY_MOVE_ENGLISH, MemoryExport::Move),
            (MEMORY_FILL_ENGLISH, MemoryExport::Fill),
        ],
    }
}

/// Return the recognized canonical header path, if any.
///
/// Standard-library imports are exact: a path such as `custom/memory.eh` or
/// `../memory.eh` is not the built-in module.
pub fn header_name(path: &str) -> Option<&str> {
    match path {
        MEMORY_HEADER_FRENCH | MEMORY_HEADER_ENGLISH => Some(path),
        _ => None,
    }
}

/// Whether `path` names a built-in memory-module header.
pub fn is_header(path: &str) -> bool {
    header_name(path).is_some()
}
