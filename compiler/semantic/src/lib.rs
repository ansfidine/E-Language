//! Semantic analysis and type checking for the E Language compiler (M04.1/M04.2).
//!
//! Implements symbol tables, lexical scopes, identifier resolution, entry-point
//! and function signature validation, the supported primitive/pointer type
//! system, context-sensitive literals, checked constant arithmetic, explicit
//! and implicit conversions, function calls, the integer ELib Prelude and a
//! typed HIR. Runtime checks, include resolution and C generation are deferred.

mod analyzer;
mod flow;
mod hir;
mod messages;
mod prelude;
mod symbols;

#[cfg(test)]
mod tests;

pub use analyzer::{
    analyze, analyze_with_options, analyze_without_prelude, SemanticOptions, SemanticOutput,
};
pub use flow::{
    block_can_complete, block_flow, block_guarantees_return, condition_always_true,
    statement_can_complete, statement_flow, Flow,
};
pub use hir::{
    HirAssign, HirAssignTarget, HirBlock, HirBreak, HirContinue, HirDefine, HirDoWhile,
    HirElseBranch, HirExpr, HirExprKind, HirFor, HirForInitializer, HirFunction, HirIf, HirInclude,
    HirInitializer, HirParam, HirProgram, HirReturn, HirSimplifiedLoop, HirStmt, HirWhile,
};
pub use prelude::{validate_prelude, PreludeExport, PRELUDE_EXPORTS};
pub use symbols::{Scope, ScopeId, ScopeKind, Symbol, SymbolId, SymbolKind, SymbolTable};
