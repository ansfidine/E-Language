//! Resolved HIR preparation (M04.1).
//!
//! The HIR keeps the parser AST's structure, spans, source names and written
//! type syntax, and adds:
//!
//! - [`SymbolId`] for every declaration and identifier reference,
//! - [`ScopeId`] for every block,
//! - [`TypeId`] for every written type occurrence (pending semantic resolution).
//!
//! Semantic type kinds are deliberately absent until the type-system decisions
//! are approved (M04.2).

use ec_ast::TypeRef;
use ec_diagnostics::Span;
use ec_lexer::LanguageMode;
use ec_types::TypeId;

use crate::symbols::{ScopeId, SymbolId};

/// Resolved program prepared for type checking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirProgram {
    pub language: LanguageMode,
    pub includes: Vec<HirInclude>,
    pub functions: Vec<HirFunction>,
}

/// An include directive retained for later module resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirInclude {
    pub path: String,
    pub span: Span,
}

/// A function or entry-point declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirFunction {
    pub symbol: SymbolId,
    pub name: String,
    pub is_entry_point: bool,
    pub name_span: Span,
    pub params: Vec<HirParam>,
    pub return_type: Option<HirType>,
    pub body: HirBlock,
    pub span: Span,
}

/// A parameter resolved to a symbol and a pending type ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirParam {
    pub symbol: SymbolId,
    pub name: String,
    pub ty: HirType,
    pub is_array: bool,
    pub span: Span,
}

/// A written type occurrence with a stable ID; semantic resolution is pending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirType {
    pub id: TypeId,
    pub syntax: TypeRef,
}

/// A block with its scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirBlock {
    pub scope: ScopeId,
    pub statements: Vec<HirStmt>,
    pub span: Span,
}

/// A resolved statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirStmt {
    Block(HirBlock),
    Define(HirDefine),
    Assign(HirAssign),
    Display(HirExpr),
    Return(HirReturn),
}

/// A resolved variable declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirDefine {
    pub symbol: SymbolId,
    pub name: String,
    pub ty: HirType,
    pub value: HirExpr,
    pub span: Span,
}

/// A resolved assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirAssign {
    pub target: HirAssignTarget,
    pub value: HirExpr,
    pub span: Span,
}

/// A resolved assignment target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirAssignTarget {
    Variable {
        name: String,
        symbol: Option<SymbolId>,
        span: Span,
    },
    PointerValue {
        operand: Box<HirExpr>,
        span: Span,
    },
}

/// A resolved return statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirReturn {
    pub value: Option<HirExpr>,
    pub span: Span,
}

/// A resolved expression. Identifier references carry their symbol when found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HirExpr {
    IntegerLiteral {
        text: String,
        span: Span,
    },
    StringLiteral {
        value: String,
        span: Span,
    },
    Identifier {
        name: String,
        symbol: Option<SymbolId>,
        span: Span,
    },
    PointerAddress {
        operand: Box<HirExpr>,
        span: Span,
    },
    PointerValue {
        operand: Box<HirExpr>,
        span: Span,
    },
    Parenthesized {
        inner: Box<HirExpr>,
        span: Span,
    },
}

impl HirExpr {
    /// Source span of the expression.
    pub fn span(&self) -> Span {
        match self {
            Self::IntegerLiteral { span, .. }
            | Self::StringLiteral { span, .. }
            | Self::Identifier { span, .. }
            | Self::PointerAddress { span, .. }
            | Self::PointerValue { span, .. }
            | Self::Parenthesized { span, .. } => *span,
        }
    }
}
