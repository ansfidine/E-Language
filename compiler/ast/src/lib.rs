//! Shared abstract syntax tree for E Language.
//!
//! The AST is language-mode independent: French and English programs produce
//! the same node structure, with the same canonical names and semantic
//! intent. Only source spans differ. [`Program::canonical`] renders a
//! span-free, language-free representation used to test bilingual AST parity.

mod canonical;

use ec_diagnostics::Span;
use ec_lexer::LanguageMode;

/// A parsed compilation unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// Source language mode selected by the directive.
    pub language: LanguageMode,
    /// Top-level items in source order.
    pub items: Vec<Item>,
}

impl Program {
    /// Stable, span-free, language-free rendering for parity tests and tooling.
    pub fn canonical(&self) -> String {
        canonical::program(self)
    }
}

/// A top-level item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Include(IncludeDecl),
    Struct(StructDecl),
    Function(FunctionDecl),
    /// Header function declaration without a body.
    Prototype(PrototypeDecl),
    /// Approved native C declaration block.
    ExternalBlock(ExternalBlock),
}

/// `structure Name { type field; ... }` / `struct Name { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDecl {
    pub name: String,
    pub name_span: Span,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

/// One structure field, optionally a fixed array field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDecl {
    pub ty: TypeRef,
    pub name: String,
    pub name_span: Span,
    pub array_dimensions: Vec<ArrayDimension>,
    pub span: Span,
}

/// A compile-time array dimension expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayDimension {
    pub value: Expr,
    pub span: Span,
}

/// One `field: value` entry in a named structure initializer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedField {
    pub name: String,
    pub name_span: Span,
    pub value: Expr,
    pub span: Span,
}

/// `#inclure<path>` / `#include<path>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncludeDecl {
    pub path: String,
    /// `true` for quoted project-local imports, `false` for `<...>`.
    pub quoted: bool,
    pub span: Span,
}

/// A typed function declaration without a body (header prototype).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrototypeDecl {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<Param>,
    pub return_type: TypeRef,
    pub return_array_dimensions: Vec<ArrayDimension>,
    pub span: Span,
}

/// A top-level `extern "C" { ... }` / `externe "C" { ... }` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalBlock {
    /// ABI string literal; must be exactly `C` after validation.
    pub abi: String,
    pub abi_span: Span,
    pub functions: Vec<ExternalFunctionDecl>,
    pub span: Span,
}

/// One declaration-only native C function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalFunctionDecl {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<Param>,
    pub return_type: TypeRef,
    /// Optional `symbol`/`symbole "native_name"` alias.
    pub native_symbol: Option<String>,
    pub native_symbol_span: Option<Span>,
    pub span: Span,
}

/// A function or entry-point declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDecl {
    /// Canonical name: `"main"` for the entry point, the source name otherwise.
    pub name: String,
    /// Whether this is `principal` / `main`.
    pub is_entry_point: bool,
    pub name_span: Span,
    pub params: Vec<Param>,
    /// `None` for the entry point (implicit integer return).
    pub return_type: Option<TypeRef>,
    /// Fixed-array dimensions on the return type (`function integer[3] f()`).
    pub return_array_dimensions: Vec<ArrayDimension>,
    pub body: Block,
    pub span: Span,
}

/// A parameter, optionally an array suffix (`texte argumentV[]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub name_span: Span,
    pub ty: TypeRef,
    /// `true` for `[]` or for fixed `[N]` dimensions.
    pub is_array: bool,
    /// Fixed dimensions; empty for the entry-point argument-vector suffix.
    pub array_dimensions: Vec<ArrayDimension>,
    pub span: Span,
}

/// A type written in the source, with its span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeRef {
    pub kind: TypeKind,
    pub span: Span,
}

/// Type kinds shared by both language modes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Integer,
    Decimal,
    Double,
    Character,
    String,
    Boolean,
    Void,
    Byte,
    Short,
    Long,
    Pointer(Box<TypeRef>),
    /// Restricted generic application. DO017 recognizes only the approved
    /// dynamic-array type; other names are diagnosed by semantic analysis.
    Generic {
        name: String,
        arguments: Vec<TypeRef>,
    },
    /// Named structure type resolved during semantic analysis.
    Named(String),
}

/// A brace-delimited block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub statements: Vec<Stmt>,
    pub span: Span,
}

/// A statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    Block(Block),
    Define(DefineStmt),
    Assign(AssignStmt),
    Display(DisplayStmt),
    Return(ReturnStmt),
    If(IfStmt),
    While(WhileStmt),
    For(Box<ForStmt>),
    DoWhile(DoWhileStmt),
    SimplifiedLoop(Box<SimplifiedLoopStmt>),
    Break(BreakStmt),
    Continue(ContinueStmt),
    /// Expression statement, currently restricted to void calls.
    Expression(Expr),
}

/// `si (condition) { ... } sinon { ... }` / `if (...) { ... } else { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfStmt {
    pub condition: Expr,
    pub then_block: Block,
    pub else_branch: Option<ElseBranch>,
    pub span: Span,
}

