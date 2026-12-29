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
    pub modules: Vec<HirModule>,
    pub functions: Vec<HirFunction>,
    pub external_functions: Vec<HirExternalFunction>,
    pub math_core: bool,
    pub math_decimal: bool,
}

/// One approved native C function declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct HirExternalFunction {
    pub symbol: SymbolId,
    pub name: String,
    pub native_symbol: String,
    pub params: Vec<HirParam>,
    pub return_type: TypeId,
    pub span: Span,
    pub source_index: usize,
}

/// A resolved built-in ELib module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HirModule {
    pub canonical: String,
    pub source_paths: Vec<String>,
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
    /// Canonical project-local module identity.
    pub module: String,
    /// Index into the project source map.
    pub source_index: usize,
    pub is_entry_point: bool,
    /// Whether the function is declared through the module's public header.
    pub is_public: bool,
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
    If(HirIf),
    While(HirWhile),
    For(Box<HirFor>),
    DoWhile(HirDoWhile),
    SimplifiedLoop(HirSimplifiedLoop),
    Break(HirBreak),
    Continue(HirContinue),
    /// A void expression statement (currently restricted to void calls).
    Expression(HirExpr),
}

/// Typed conditional statement.
#[derive(Debug, Clone, PartialEq)]
pub struct HirIf {
    pub condition: HirExpr,
    pub then_block: HirBlock,
    pub else_branch: Option<HirElseBranch>,
    pub span: Span,
}

/// Typed else arm; `else if` is recursive.
#[derive(Debug, Clone, PartialEq)]
pub enum HirElseBranch {
    Block(HirBlock),
    If(Box<HirIf>),
}

/// Typed while loop.
#[derive(Debug, Clone, PartialEq)]
pub struct HirWhile {
    pub condition: HirExpr,
    pub body: HirBlock,
    pub span: Span,
}

/// Typed for loop with its initializer scope.
#[derive(Debug, Clone, PartialEq)]
pub struct HirFor {
    pub scope: ScopeId,
    pub initializer: Option<HirForInitializer>,
    pub condition: Option<HirExpr>,
    pub update: Option<HirAssign>,
    pub body: HirBlock,
    pub span: Span,
}

/// Typed for initializer.
#[derive(Debug, Clone, PartialEq)]
pub enum HirForInitializer {
    Define(HirDefine),
    Assign(HirAssign),
}

/// Typed do-while loop.
#[derive(Debug, Clone, PartialEq)]
pub struct HirDoWhile {
    pub body: HirBlock,
    pub condition: HirExpr,
    pub span: Span,
}

/// Typed simplified range loop (`boucle` / `loop`).
#[derive(Debug, Clone, PartialEq)]
pub struct HirSimplifiedLoop {
    pub counter: SymbolId,
    pub counter_name: String,
    pub counter_ty: TypeId,
    pub implicit_counter: bool,
    pub start: HirExpr,
    pub end: HirExpr,
    pub step: Option<HirExpr>,
    pub body: HirBlock,
    pub loop_span: Span,
    pub span: Span,
}

/// Typed `break` statement.
#[derive(Debug, Clone, PartialEq)]
pub struct HirBreak {
    pub span: Span,
}

/// Typed `continue` statement.
#[derive(Debug, Clone, PartialEq)]
pub struct HirContinue {
    pub span: Span,
}

/// A typed variable declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct HirDefine {
    pub symbol: SymbolId,
    pub name: String,
    pub ty: TypeId,
    pub ty_span: Span,
    pub initializer: HirInitializer,
    pub span: Span,
}

