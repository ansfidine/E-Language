//! Semantic analysis and type checking for the E Language compiler (M04.1/M04.2).
//!
//! Implements symbol tables, lexical scopes, identifier resolution, entry-point
//! and function signature validation, the supported primitive/pointer type
//! system, context-sensitive literals, checked constant arithmetic, explicit
//! and implicit conversions, function calls, the integer ELib Prelude, the
//! compiler-assisted `elib.memory` module and a typed HIR. General include
//! resolution, runtime C generation and most of the memory surface remain
//! deferred as documented.

mod analyzer;
pub mod collection;
#[path = "../elib_metadata.rs"]
pub mod elib_metadata;
pub mod file;
mod flow;
mod hir;
pub mod input;
pub mod math;
mod memory;
mod messages;
pub mod module_messages;
mod prelude;
mod standard_modules;
pub mod string;
mod symbols;

#[cfg(test)]
mod tests;

pub use analyzer::{
    analyze, analyze_project, analyze_with_options, analyze_without_prelude, ModuleInput,
    SemanticOptions, SemanticOutput,
};
pub use flow::{
    block_can_complete, block_flow, block_guarantees_return, condition_always_true,
    statement_can_complete, statement_flow, Flow,
};
pub use hir::{
    HirAssign, HirAssignTarget, HirBlock, HirBreak, HirContinue, HirDefine, HirDoWhile,
    HirElseBranch, HirExpr, HirExprKind, HirExternalFunction, HirFor, HirForInitializer,
    HirFunction, HirIf, HirInclude, HirInitializer, HirModule, HirParam, HirProgram, HirReturn,
    HirSimplifiedLoop, HirStmt, HirWhile,
};
pub use memory::{
    expected_header as memory_expected_header, exports as memory_exports,
    header_name as memory_header_name, is_header as is_memory_header, ElibExportSpec,
    ElibModuleSpec, MemoryExport, MemoryExportSpec, ELIB_EXPORTS, ELIB_MODULES,
    FILE_HEADER_ENGLISH, FILE_HEADER_FRENCH, FILE_MODULE_CANONICAL, FILE_TYPE_ENGLISH,
    FILE_TYPE_FRENCH, INPUT_HEADER_ENGLISH, INPUT_HEADER_FRENCH, INPUT_MODULE_CANONICAL,
    MATH_HEADER_ENGLISH, MATH_HEADER_FRENCH, MATH_MODULE_CANONICAL, MATH_TYPE_ENGLISH,
    MATH_TYPE_FRENCH, MEMORY_ALLOCATE_ENGLISH, MEMORY_ALLOCATE_FRENCH, MEMORY_COPY_ENGLISH,
    MEMORY_COPY_FRENCH, MEMORY_EXPORT_SPECS, MEMORY_FILL_ENGLISH, MEMORY_FILL_FRENCH,
    MEMORY_FREE_ENGLISH, MEMORY_FREE_FRENCH, MEMORY_HEADER_ENGLISH, MEMORY_HEADER_FRENCH,
    MEMORY_IMPLEMENTATION_KIND, MEMORY_MODULE_CANONICAL, MEMORY_MODULE_VERSION,
    MEMORY_MOVE_ENGLISH, MEMORY_MOVE_FRENCH, MEMORY_REALLOCATE_ENGLISH, MEMORY_REALLOCATE_FRENCH,
    MEMORY_REQUIRES_NATIVE_RUNTIME, MEMORY_SHARED_IMPLEMENTATION, MEMORY_SIZE_ENGLISH,
    MEMORY_SIZE_FRENCH, STRING_HEADER_ENGLISH, STRING_HEADER_FRENCH, STRING_MODULE_CANONICAL,
    STRING_TYPE_ENGLISH, STRING_TYPE_FRENCH,
};
pub use prelude::{validate_prelude, PreludeExport, PRELUDE_EXPORTS};
pub use standard_modules::{resolve as resolve_standard_module, StandardModule};
pub use symbols::{Scope, ScopeId, ScopeKind, Symbol, SymbolId, SymbolKind, SymbolTable};