/// The optional `else` arm. `else if` is represented recursively.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElseBranch {
    Block(Block),
    If(Box<IfStmt>),
}

/// `tantque (condition) { ... }` / `while (...) { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhileStmt {
    pub condition: Expr,
    pub body: Block,
    pub span: Span,
}

/// `pour (init; condition; update) { ... }` / `for (...) { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForStmt {
    pub initializer: Option<ForInitializer>,
    pub condition: Option<Expr>,
    pub update: Option<AssignStmt>,
    pub body: Block,
    pub span: Span,
}

/// A `for` initializer: declaration or assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForInitializer {
    Define(DefineStmt),
    Assign(AssignStmt),
}

/// `faire { ... } tantque (condition);` / `do { ... } while (...);`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoWhileStmt {
    pub body: Block,
    pub condition: Expr,
    pub span: Span,
}

/// `boucle (de 0 a 4) { ... }` / `loop (from 0 to 4) { ... }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimplifiedLoopStmt {
    /// Explicit counter declaration; `None` means the implicit
    /// `compter`/`counter` binding.
    pub counter: Option<LoopCounterDecl>,
    pub start: Expr,
    pub end: Expr,
    pub step: Option<Expr>,
    pub body: Block,
    /// Span of the `boucle`/`loop` keyword.
    pub loop_span: Span,
    pub span: Span,
}

/// Explicit counter declaration in a simplified-loop header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopCounterDecl {
    pub ty: TypeRef,
    pub name: String,
    pub name_span: Span,
    pub span: Span,
}

/// `arreter;` / `break;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreakStmt {
    pub span: Span,
}

/// `suivant;` / `continue;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContinueStmt {
    pub span: Span,
}

/// `definir entier age = 19;` / `define integer age = 19;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefineStmt {
    pub ty: TypeRef,
    pub name: String,
    pub name_span: Span,
    pub array_dimensions: Vec<ArrayDimension>,
    /// Scalar declarations require an initializer. Aggregate declarations may
    /// omit it and receive deterministic default initialization.
    pub value: Option<Expr>,
    pub span: Span,
}

/// `x = 2;` or `PointerValue(ptr) = 20;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssignStmt {
    pub target: AssignTarget,
    pub value: Expr,
    pub span: Span,
}

/// The left-hand side of an assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignTarget {
    Variable {
        name: String,
        span: Span,
    },
    PointerValue {
        operand: Box<Expr>,
        span: Span,
    },
    /// Member/index/other lvalue chain.
    Expression {
        expression: Box<Expr>,
        span: Span,
    },
}

/// `afficher expr;` / `display expr;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayStmt {
    pub value: Expr,
    pub span: Span,
}

/// `returner expr;` / `return expr;`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReturnStmt {
    pub value: Option<Expr>,
    pub span: Span,
}

/// Arithmetic binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    LogicalAnd,
    LogicalOr,
}

/// Arithmetic unary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Negate,
    Not,
}

/// An expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    IntegerLiteral {
        text: String,
        span: Span,
    },
    FloatLiteral {
        text: String,
        span: Span,
    },
    BooleanLiteral {
        value: bool,
        span: Span,
    },
    CharacterLiteral {
        value: char,
        span: Span,
    },
    StringLiteral {
        value: String,
        span: Span,
    },
    /// `nul` / `null`; typed by its surrounding pointer context.
    NullLiteral {
        span: Span,
    },
    Identifier {
        name: String,
        span: Span,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
        span: Span,
    },
    Call {
        callee: String,
        callee_span: Span,
        type_arguments: Vec<TypeRef>,
        args: Vec<Expr>,
        span: Span,
    },
    Convert {
        ty: TypeRef,
        value: Box<Expr>,
        span: Span,
    },
    PointerAddress {
        operand: Box<Expr>,
        span: Span,
    },
    PointerValue {
        operand: Box<Expr>,
        span: Span,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    Member {
        base: Box<Expr>,
        field: String,
        field_span: Span,
        span: Span,
    },
    InitializerList {
        elements: Vec<Expr>,
        span: Span,
    },
    NamedInitializer {
        type_name: String,
        type_span: Span,
        fields: Vec<NamedField>,
        span: Span,
    },
    Parenthesized {
        inner: Box<Expr>,
        span: Span,
    },
}

impl Expr {
    /// Span of the expression.
    pub fn span(&self) -> Span {
        match self {
            Self::IntegerLiteral { span, .. }
            | Self::FloatLiteral { span, .. }
            | Self::BooleanLiteral { span, .. }
            | Self::CharacterLiteral { span, .. }
            | Self::StringLiteral { span, .. }
            | Self::NullLiteral { span }
            | Self::Identifier { span, .. }
            | Self::Binary { span, .. }
            | Self::Unary { span, .. }
            | Self::Call { span, .. }
            | Self::Convert { span, .. }
            | Self::PointerAddress { span, .. }
            | Self::PointerValue { span, .. }
            | Self::Index { span, .. }
            | Self::Member { span, .. }
            | Self::InitializerList { span, .. }
            | Self::NamedInitializer { span, .. }
            | Self::Parenthesized { span, .. } => *span,
        }
    }
}