/// Initializer form for a declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum HirInitializer {
    /// Aggregate default initialization (zero/empty recursively).
    None,
    /// Scalar/aggregate value expression (structure copy included).
    Expr(HirExpr),
    /// Positional array or structure initializer list (nested for aggregates).
    List(Vec<HirInitializer>),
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
    /// Member/index lvalue chain.
    Expression {
        expression: HirExpr,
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
    /// Contextually typed null pointer literal. The `ty` of the containing
    /// expression is always a pointer type.
    Null,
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
    Index {
        base: Box<HirExpr>,
        index: Box<HirExpr>,
    },
    /// Checked indexing through a live registered heap allocation base.
    HeapIndex {
        base: Box<HirExpr>,
        index: Box<HirExpr>,
        element_ty: TypeId,
    },
    Member {
        base: Box<HirExpr>,
        struct_id: ec_types::StructId,
        field_index: usize,
    },
    /// Initializer list retained only for type-checked declarations.
    InitializerList {
        elements: Vec<HirExpr>,
    },
    /// Named structure initializer; field indices are resolved and entries are
    /// stored in source order for deterministic materialization.
    NamedInitializer {
        struct_id: ec_types::StructId,
        fields: Vec<(usize, HirInitializer)>,
    },
    /// Typed ELib allocation: `MemoryAllocate<T>(count)`.
    MemoryAllocate {
        element_ty: TypeId,
        count: Box<HirExpr>,
    },
    /// Typed ELib reallocation: `MemoryReallocate<T>(pointer, count)`.
    MemoryReallocate {
        element_ty: TypeId,
        pointer: Box<HirExpr>,
        count: Box<HirExpr>,
    },
    /// ELib release: `MemoryFree(pointer)`.
    MemoryFree {
        pointer: Box<HirExpr>,
    },
    /// Registered allocation byte-size query.
    MemorySize {
        element_ty: TypeId,
        pointer: Box<HirExpr>,
    },
    /// Typed non-overlapping range copy between registered allocations.
    MemoryCopy {
        element_ty: TypeId,
        destination: Box<HirExpr>,
        destination_offset: Box<HirExpr>,
        source: Box<HirExpr>,
        source_offset: Box<HirExpr>,
        count: Box<HirExpr>,
    },
    /// Typed overlapping range move between registered allocations.
    MemoryMove {
        element_ty: TypeId,
        destination: Box<HirExpr>,
        destination_offset: Box<HirExpr>,
        source: Box<HirExpr>,
        source_offset: Box<HirExpr>,
        count: Box<HirExpr>,
    },
    /// DO019 path-based file writing.
    FileWritePath {
        path: Box<HirExpr>,
        content: Box<HirExpr>,
    },
    /// DO020 explicit resource initialization.
    FileInit,
    /// DO020 open through an initialized resource address.
    FileOpen {
        resource: Box<HirExpr>,
        path: Box<HirExpr>,
        mode: crate::file::FileMode,
    },
    /// DO020 close through a resource address.
    FileClose {
        resource: Box<HirExpr>,
    },
    /// DO020 write through a valid open resource.
    FileWrite {
        resource: Box<HirExpr>,
        content: Box<HirExpr>,
        progress: Box<HirExpr>,
    },
    /// DO020 path-based existence query.
    FileExists {
        path: Box<HirExpr>,
        exists: Box<HirExpr>,
    },
    /// DO020 resource size query.
    FileSize {
        resource: Box<HirExpr>,
        size: Box<HirExpr>,
    },
    /// Restricted file-mode constant.
    FileModeConstant {
        mode: crate::file::FileMode,
    },
    /// Restricted file-status constant.
    FileStatusConstant {
        status: crate::file::FileStatus,
    },
    /// DO021 allocation-free owned-string creation.
    DynamicStringCreate,
    /// Append immutable text to an owned dynamic string.
    DynamicStringAppend {
        string: Box<HirExpr>,
        text: Box<HirExpr>,
    },
    /// Internal non-owning string view of an existing owned dynamic string.
    DynamicStringView {
        string: Box<HirExpr>,
    },
    /// Non-owning byte-length query.
    DynamicStringLength {
        string: Box<HirExpr>,
    },
    /// Non-owning capacity query.
    DynamicStringCapacity {
        string: Box<HirExpr>,
    },
    /// DO022 advanced bounded read into owned text.
    FileRead {
        resource: Box<HirExpr>,
        destination: Box<HirExpr>,
        requested: Box<HirExpr>,
        completed: Box<HirExpr>,
    },
    /// DO022 non-consuming EOF query.
    FileEnd {
        resource: Box<HirExpr>,
        end: Box<HirExpr>,
    },
    /// DO022 beginner complete-file read into owned text.
    FileReadPath {
        path: Box<HirExpr>,
        destination: Box<HirExpr>,
    },
    /// DO022 beginner one-line console input into owned text.
    InputLine {
        destination: Box<HirExpr>,
    },
    /// DO023 approved mathematical constant.
    MathConstant {
        constant: crate::math::MathConstant,
    },
    /// DO023 approved mathematical status constant.
    MathStatusConstant {
        status: crate::math::MathStatus,
    },
    /// DO023 beginner mathematical operation with resolved numeric type.
    MathCall {
        operation: crate::math::MathOperation,
        args: Vec<HirExpr>,
    },
    /// DO023 advanced recoverable mathematical operation.
    MathTryCall {
        operation: crate::math::MathOperation,
        args: Vec<HirExpr>,
    },
    /// DO024 approved native C function call.
    ExternalCall {
        symbol: SymbolId,
        args: Vec<HirExpr>,
    },
    /// Reserve usable capacity.
    DynamicStringReserve {
        string: Box<HirExpr>,
        requested: Box<HirExpr>,
    },
    /// Clear logical content while retaining capacity.
    DynamicStringClear {
        string: Box<HirExpr>,
    },
    /// Release owned storage and reset.
    DynamicStringFree {
        string: Box<HirExpr>,
    },
    /// Length-aware owned-vs-owned comparison.
    DynamicStringCompare {
        left: Box<HirExpr>,
        right: Box<HirExpr>,
    },
    /// Typed value fill over a validated registered range.
    MemoryFill {
        element_ty: TypeId,
        destination: Box<HirExpr>,
        offset: Box<HirExpr>,
        count: Box<HirExpr>,
        value: Box<HirExpr>,
    },
    /// Restricted dynamic-array creation with an approved zero capacity.
    DynamicArrayCreate {
        element_ty: TypeId,
        capacity: Box<HirExpr>,
    },
    /// Append one value through a mutable descriptor pointer.
    DynamicArrayAppend {
        array: Box<HirExpr>,
        value: Box<HirExpr>,
        element_ty: TypeId,
    },
    /// Logical element count.
    DynamicArrayLength {
        array: Box<HirExpr>,
    },
    /// Allocated element capacity.
    DynamicArrayCapacity {
        array: Box<HirExpr>,
    },
    /// Resize the logical length, filling newly exposed elements.
    DynamicArrayResize {
        array: Box<HirExpr>,
        length: Box<HirExpr>,
        fill: Box<HirExpr>,
        element_ty: TypeId,
    },
    /// Release backing storage and reset the descriptor.
    DynamicArrayFree {
        array: Box<HirExpr>,
        element_ty: TypeId,
    },
    /// Logical-length-checked element access.
    DynamicArrayIndex {
        array: Box<HirExpr>,
        index: Box<HirExpr>,
        element_ty: TypeId,
    },
    Parenthesized {
        inner: Box<HirExpr>,
    },
}
