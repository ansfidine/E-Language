//! Fully typed HIR for the supported language subset (M04.2).
//!
//! Every expression carries a resolved semantic [`TypeId`]. Identifiers carry
//! resolved symbols; calls carry the canonical callee symbol; explicit and
//! implicit conversions are represented as conversion nodes; literals carry
//! decoded values; operators are typed. Source spans are preserved throughout.
//!
//! Invariants:
//! - primitive type IDs are canonical (see `ec-types`),
//! - pointer IDs are interned, so equal pointer types have equal IDs,
//! - the error type is used after a reported error and suppresses cascades,
//! - `HirExpr.ty` is the expression result type; `Convert.from` is the source type,
//! - function return types are always semantic types (`void` where applicable).

use ec_ast::{BinaryOp, UnaryOp};
use ec_diagnostics::Span;
use ec_lexer::LanguageMode;
use ec_types::TypeId;

use crate::symbols::{ScopeId, SymbolId};

/// Typed program prepared for C lowering.
#[derive(Debug, Clone, PartialEq)]
pub struct HirProgram {
    pub language: LanguageMode,
    pub includes: Vec<HirInclude>,
    pub functions: Vec<HirFunction>,
}

/// An include directive retained for future module resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct HirInclude {
    pub path: String,
    pub span: Span,
}

/// A typed function or entry-point declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct HirFunction {
    pub symbol: SymbolId,
    pub name: String,
    pub is_entry_point: bool,
    pub name_span: Span,
    pub params: Vec<HirParam>,
    pub return_type: TypeId,
    pub return_type_span: Option<Span>,
    pub body: HirBlock,
    pub span: Span,
}

/// A typed parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct HirParam {
    pub symbol: SymbolId,
    pub name: String,
    pub ty: TypeId,
    pub ty_span: Span,
    pub is_array: bool,
    pub span: Span,
}

/// A typed block with its lexical scope.
#[derive(Debug, Clone, PartialEq)]
pub struct HirBlock {
    pub scope: ScopeId,
    pub statements: Vec<HirStmt>,
    pub span: Span,
}

/// A typed statement.
#[derive(Debug, Clone, PartialEq)]
pub enum HirStmt {
    Block(HirBlock),
    Define(HirDefine),
    Assign(HirAssign),
    Display(HirExpr),
    Return(HirReturn),
}

/// A typed variable declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct HirDefine {
    pub symbol: SymbolId,
    pub name: String,
    pub ty: TypeId,
    pub ty_span: Span,
    pub value: HirExpr,
    pub span: Span,
}

/// A typed assignment.
#[derive(Debug, Clone, PartialEq)]
pub struct HirAssign {
    pub target: HirAssignTarget,
    pub value: HirExpr,
    pub span: Span,
}

/// A typed assignment target.
#[derive(Debug, Clone, PartialEq)]
pub enum HirAssignTarget {
    Variable {
        name: String,
        symbol: Option<SymbolId>,
        ty: TypeId,
        span: Span,
    },
    PointerValue {
        operand: Box<HirExpr>,
        ty: TypeId,
        span: Span,
    },
}

/// A typed return statement.
#[derive(Debug, Clone, PartialEq)]
pub struct HirReturn {
    pub value: Option<HirExpr>,
    pub span: Span,
}

/// A typed expression with a resolved result type and span.
#[derive(Debug, Clone, PartialEq)]
pub struct HirExpr {
    pub kind: HirExprKind,
    pub ty: TypeId,
    pub span: Span,
}

impl HirExpr {
    /// Source span of the expression.
    pub fn span(&self) -> Span {
        self.span
    }
}

/// Typed expression categories.
#[derive(Debug, Clone, PartialEq)]
pub enum HirExprKind {
    /// Error-recovery placeholder; never reported again.
    Error,
    IntegerLiteral {
        text: String,
        value: i128,
    },
    FloatLiteral {
        text: String,
        value: f64,
    },
    BooleanLiteral {
        value: bool,
    },
    CharacterLiteral {
        value: char,
    },
    StringLiteral {
        value: String,
    },
    Identifier {
        name: String,
        symbol: Option<SymbolId>,
    },
    Binary {
        op: BinaryOp,
        left: Box<HirExpr>,
        right: Box<HirExpr>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<HirExpr>,
    },
    Call {
        symbol: Option<SymbolId>,
        args: Vec<HirExpr>,
    },
    Convert {
        value: Box<HirExpr>,
        explicit: bool,
        from: TypeId,
    },
    PointerAddress {
        operand: Box<HirExpr>,
    },
    PointerValue {
        operand: Box<HirExpr>,
    },
    Parenthesized {
        inner: Box<HirExpr>,
    },
}
