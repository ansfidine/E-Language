//! Built-in `elib.memory` module contract (DO013).
//!
//! The memory module is a compiler-assisted ELib module: its public surface is
//! declared here once and shared by semantic analysis and code generation. The
//! bilingual headers under `elib/memory/` document the same contract. These
//! names are library exports, never lexer keywords.

use ec_lexer::LanguageMode;

/// Canonical module identity shared by both language headers.
pub const MEMORY_MODULE_CANONICAL: &str = "elib.memory";

/// French public header.
pub const MEMORY_HEADER_FRENCH: &str = "memoire.eh";

/// English public header.
pub const MEMORY_HEADER_ENGLISH: &str = "memory.eh";

/// French allocation export.
pub const MEMORY_ALLOCATE_FRENCH: &str = "MemoireAllouer";

/// English allocation export.
pub const MEMORY_ALLOCATE_ENGLISH: &str = "MemoryAllocate";

/// French release export.
pub const MEMORY_FREE_FRENCH: &str = "MemoireLiberer";

/// English release export.
pub const MEMORY_FREE_ENGLISH: &str = "MemoryFree";

/// French reallocation export.
pub const MEMORY_REALLOCATE_FRENCH: &str = "MemoireReallouer";

/// English reallocation export.
pub const MEMORY_REALLOCATE_ENGLISH: &str = "MemoryReallocate";

/// Header expected for a program language.
pub const fn expected_header(language: LanguageMode) -> &'static str {
    match language {
        LanguageMode::French => MEMORY_HEADER_FRENCH,
        LanguageMode::English => MEMORY_HEADER_ENGLISH,
    }
}

/// Exported names for a program language: `(allocate, free, reallocate)`.
pub const fn exports(language: LanguageMode) -> [(&'static str, MemoryExport); 3] {
    match language {
        LanguageMode::French => [
            (MEMORY_ALLOCATE_FRENCH, MemoryExport::Allocate),
            (MEMORY_FREE_FRENCH, MemoryExport::Free),
            (MEMORY_REALLOCATE_FRENCH, MemoryExport::Reallocate),
        ],
        LanguageMode::English => [
            (MEMORY_ALLOCATE_ENGLISH, MemoryExport::Allocate),
            (MEMORY_FREE_ENGLISH, MemoryExport::Free),
            (MEMORY_REALLOCATE_ENGLISH, MemoryExport::Reallocate),
        ],
    }
}

/// Public operation represented by an exported memory-module name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryExport {
    Allocate,
    Free,
    Reallocate,
}

/// Return the recognized header basename, if any.
pub fn header_name(path: &str) -> Option<&str> {
    let name = path.trim().rsplit(['/', '\\']).next().unwrap_or(path);
    match name {
        MEMORY_HEADER_FRENCH | MEMORY_HEADER_ENGLISH => Some(name),
        _ => None,
    }
}

/// Whether `path` names a built-in memory-module header.
pub fn is_header(path: &str) -> bool {
    header_name(path).is_some()
}
