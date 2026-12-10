//! Semantic analysis for the E Language compiler (M04.1).
//!
//! This crate implements the independent semantic infrastructure approved by
//! Development Order 004:
//!
//! - symbol tables with stable [`SymbolId`]s,
//! - program, function and block scopes,
//! - identifier resolution and duplicate detection,
//! - function and entry-point signature validation,
//! - a resolved HIR with symbol IDs, scope IDs and pending type IDs,
//! - localized semantic diagnostics.
//!
//! Type checking, conversions, arithmetic and string semantics are **gated**
//! by the ADR approval package and are not implemented here.

mod analyzer;
mod hir;
mod messages;
mod symbols;

pub use analyzer::{analyze, SemanticOutput};
pub use hir::{
    HirAssign, HirAssignTarget, HirBlock, HirDefine, HirExpr, HirFunction, HirInclude, HirParam,
    HirProgram, HirReturn, HirStmt, HirType,
};
pub use symbols::{Scope, ScopeId, ScopeKind, Symbol, SymbolId, SymbolKind, SymbolTable};
