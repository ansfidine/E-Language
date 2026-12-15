//! Localized semantic and type diagnostics (M04.1/M04.2).
//!
//! Stable codes:
//! `E-S0001`–`E-S0009` semantic/scope; `E-T0001`–`E-T0055` types and memory
//! checks. Warnings (`E-S0005`, `E-S0006`, `E-S0008`) do not change the exit
//! status.

use ec_diagnostics::{Diagnostic, Locale, Severity, Span};

use crate::symbols::SymbolKind;

/// Where a type requirement came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypeContext {
    Initializer,
    Assignment,
    Argument,
    Return,
    LoopRange,
    LoopStep,
}

/// Loop-control statement kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopControl {
    Break,
    Continue,
}

/// Specific invalid extended-memory operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MemoryProblem {
    SizeRequiresTypedPointer,
    PointerRequired,
    NullQuery,
    PointerMismatch,
    UnsupportedElement,
    NegativeRange,
}

/// Specific invalid dynamic-array operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CollectionProblem {
    MissingElementType,
    CreateSignature,
    AppendSignature,
    QuerySignature,
    ResizeSignature,
    FreeSignature,
    MutableAccess,
    DescriptorExpression,
    IndexBase,
    InvalidLength,
}

/// Specific invalid pointer operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PointerProblem {
    AddressOfTemporary,
    DereferenceNonPointer,
    PointerToVoid,
    PointerConversion,
    AddressOfLocalEscapes,
    AddressOutlivesPointer,
}

/// A semantic diagnostic message before localization.
#[derive(Debug, Clone)]
pub(crate) enum SemanticMessage {
    DuplicateDeclaration {
        name: String,
        category: SymbolKind,
    },
    UndefinedIdentifier {
        name: String,
        suggestion: Option<String>,
    },
    EntryPointParameterCount {
        found: usize,
    },
    EntryPointFirstParameterType,
    EntryPointSecondParameterType,
    UnresolvedInclude {
        path: String,
    },
    DuplicateMemoryImport {
        path: String,
    },
    MemoryHeaderLanguageMismatch {
        path: String,
        expected: String,
    },
    FileHeaderLanguageMismatch {
        path: String,
        expected: String,
    },
    StringHeaderLanguageMismatch {
        path: String,
        expected: String,
    },
    InputHeaderLanguageMismatch {
        path: String,
        expected: String,
    },
    MathHeaderLanguageMismatch {
        path: String,
        expected: String,
    },
    ShadowedDeclaration {
        name: String,
    },
    UnreachableCode,
    InvalidVariableType {
        type_name: String,
    },
    IncompatibleTypes {
        found: String,
        expected: String,
        context: TypeContext,
    },
    IncorrectArgumentCount {
        function: String,
        expected: usize,
        found: usize,
    },
    InvalidArithmeticOperands {
        left: String,
        right: String,
    },
    InvalidArithmeticOperand {
        found: String,
    },
    IntegerOverflow,
    DivisionByZero {
        remainder: bool,
    },
    InvalidConversion {
        found: String,
        expected: String,
    },
    InvalidPointerOperation {
        problem: PointerProblem,
    },
    InvalidDisplayType {
        found: String,
    },
    ReturnValueInVoid,
    MissingReturnValue,
    MissingReturnStatement,
    InvalidLiteral {
        text: String,
        expected: String,
    },
    NotCallable {
        name: String,
    },
    FunctionUsedAsValue {
        name: String,
    },
    InvalidAssignmentTarget,
    InvalidCharacter,
    InvalidCondition {
        found: String,
    },
    LoopControlOutsideLoop {
        control: LoopControl,
    },
    InvalidComparisonOperands {
        left: String,
        right: String,
        operator: String,
    },
    InvalidLogicalOperand {
        found: String,
    },
    InvalidArrayLength {
        found: String,
    },
    InvalidArrayInitializer {
        expected: usize,
        found: usize,
    },
    InvalidIndexType {
        found: String,
    },
    ConstantIndexOutOfBounds {
        index: i128,
        length: usize,
    },
    UnknownStructure {
        name: String,
        suggestion: Option<String>,
    },
    DuplicateStructure {
        name: String,
    },
    DuplicateField {
        field: String,
    },
    UnknownField {
        field: String,
        structure: String,
    },
    InvalidAggregateLayout {
        reason: String,
    },
    InvalidAggregateUse {
        found: String,
    },
    MissingInitializer {
        name: String,
    },
    InvalidMemberBase {
        found: String,
    },
    InvalidIndexBase {
        found: String,
    },
    InitializerNotAllowed {
        found: String,
    },
    InvalidStructInitializer {
        structure: String,
        expected: usize,
        found: usize,
    },
    InvalidLoopCounterType {
        found: String,
    },
    InvalidLoopStepType {
        found: String,
    },
    InvalidLoopStepValue {
        found: String,
    },
    LoopCounterReadOnly {
        name: String,
    },
    LoopCounterAddress {
        name: String,
    },
    ExpressionTooComplex,
    InitializerTooLarge {
        found: usize,
    },
    DuplicateInitializerField {
        field: String,
    },
    MissingInitializerField {
        field: String,
        structure: String,
    },
    InvalidAllocationCount {
        found: String,
    },
    UnsupportedAllocationType {
        found: String,
    },
    InvalidMemoryRelease,
    InvalidExpressionStatement,
    TypedCallArity {
        function: String,
        expected: usize,
        found: usize,
    },
    UnsupportedTypedCall {
        function: String,
    },
    ForwardByValueStructure {
        structure: String,
        dependency: String,
    },
    RecursiveValueLayout {
        structure: String,
    },
    ImplicitPointerInitialization {
        type_name: String,
    },
    HeapIndexRequiresMemoryModule,
    HeapIndexBaseNotAllocation {
        found: String,
    },
    HeapIndexAssignmentMayInvalidate,
    HeapIndexExpressionMayInvalidate,
    ReallocationCountMayInvalidate,
    EvaluationOrderMayInvalidate,
    DynamicArrayRequiresModule,
    UnsupportedGenericType {
        name: String,
    },
    DynamicArrayDescriptorCopy,
    DynamicArrayDescriptorPosition,
    DynamicArrayNonZeroCapacity,
    UnsupportedDynamicArrayElement {
        found: String,
    },
    DynamicArrayPointerMisuse,
    InvalidCollectionOperation {
        problem: CollectionProblem,
    },
    InvalidMemoryOperation {
        problem: MemoryProblem,
    },
    CollectionRangeMayInvalidate,
    FileWriteRequiresModule,
    FileOperationRequiresModule,
    FileTypeRequiresModule,
    FileResourceCopyForbidden,
    FileAggregatePosition {
        type_name: String,
    },
    FilePointerPosition {
        type_name: String,
    },
    FileResourceReturnForbidden,
    FileOutputPointerInvalid {
        expected: String,
    },
    FileModeInvalid,
    FileConstantReadOnly {
        name: String,
    },
    FileOperationInvalid {
        operation: String,
        reason: String,
    },
    StringOperationRequiresModule,
    StringTypeRequiresModule,
    StringResourceCopyForbidden,
    StringAggregatePosition {
        type_name: String,
    },
    StringPointerPosition {
        type_name: String,
    },
    StringResourceReturnForbidden,
    StringQueryExpressionInvalid,
    InputOperationRequiresModule,
    InputDestinationInvalid,
    TextSourceInvalid,
    WritablePointerProvenanceInvalid,
    MathOperationRequiresModule,
    MathTypeRequiresModule,
    MathConstantReadOnly {
        name: String,
    },
    MathOutputPointerInvalid {
        expected: String,
    },
    WritableOutputParameterReassigned {
        name: String,
    },
    UnsupportedExternalAbiType {
        type_name: String,
    },
    DuplicateExternalDeclaration {
        name: String,
    },
    InvalidNativeSymbol {
        name: String,
    },
    ConflictingExternalDeclaration {
        name: String,
    },
    EmptyExternalBlock,
    DuplicateModule {
        module: String,
    },
    MissingModule {
        module: String,
    },
    ConflictingFunctionDeclaration {
        name: String,
        module: String,
    },
    DuplicateFunctionDefinition {
        name: String,
        module: String,
    },
    MissingFunctionDefinition {
        name: String,
        module: String,
    },
    AmbiguousImportedName {
        name: String,
    },
    MultipleEntryPoints,
    HeaderDependencyRequired {
        module: String,
        name: String,
    },
    HeaderFunctionDefinitionDeferred,
    TooManyFunctions {
        limit: usize,
    },
    TooManyStructures {
        limit: usize,
    },
    NullRequiresPointerContext {
        found: Option<String>,
    },
    NullComparisonRequiresPointer,
    NullDereference,
}

impl SemanticMessage {
    /// Stable, language-independent code.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::DuplicateDeclaration { .. } => "E-S0001",
            Self::UndefinedIdentifier { .. } => "E-S0002",
            Self::EntryPointParameterCount { .. } => "E-S0003",
            Self::EntryPointFirstParameterType | Self::EntryPointSecondParameterType => "E-S0004",
            Self::UnresolvedInclude { .. } => "E-S0005",
            Self::DuplicateMemoryImport { .. } => "E-S0008",
            Self::MemoryHeaderLanguageMismatch { .. } => "E-S0009",
            Self::FileHeaderLanguageMismatch { .. } => "E-S0011",
            Self::StringHeaderLanguageMismatch { .. } => "E-S0012",
            Self::InputHeaderLanguageMismatch { .. } => "E-S0013",
            Self::MathHeaderLanguageMismatch { .. } => "E-S0014",
            Self::ShadowedDeclaration { .. } => "E-S0006",
            Self::UnreachableCode => "E-S0007",
            Self::InvalidVariableType { .. } => "E-T0001",
            Self::IncompatibleTypes { .. } => "E-T0002",
            Self::IncorrectArgumentCount { .. } => "E-T0005",
            Self::InvalidArithmeticOperands { .. } => "E-T0006",
            Self::InvalidArithmeticOperand { .. } => "E-T0006",
            Self::IntegerOverflow => "E-T0007",
            Self::DivisionByZero { .. } => "E-T0008",
            Self::InvalidConversion { .. } => "E-T0009",
            Self::InvalidPointerOperation { .. } => "E-T0010",
            Self::InvalidDisplayType { .. } => "E-T0011",
            Self::ReturnValueInVoid => "E-T0012",
            Self::MissingReturnValue => "E-T0013",
            Self::MissingReturnStatement => "E-T0014",
            Self::InvalidLiteral { .. } => "E-T0015",
            Self::NotCallable { .. } => "E-T0016",
            Self::FunctionUsedAsValue { .. } => "E-T0017",
            Self::InvalidAssignmentTarget => "E-T0018",
            Self::InvalidCharacter => "E-T0019",
            Self::InvalidCondition { .. } => "E-T0020",
            Self::LoopControlOutsideLoop { .. } => "E-T0021",
            Self::InvalidComparisonOperands { .. } => "E-T0022",
            Self::InvalidLogicalOperand { .. } => "E-T0023",
            Self::InvalidArrayLength { .. } => "E-T0024",
            Self::InvalidArrayInitializer { .. } => "E-T0025",
            Self::InvalidIndexType { .. } => "E-T0026",
            Self::ConstantIndexOutOfBounds { .. } => "E-T0027",
            Self::UnknownStructure { .. } => "E-T0028",
            Self::DuplicateStructure { .. } | Self::DuplicateField { .. } => "E-T0029",
            Self::UnknownField { .. } => "E-T0030",
            Self::InvalidAggregateLayout { .. } => "E-T0031",
            Self::InvalidAggregateUse { .. } => "E-T0032",
            Self::MissingInitializer { .. } => "E-T0033",
            Self::InvalidMemberBase { .. } => "E-T0034",
            Self::InvalidIndexBase { .. } => "E-T0035",
            Self::InitializerNotAllowed { .. } => "E-T0036",
            Self::InvalidStructInitializer { .. } => "E-T0037",
            Self::InvalidLoopCounterType { .. } => "E-T0038",
            Self::InvalidLoopStepType { .. } => "E-T0039",
            Self::InvalidLoopStepValue { .. } => "E-T0040",
            Self::LoopCounterReadOnly { .. } => "E-T0041",
            Self::LoopCounterAddress { .. } => "E-T0042",
            Self::ExpressionTooComplex => "E-T0043",
            Self::InitializerTooLarge { .. } => "E-T0044",
            Self::DuplicateInitializerField { .. } => "E-T0045",
            Self::MissingInitializerField { .. } => "E-T0046",
            Self::InvalidAllocationCount { .. } => "E-T0050",
            Self::UnsupportedAllocationType { .. } => "E-T0051",
            Self::InvalidMemoryRelease => "E-T0052",
            Self::InvalidExpressionStatement => "E-T0053",
            Self::TypedCallArity { .. } => "E-T0054",
            Self::UnsupportedTypedCall { .. } => "E-T0055",
            Self::ForwardByValueStructure { .. } => "E-T0056",
            Self::RecursiveValueLayout { .. } => "E-T0057",
            Self::ImplicitPointerInitialization { .. } => "E-T0058",
            Self::HeapIndexRequiresMemoryModule => "E-T0060",
            Self::HeapIndexBaseNotAllocation { .. } => "E-T0061",
            Self::HeapIndexAssignmentMayInvalidate => "E-T0062",
            Self::HeapIndexExpressionMayInvalidate => "E-T0063",
            Self::ReallocationCountMayInvalidate => "E-T0064",
            Self::EvaluationOrderMayInvalidate => "E-T0065",
            Self::DynamicArrayRequiresModule => "E-T0066",
            Self::UnsupportedGenericType { .. } => "E-T0067",
            Self::DynamicArrayDescriptorCopy => "E-T0068",
            Self::DynamicArrayDescriptorPosition => "E-T0069",
            Self::InvalidCollectionOperation { .. } => "E-T0070",
            Self::DynamicArrayNonZeroCapacity => "E-T0071",
            Self::UnsupportedDynamicArrayElement { .. } => "E-T0072",
            Self::DynamicArrayPointerMisuse => "E-T0073",
            Self::InvalidMemoryOperation { .. } => "E-T0074",
            Self::CollectionRangeMayInvalidate => "E-T0075",
            Self::FileWriteRequiresModule => "E-T0076",
            Self::FileOperationRequiresModule => "E-T0077",
            Self::FileTypeRequiresModule => "E-T0078",
            Self::FileResourceCopyForbidden => "E-T0079",
            Self::FileAggregatePosition { .. } => "E-T0080",
            Self::FilePointerPosition { .. } => "E-T0081",
            Self::FileResourceReturnForbidden => "E-T0082",
            Self::FileOutputPointerInvalid { .. } => "E-T0083",
            Self::FileModeInvalid => "E-T0084",
            Self::FileConstantReadOnly { .. } => "E-T0085",
            Self::FileOperationInvalid { .. } => "E-T0086",
            Self::StringOperationRequiresModule => "E-T0087",
            Self::StringTypeRequiresModule => "E-T0088",
            Self::StringResourceCopyForbidden => "E-T0089",
            Self::StringAggregatePosition { .. } => "E-T0090",
            Self::StringPointerPosition { .. } => "E-T0091",
            Self::StringResourceReturnForbidden => "E-T0092",
            Self::StringQueryExpressionInvalid => "E-T0093",
            Self::InputOperationRequiresModule => "E-T0094",
            Self::InputDestinationInvalid => "E-T0095",
            Self::TextSourceInvalid => "E-T0096",
            Self::WritablePointerProvenanceInvalid => "E-T0097",
            Self::MathOperationRequiresModule => "E-T0100",
            Self::MathTypeRequiresModule => "E-T0101",
            Self::MathConstantReadOnly { .. } => "E-T0102",
            Self::MathOutputPointerInvalid { .. } => "E-T0103",
            Self::WritableOutputParameterReassigned { .. } => "E-T0105",
            Self::UnsupportedExternalAbiType { .. } => "E-T0106",
            Self::DuplicateExternalDeclaration { .. } => "E-T0107",
            Self::InvalidNativeSymbol { .. } => "E-T0108",
            Self::EmptyExternalBlock => "E-T0109",
            Self::ConflictingExternalDeclaration { .. } => "E-T0112",
            Self::DuplicateModule { .. } => "E-M0001",
            Self::MissingModule { .. } => "E-M0002",
            Self::ConflictingFunctionDeclaration { .. } => "E-M0003",
            Self::DuplicateFunctionDefinition { .. } => "E-M0004",
            Self::MissingFunctionDefinition { .. } => "E-M0005",
            Self::AmbiguousImportedName { .. } => "E-M0006",
            Self::MultipleEntryPoints => "E-M0007",
            Self::HeaderDependencyRequired { .. } => "E-M0024",
            Self::HeaderFunctionDefinitionDeferred => "E-M0009",
            Self::TooManyFunctions { .. } => "E-M0026",
            Self::TooManyStructures { .. } => "E-M0027",
            Self::NullRequiresPointerContext { .. } => "E-T0047",
            Self::NullComparisonRequiresPointer => "E-T0048",
            Self::NullDereference => "E-T0049",
        }
    }

    /// Severity; shadowing and unresolved includes are warnings.
    pub(crate) fn severity(&self) -> Severity {
        match self {
            Self::UnresolvedInclude { .. }
            | Self::DuplicateMemoryImport { .. }
            | Self::ShadowedDeclaration { .. }
            | Self::UnreachableCode => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// Render the message in `locale`.
    pub(crate) fn render(&self, locale: Locale) -> String {
        match locale {
            Locale::English => self.render_english(),
            Locale::French => self.render_french(),
        }
    }

    /// Build a localized diagnostic.
    pub(crate) fn to_diagnostic(
        &self,
        locale: Locale,
        span: impl Into<Option<Span>>,
    ) -> Diagnostic {
        let message = self.render(locale);
        match self.severity() {
            Severity::Warning => Diagnostic::warning(self.code(), message, span),
            _ => Diagnostic::error(self.code(), message, span),
        }
    }

    fn render_english(&self) -> String {
        match self {
            Self::DuplicateDeclaration { name, category } => format!(
                "duplicate {} `{name}` in the same scope",
                category_english(*category)
            ),
            Self::UndefinedIdentifier { name, suggestion } => match suggestion {
                Some(suggestion) => format!(
                    "undefined identifier `{name}`; did you mean `{suggestion}`? (keywords are case-sensitive)"
                ),
                None => format!("undefined identifier `{name}`"),
            },
            Self::EntryPointParameterCount { found } => format!(
                "the entry point must take no parameters or exactly two parameters (`argumentC`, `argumentV`), found {found}"
            ),
            Self::EntryPointFirstParameterType => {
                "the first entry-point parameter (`argumentC`) must have type `integer`".to_string()
            }
            Self::EntryPointSecondParameterType => {
                "the second entry-point parameter (`argumentV`) must be an array of `string` (`texte argumentV[]`)".to_string()
            }
            Self::UnresolvedInclude { path } => format!(
                "include `{path}` is not resolved yet; imported declarations are not validated"
            ),
            Self::DuplicateMemoryImport { path } => format!(
                "memory module header `{path}` is already imported; the canonical module is loaded once"
            ),
            Self::MemoryHeaderLanguageMismatch { path, expected } => format!(
                "memory module header `{path}` does not match the program language; use `{expected}`"
            ),
            Self::FileHeaderLanguageMismatch { path, expected } => format!(
                "file module header `{path}` does not match the program language; use `{expected}`"
            ),
            Self::StringHeaderLanguageMismatch { path, expected } => format!(
                "string module header `{path}` does not match the program language; use `{expected}`"
            ),
            Self::InputHeaderLanguageMismatch { path, expected } => format!(
                "input module header `{path}` does not match the program language; use `{expected}`"
            ),
            Self::ShadowedDeclaration { name } => format!(
                "declaration `{name}` shadows an outer declaration"
            ),
            Self::UnreachableCode => "unreachable statement".to_string(),
            Self::InvalidVariableType { type_name } => {
                format!("type `{type_name}` cannot be used for a variable")
            }
            Self::IncompatibleTypes {
                found,
                expected,
                context,
            } => format!(
                "cannot use a value of type `{found}` as `{expected}` in {}",
                context_english(*context)
            ),
            Self::IncorrectArgumentCount {
                function,
                expected,
                found,
            } => format!(
                "function `{function}` expects {expected} argument(s), found {found}"
            ),
            Self::InvalidArithmeticOperands { left, right } => {
                format!("invalid arithmetic operands: `{left}` and `{right}`")
            }
            Self::InvalidArithmeticOperand { found } => {
                format!("invalid arithmetic operand of type `{found}`")
            }
            Self::IntegerOverflow => "integer overflow in constant expression".to_string(),
            Self::DivisionByZero { remainder } => {
                if *remainder {
                    "remainder by zero in constant expression".to_string()
                } else {
                    "division by zero in constant expression".to_string()
                }
            }
            Self::InvalidConversion { found, expected } => {
                format!("cannot convert `{found}` to `{expected}`")
            }
            Self::InvalidPointerOperation { problem } => pointer_english(*problem).to_string(),
            Self::InvalidDisplayType { found } => {
                format!("values of type `{found}` cannot be displayed")
            }
            Self::ReturnValueInVoid => "a void function cannot return a value".to_string(),
            Self::MissingReturnValue => {
                "a non-void function must return a value".to_string()
            }
            Self::MissingReturnStatement => {
                "missing return statement in a non-void function".to_string()
            }
            Self::InvalidLiteral { text, expected } => {
                format!("invalid `{expected}` literal `{text}`")
            }
            Self::NotCallable { name } => format!("`{name}` is not a function"),
            Self::FunctionUsedAsValue { name } => {
                format!("function `{name}` cannot be used as a value")
            }
            Self::InvalidAssignmentTarget => "this expression is not assignable".to_string(),
            Self::InvalidCharacter => "invalid character value".to_string(),
            Self::InvalidCondition { found } => format!(
                "a condition must have type `boolean`, found `{found}`; numeric truthiness is not supported"
            ),
            Self::LoopControlOutsideLoop { control } => format!(
                "`{}` is only allowed inside a loop",
                match control {
                    LoopControl::Break => "break/arreter",
                    LoopControl::Continue => "continue/suivant",
                }
            ),
            Self::InvalidComparisonOperands {
                left,
                right,
                operator,
            } => format!("cannot compare `{left}` and `{right}` with `{operator}`"),
            Self::InvalidLogicalOperand { found } => format!(
                "logical operators require `boolean` operands, found `{found}`"
            ),
            Self::InvalidArrayLength { found } => format!(
                "array length must be a positive compile-time integer constant, found `{found}`"
            ),
            Self::InvalidArrayInitializer { expected, found } => format!(
                "initializer list has {found} element(s), expected exactly {expected}"
            ),
            Self::InvalidIndexType { found } => {
                format!("array index must be an integer, found `{found}`")
            }
            Self::ConstantIndexOutOfBounds { index, length } => format!(
                "constant array index {index} is out of bounds for length {length}"
            ),
            Self::UnknownStructure { name, suggestion } => match suggestion {
                Some(suggestion) => format!(
                    "unknown structure type `{name}`; did you mean `{suggestion}`?"
                ),
                None => format!("unknown structure type `{name}`"),
            },
            Self::DuplicateStructure { name } => {
                format!("duplicate structure declaration `{name}`")
            }
            Self::DuplicateField { field } => {
                format!("duplicate field `{field}` in structure")
            }
            Self::UnknownField { field, structure } => {
                format!("structure `{structure}` has no field `{field}`")
            }
            Self::InvalidAggregateLayout { reason } => {
                format!("invalid aggregate layout: {reason}")
            }
            Self::InvalidAggregateUse { found } => format!(
                "aggregate value of type `{found}` is not supported in this position yet"
            ),
            Self::MissingInitializer { name } => format!(
                "`{name}` requires an initializer because it is not an aggregate type"
            ),
            Self::InvalidMemberBase { found } => {
                format!("member access requires a structure value, found `{found}`")
            }
            Self::InvalidIndexBase { found } => {
                format!("indexing requires an array value, found `{found}`")
            }
            Self::InitializerNotAllowed { found } => format!(
                "an initializer list is not allowed for a value of type `{found}` in this position"
            ),
            Self::InvalidStructInitializer {
                structure,
                expected,
                found,
            } => format!(
                "initializer list for structure `{structure}` has {found} element(s), expected exactly {expected}"
            ),
            Self::InvalidLoopCounterType { found } => format!(
                "simplified-loop counters must have an integer type, found `{found}`"
            ),
            Self::InvalidLoopStepType { found } => format!(
                "simplified-loop step must be an integer magnitude, found `{found}`"
            ),
            Self::InvalidLoopStepValue { found } => format!(
                "simplified-loop step must be strictly positive, found `{found}`"
            ),
            Self::LoopCounterReadOnly { name } => {
                format!("loop counter `{name}` is read-only inside the loop")
            }
            Self::LoopCounterAddress { name } => format!(
                "the address of loop counter `{name}` cannot be taken inside the loop"
            ),
            Self::ExpressionTooComplex => {
                "expression is too deeply nested or too complex to analyze safely".to_string()
            }
            Self::InitializerTooLarge { found } => format!(
                "initializer list has {found} elements, exceeding the compiler limit"
            ),
            Self::DuplicateInitializerField { field } => {
                format!("initializer specifies field `{field}` more than once")
            }
            Self::MissingInitializerField { field, structure } => format!(
                "named initializer for `{structure}` is missing field `{field}`"
            ),
            Self::InvalidAllocationCount { found } => format!(
                "memory allocation count must be a non-negative integer, found `{found}`"
            ),
            Self::UnsupportedAllocationType { found } => {
                format!("type `{found}` cannot be allocated by the memory module")
            }
            Self::InvalidMemoryRelease => {
                "MemoryFree cannot release automatic or interior storage".to_string()
            }
            Self::InvalidExpressionStatement => {
                "expression statements are restricted to calls returning void".to_string()
            }
            Self::TypedCallArity { function, expected, found } => format!(
                "`{function}` expects {expected} type argument(s), found {found}"
            ),
            Self::UnsupportedTypedCall { function } => format!(
                "`{function}` does not accept typed library-call type arguments"
            ),
            Self::ForwardByValueStructure {
                structure,
                dependency,
            } => format!(
                "structure `{structure}` cannot embed later by-value structure `{dependency}`; use a pointer for forward references"
            ),
            Self::RecursiveValueLayout { structure } => format!(
                "structure `{structure}` has an infinitely recursive by-value layout"
            ),
            Self::ImplicitPointerInitialization { type_name } => format!(
                "`{type_name}` contains pointer fields and requires explicit initialization"
            ),
            Self::HeapIndexRequiresMemoryModule => {
                "checked heap-pointer indexing requires an explicit memory-module import"
                    .to_string()
            }
            Self::HeapIndexBaseNotAllocation { found } => format!(
                "`{found}` is automatic storage, not a live heap-array allocation base"
            ),
            Self::HeapIndexAssignmentMayInvalidate => {
                "right-hand side may release or reallocate the indexed allocation; use a temporary"
                    .to_string()
            }
            Self::HeapIndexExpressionMayInvalidate => {
                "index expression may release or reallocate the indexed allocation; evaluate it before taking the base"
                    .to_string()
            }
            Self::ReallocationCountMayInvalidate => {
                "reallocation count expression may release or reallocate the pointer argument; use a temporary"
                    .to_string()
            }
            Self::EvaluationOrderMayInvalidate => {
                "a later argument may release or reallocate a pointer evaluated earlier; use a temporary in a separate statement"
                    .to_string()
            }
            Self::DynamicArrayRequiresModule => {
                "dynamic arrays require an explicit `collection.eh` import".to_string()
            }
            Self::UnsupportedGenericType { name } => format!(
                "generic type `{name}` is not supported; only the approved dynamic-array type is available"
            ),
            Self::DynamicArrayDescriptorCopy => {
                "dynamic-array descriptors cannot be copied; use the explicit collection operations"
                    .to_string()
            }
            Self::DynamicArrayDescriptorPosition => {
                "dynamic-array descriptors are not allowed in this type position"
                    .to_string()
            }
            Self::DynamicArrayNonZeroCapacity => {
                "nonzero initial dynamic-array capacity is not finalized; create an empty array and append or resize"
                    .to_string()
            }
            Self::UnsupportedDynamicArrayElement { found } => format!(
                "element type `{found}` is not supported by the initial dynamic-array implementation"
            ),
            Self::DynamicArrayPointerMisuse => {
                "pointer access to a dynamic-array descriptor is restricted to the approved mutable collection operations"
                    .to_string()
            }
            Self::CollectionRangeMayInvalidate => {
                "the assignment RHS may append, resize or release a dynamic array, invalidating an indexed assignment target; use a temporary value in a separate statement"
                    .to_string()
            }
            Self::FileWriteRequiresModule => {
                "file writing requires an explicit `file.eh` import".to_string()
            }
            Self::FileOperationRequiresModule => {
                "file operations require an explicit `file.eh` import".to_string()
            }
            Self::FileTypeRequiresModule => {
                "file types require an explicit `file.eh` import".to_string()
            }
            Self::FileResourceCopyForbidden => {
                "a file resource cannot be copied or assigned; use an authorized pointer/reference"
                    .to_string()
            }
            Self::FileAggregatePosition { type_name } => format!(
                "file resource type `{type_name}` cannot be stored in a structure, fixed array or dynamic array"
            ),
            Self::FilePointerPosition { type_name } => format!(
                "file resource pointer `{type_name}` cannot be stored in an aggregate or collection"
            ),
            Self::FileResourceReturnForbidden => {
                "a file resource or resource pointer cannot be returned by value from a function"
                    .to_string()
            }
            Self::FileOutputPointerInvalid { expected } => format!(
                "file output pointer must be a non-null address of a writable `{expected}` variable"
            ),
            Self::FileModeInvalid => {
                "file mode must be one of the approved mode constants".to_string()
            }
            Self::FileConstantReadOnly { name } => {
                format!("file constant `{name}` is read-only")
            }
            Self::FileOperationInvalid { operation, reason } => {
                format!("invalid file operation `{operation}`: {reason}")
            }
            Self::StringOperationRequiresModule => {
                "string operations require an explicit `string.eh` import".to_string()
            }
            Self::InputOperationRequiresModule => {
                "console input requires an explicit `input.eh` import".to_string()
            }
            Self::InputDestinationInvalid => {
                "console input destination must be a non-null address of an owned dynamic string"
                    .to_string()
            }
            Self::TextSourceInvalid => {
                "text source must be immutable `string`/`texte` text or an existing owned `DynamicString` identifier"
                    .to_string()
            }
            Self::WritablePointerProvenanceInvalid => {
                "writable output pointer must be a direct local address or an approved forwarded output parameter; heap, member, index, null and unknown-provenance pointers are not accepted"
                    .to_string()
            }
            Self::MathHeaderLanguageMismatch { path, expected } => format!(
                "math module header `{path}` does not match the program language; use `{expected}`"
            ),
            Self::MathOperationRequiresModule => {
                "mathematical operations require an explicit `math.eh` import".to_string()
            }
            Self::MathTypeRequiresModule => {
                "mathematical status types require an explicit `math.eh` import".to_string()
            }
            Self::MathConstantReadOnly { name } => {
                format!("mathematical constant `{name}` is read-only")
            }
            Self::MathOutputPointerInvalid { expected } => format!(
                "mathematical output pointer must be a non-null address of a writable `{expected}` variable or approved forwarded output parameter"
            ),
            Self::WritableOutputParameterReassigned { name } => format!(
                "writable output parameter `{name}` must not be reassigned or have its address taken"
            ),
            Self::UnsupportedExternalAbiType { type_name } => format!(
                "type `{type_name}` is not supported by the initial scalar native C ABI"
            ),
            Self::DuplicateExternalDeclaration { name } => {
                format!("duplicate native C declaration `{name}`")
            }
            Self::InvalidNativeSymbol { name } => {
                format!("`{name}` is not a valid native C symbol name")
            }
            Self::ConflictingExternalDeclaration { name } => format!(
                "native C declaration `{name}` conflicts with an existing external signature"
            ),
            Self::EmptyExternalBlock => {
                "an external C declaration block must contain at least one function".to_string()
            }
            Self::StringTypeRequiresModule => {
                "dynamic string types require an explicit `string.eh` import".to_string()
            }
            Self::StringResourceCopyForbidden => {
                "a dynamic string cannot be copied or assigned; use an authorized pointer/reference"
                    .to_string()
            }
            Self::StringAggregatePosition { type_name } => format!(
                "dynamic string type `{type_name}` cannot be stored in a structure, fixed array or dynamic array"
            ),
            Self::StringPointerPosition { type_name } => format!(
                "dynamic string pointer `{type_name}` cannot be stored in an aggregate or collection"
            ),
            Self::StringResourceReturnForbidden => {
                "a dynamic string or dynamic-string pointer cannot be returned by value from a function"
                    .to_string()
            }
            Self::StringQueryExpressionInvalid => {
                "string length/capacity/comparison requires an existing dynamic-string variable"
                    .to_string()
            }
            Self::InvalidMemoryOperation { problem } => match problem {
                MemoryProblem::SizeRequiresTypedPointer => {
                    "MemorySize requires a typed registered pointer".to_string()
                }
                MemoryProblem::PointerRequired => {
                    "extended memory operations require typed pointer arguments".to_string()
                }
                MemoryProblem::NullQuery => {
                    "MemorySize requires a registered non-null allocation".to_string()
                }
                MemoryProblem::PointerMismatch => {
                    "MemoryCopy and MemoryMove require source and destination pointers of the same element type"
                        .to_string()
                }
                MemoryProblem::UnsupportedElement => {
                    "this element type is not supported by the extended memory operations"
                        .to_string()
                }
                MemoryProblem::NegativeRange => {
                    "memory offsets and counts must be non-negative".to_string()
                }
            },
            Self::InvalidCollectionOperation { problem } => match problem {
                CollectionProblem::MissingElementType => {
                    "the dynamic-array type requires exactly one element type argument".to_string()
                }
                CollectionProblem::CreateSignature => {
                    "ArrayCreate requires exactly one element type argument and a capacity of zero"
                        .to_string()
                }
                CollectionProblem::AppendSignature => {
                    "ArrayAppend requires PointerAddress(descriptor) and exactly one value"
                        .to_string()
                }
                CollectionProblem::QuerySignature => {
                    "ArrayLength and ArrayCapacity require exactly one descriptor variable"
                        .to_string()
                }
                CollectionProblem::ResizeSignature => {
                    "ArrayResize requires PointerAddress(descriptor), a new length and a fill value"
                        .to_string()
                }
                CollectionProblem::FreeSignature => {
                    "ArrayFree requires PointerAddress(descriptor)".to_string()
                }
                CollectionProblem::MutableAccess => {
                    "this collection operation requires explicit mutable access through PointerAddress(descriptor)"
                        .to_string()
                }
                CollectionProblem::DescriptorExpression => {
                    "collection operations require a descriptor variable".to_string()
                }
                CollectionProblem::IndexBase => {
                    "dynamic-array indexing requires a descriptor variable".to_string()
                }
                CollectionProblem::InvalidLength => {
                    "the requested dynamic-array length is invalid".to_string()
                }
            },
            Self::DuplicateModule { module } => format!("module `{module}` is loaded more than once"),
            Self::MissingModule { module } => format!("dependency module `{module}` was not resolved"),
            Self::ConflictingFunctionDeclaration { name, module } => format!(
                "conflicting declarations for function `{name}` in module `{module}`"
            ),
            Self::DuplicateFunctionDefinition { name, module } => format!(
                "duplicate definition of function `{name}` in module `{module}`"
            ),
            Self::MissingFunctionDefinition { name, module } => format!(
                "function `{name}` declared in module `{module}` has no implementation"
            ),
            Self::AmbiguousImportedName { name } => format!(
                "imported name `{name}` is ambiguous; modules expose conflicting declarations"
            ),
            Self::MultipleEntryPoints => {
                "a complete project must contain exactly one entry point".to_string()
            }
            Self::HeaderDependencyRequired { module, name } => format!(
                "public declaration `{name}` in module `{module}` uses a type that is not visible through the header's own dependencies"
            ),
            Self::HeaderFunctionDefinitionDeferred => {
                "header files may declare functions but not define bodies".to_string()
            }
            Self::TooManyFunctions { limit } => format!(
                "project exceeds the semantic limit of {limit} function declarations"
            ),
            Self::TooManyStructures { limit } => format!(
                "project exceeds the semantic limit of {limit} nominal structures"
            ),
            Self::NullRequiresPointerContext { found } => match found {
                Some(found) => format!(
                    "`null` requires a pointer type context, but `{found}` was expected here"
                ),
                None => "`null` requires a pointer type context".to_string(),
            },
            Self::NullComparisonRequiresPointer => {
                "`null` can only be compared with a typed pointer using `==` or `!=`".to_string()
            }
            Self::NullDereference => {
                "this pointer is definitely null and cannot be dereferenced".to_string()
            }
        }
    }

    fn render_french(&self) -> String {
        match self {
            Self::DuplicateDeclaration { name, category } => format!(
                "déclaration en double : {} `{name}` dans la même portée",
                category_french(*category)
            ),
            Self::UndefinedIdentifier { name, suggestion } => match suggestion {
                Some(suggestion) => format!(
                    "identifiant `{name}` non défini ; vouliez-vous dire `{suggestion}` ? (les mots-clés sont sensibles à la casse)"
                ),
                None => format!("identifiant `{name}` non défini"),
            },
            Self::EntryPointParameterCount { found } => format!(
                "le point d'entrée doit prendre aucun paramètre ou exactement deux paramètres (`argumentC`, `argumentV`), trouvé {found}"
            ),
            Self::EntryPointFirstParameterType => {
                "le premier paramètre du point d'entrée (`argumentC`) doit avoir le type `entier`".to_string()
            }
            Self::EntryPointSecondParameterType => {
                "le second paramètre du point d'entrée (`argumentV`) doit être un tableau de `texte` (`texte argumentV[]`)".to_string()
            }
            Self::UnresolvedInclude { path } => format!(
                "l'inclusion `{path}` n'est pas encore résolue ; les déclarations importées ne sont pas validées"
            ),
            Self::DuplicateMemoryImport { path } => format!(
                "l'en-tête du module mémoire `{path}` est déjà importé ; le module canonique n'est chargé qu'une fois"
            ),
            Self::MemoryHeaderLanguageMismatch { path, expected } => format!(
                "l'en-tête `{path}` ne correspond pas à la langue du programme ; utilisez `{expected}`"
            ),
            Self::FileHeaderLanguageMismatch { path, expected } => format!(
                "l'en-tête du module fichier `{path}` ne correspond pas à la langue du programme ; utilisez `{expected}`"
            ),
            Self::StringHeaderLanguageMismatch { path, expected } => format!(
                "l'en-tête du module texte `{path}` ne correspond pas à la langue du programme ; utilisez `{expected}`"
            ),
            Self::InputHeaderLanguageMismatch { path, expected } => format!(
                "l'en-tête du module d'entrée `{path}` ne correspond pas à la langue du programme ; utilisez `{expected}`"
            ),
            Self::ShadowedDeclaration { name } => format!(
                "la déclaration `{name}` masque une déclaration externe"
            ),
            Self::UnreachableCode => "instruction inatteignable".to_string(),
            Self::InvalidVariableType { type_name } => {
                format!("le type `{type_name}` ne peut pas être utilisé pour une variable")
            }
            Self::IncompatibleTypes {
                found,
                expected,
                context,
            } => format!(
                "impossible d'utiliser une valeur de type `{found}` comme `{expected}` dans {}",
                context_french(*context)
            ),
            Self::IncorrectArgumentCount {
                function,
                expected,
                found,
            } => format!(
                "la fonction `{function}` attend {expected} argument(s), trouvé {found}"
            ),
            Self::InvalidArithmeticOperands { left, right } => {
                format!("opérandes arithmétiques invalides : `{left}` et `{right}`")
            }
            Self::InvalidArithmeticOperand { found } => {
                format!("opérande arithmétique invalide de type `{found}`")
            }
            Self::IntegerOverflow => {
                "dépassement d'entier dans une expression constante".to_string()
            }
            Self::DivisionByZero { remainder } => {
                if *remainder {
                    "reste de division par zéro dans une expression constante".to_string()
                } else {
                    "division par zéro dans une expression constante".to_string()
                }
            }
            Self::InvalidConversion { found, expected } => {
                format!("conversion impossible de `{found}` vers `{expected}`")
            }
            Self::InvalidPointerOperation { problem } => pointer_french(*problem).to_string(),
            Self::InvalidDisplayType { found } => {
                format!("les valeurs de type `{found}` ne peuvent pas être affichées")
            }
            Self::ReturnValueInVoid => {
                "une fonction vide ne peut pas retourner de valeur".to_string()
            }
            Self::MissingReturnValue => {
                "une fonction non vide doit retourner une valeur".to_string()
            }
            Self::MissingReturnStatement => {
                "instruction de retour manquante dans une fonction non vide".to_string()
            }
            Self::InvalidLiteral { text, expected } => {
                format!("littéral `{expected}` invalide `{text}`")
            }
            Self::NotCallable { name } => format!("`{name}` n'est pas une fonction"),
            Self::FunctionUsedAsValue { name } => {
                format!("la fonction `{name}` ne peut pas être utilisée comme valeur")
            }
            Self::InvalidAssignmentTarget => "cette expression n'est pas assignable".to_string(),
            Self::InvalidCharacter => "valeur de caractère invalide".to_string(),
            Self::InvalidCondition { found } => format!(
                "une condition doit être de type `booleen`, trouvé `{found}` ; la vérité numérique implicite n'est pas prise en charge"
            ),
            Self::LoopControlOutsideLoop { control } => format!(
                "`{}` n'est autorisé qu'à l'intérieur d'une boucle",
                match control {
                    LoopControl::Break => "arreter/break",
                    LoopControl::Continue => "suivant/continue",
                }
            ),
            Self::InvalidComparisonOperands {
                left,
                right,
                operator,
            } => format!("comparaison impossible entre `{left}` et `{right}` avec `{operator}`"),
            Self::InvalidLogicalOperand { found } => format!(
                "les opérateurs logiques exigent des opérandes `booleen`, trouvé `{found}`"
            ),
            Self::InvalidArrayLength { found } => format!(
                "la longueur d'un tableau doit être une constante entière positive connue à la compilation, trouvé `{found}`"
            ),
            Self::InvalidArrayInitializer { expected, found } => format!(
                "la liste d'initialisation contient {found} élément(s), {expected} attendu(s)"
            ),
            Self::InvalidIndexType { found } => {
                format!("un indice de tableau doit être entier, trouvé `{found}`")
            }
            Self::ConstantIndexOutOfBounds { index, length } => format!(
                "l'indice constant {index} dépasse les bornes du tableau de longueur {length}"
            ),
            Self::UnknownStructure { name, suggestion } => match suggestion {
                Some(suggestion) => format!(
                    "type de structure inconnu `{name}` ; vouliez-vous dire `{suggestion}` ?"
                ),
                None => format!("type de structure inconnu `{name}`"),
            },
            Self::DuplicateStructure { name } => {
                format!("déclaration de structure dupliquée `{name}`")
            }
            Self::DuplicateField { field } => {
                format!("champ `{field}` dupliqué dans la structure")
            }
            Self::UnknownField { field, structure } => {
                format!("la structure `{structure}` n'a pas de champ `{field}`")
            }
            Self::InvalidAggregateLayout { reason } => {
                format!("disposition d'agrégat invalide : {reason}")
            }
            Self::InvalidAggregateUse { found } => format!(
                "une valeur agrégée de type `{found}` n'est pas encore prise en charge à cet endroit"
            ),
            Self::MissingInitializer { name } => format!(
                "`{name}` exige une initialisation car ce n'est pas un type agrégé"
            ),
            Self::InvalidMemberBase { found } => format!(
                "l'accès à un champ exige une valeur de structure, trouvé `{found}`"
            ),
            Self::InvalidIndexBase { found } => format!(
                "l'indexation exige une valeur de tableau, trouvé `{found}`"
            ),
            Self::InitializerNotAllowed { found } => format!(
                "une liste d'initialisation n'est pas autorisée pour une valeur de type `{found}` à cet endroit"
            ),
            Self::InvalidStructInitializer {
                structure,
                expected,
                found,
            } => format!(
                "la liste d'initialisation de la structure `{structure}` contient {found} élément(s), {expected} attendu(s)"
            ),
            Self::InvalidLoopCounterType { found } => format!(
                "le compteur d'une boucle simplifiée doit avoir un type entier, trouvé `{found}`"
            ),
            Self::InvalidLoopStepType { found } => format!(
                "le pas d'une boucle simplifiée doit être une magnitude entière, trouvé `{found}`"
            ),
            Self::InvalidLoopStepValue { found } => format!(
                "le pas d'une boucle simplifiée doit être strictement positif, trouvé `{found}`"
            ),
            Self::LoopCounterReadOnly { name } => format!(
                "le compteur de boucle `{name}` est en lecture seule dans la boucle"
            ),
            Self::LoopCounterAddress { name } => format!(
                "l'adresse du compteur de boucle `{name}` ne peut pas être prise dans la boucle"
            ),
            Self::ExpressionTooComplex => {
                "l'expression est trop imbriquée ou trop complexe pour être analysée sans risque".to_string()
            }
            Self::InitializerTooLarge { found } => format!(
                "la liste d'initialisation contient {found} éléments, au-delà de la limite du compilateur"
            ),
            Self::DuplicateInitializerField { field } => {
                format!("l'initialisation spécifie le champ `{field}` plusieurs fois")
            }
            Self::MissingInitializerField { field, structure } => format!(
                "l'initialisation nommée de `{structure}` omet le champ `{field}`"
            ),
            Self::InvalidAllocationCount { found } => format!(
                "le nombre d'éléments à allouer doit être un entier non négatif, trouvé `{found}`"
            ),
            Self::UnsupportedAllocationType { found } => format!(
                "le type `{found}` ne peut pas être alloué par le module mémoire"
            ),
            Self::InvalidMemoryRelease => {
                "MemoryFree ne peut pas libérer un stockage automatique ou intérieur".to_string()
            }
            Self::InvalidExpressionStatement => {
                "une instruction-expression est limitée aux appels retournant vide".to_string()
            }
            Self::TypedCallArity { function, expected, found } => format!(
                "`{function}` attend {expected} argument(s) de type, {found} trouvé(s)"
            ),
            Self::UnsupportedTypedCall { function } => format!(
                "`{function}` n'accepte pas d'arguments de type pour un appel de bibliothèque typé"
            ),
            Self::ForwardByValueStructure {
                structure,
                dependency,
            } => format!(
                "la structure `{structure}` ne peut pas intégrer la structure `{dependency}` par valeur avant sa déclaration ; utilisez un pointeur"
            ),
            Self::RecursiveValueLayout { structure } => format!(
                "la structure `{structure}` a une disposition récursive par valeur infinie"
            ),
            Self::ImplicitPointerInitialization { type_name } => format!(
                "`{type_name}` contient des champs pointeurs et exige une initialisation explicite"
            ),
            Self::HeapIndexRequiresMemoryModule => {
                "l'indexation vérifiée de pointeurs de tas exige un import explicite du module mémoire"
                    .to_string()
            }
            Self::HeapIndexBaseNotAllocation { found } => format!(
                "`{found}` est un stockage automatique, pas une base de tableau allouée sur le tas"
            ),
            Self::HeapIndexAssignmentMayInvalidate => {
                "l'expression de droite peut libérer ou réallouer le tableau indexé ; utilisez une variable temporaire"
                    .to_string()
            }
            Self::HeapIndexExpressionMayInvalidate => {
                "l'expression d'indice peut libérer ou réallouer le tableau indexé ; évaluez-la avant de capturer la base"
                    .to_string()
            }
            Self::ReallocationCountMayInvalidate => {
                "le nombre de réallocation peut libérer ou réallouer le pointeur ; utilisez une variable temporaire"
                    .to_string()
            }
            Self::EvaluationOrderMayInvalidate => {
                "un argument ultérieur peut libérer ou réallouer un pointeur évalué plus tôt ; utilisez une variable temporaire dans une instruction séparée"
                    .to_string()
            }
            Self::DynamicArrayRequiresModule => {
                "les tableaux dynamiques nécessitent un import explicite de `collection.eh`"
                    .to_string()
            }
            Self::UnsupportedGenericType { name } => format!(
                "le type générique `{name}` n'est pas pris en charge ; seul le type de tableau dynamique approuvé est disponible"
            ),
            Self::DynamicArrayDescriptorCopy => {
                "les descripteurs de tableau dynamique ne peuvent pas être copiés ; utilisez les opérations explicites de collection"
                    .to_string()
            }
            Self::DynamicArrayDescriptorPosition => {
                "les descripteurs de tableau dynamique ne sont pas autorisés à cette position de type"
                    .to_string()
            }
            Self::DynamicArrayNonZeroCapacity => {
                "une capacité initiale non nulle de tableau dynamique n'est pas finalisée ; créez un tableau vide puis ajoutez ou redimensionnez"
                    .to_string()
            }
            Self::UnsupportedDynamicArrayElement { found } => format!(
                "le type d'élément `{found}` n'est pas pris en charge par l'implémentation initiale des tableaux dynamiques"
            ),
            Self::DynamicArrayPointerMisuse => {
                "l'accès pointeur à un descripteur de tableau dynamique est limité aux opérations mutables approuvées de collection"
                    .to_string()
            }
            Self::CollectionRangeMayInvalidate => {
                "le membre droit de l'affectation peut ajouter, redimensionner ou libérer un tableau dynamique, ce qui invalide la cible d'affectation indexée ; utilisez une valeur temporaire dans une instruction séparée"
                    .to_string()
            }
            Self::FileWriteRequiresModule => {
                "l'écriture de fichier exige un import explicite de `fichier.eh`".to_string()
            }
            Self::FileOperationRequiresModule => {
                "les opérations de fichier exigent un import explicite de `fichier.eh`".to_string()
            }
            Self::FileTypeRequiresModule => {
                "les types de fichier exigent un import explicite de `fichier.eh`".to_string()
            }
            Self::FileResourceCopyForbidden => {
                "une ressource fichier ne peut pas être copiée ou affectée ; utilisez un pointeur/référence autorisé"
                    .to_string()
            }
            Self::FileAggregatePosition { type_name } => format!(
                "le type ressource fichier `{type_name}` ne peut pas être stocké dans une structure, un tableau fixe ou un tableau dynamique"
            ),
            Self::FilePointerPosition { type_name } => format!(
                "le pointeur de ressource fichier `{type_name}` ne peut pas être stocké dans un agrégat ou une collection"
            ),
            Self::FileResourceReturnForbidden => {
                "une ressource fichier ou un pointeur de ressource ne peut pas être retourné par valeur depuis une fonction"
                    .to_string()
            }
            Self::FileOutputPointerInvalid { expected } => format!(
                "le pointeur de sortie fichier doit être l'adresse non nulle d'une variable `{expected}` accessible en écriture"
            ),
            Self::FileModeInvalid => {
                "le mode fichier doit être l'une des constantes de mode approuvées".to_string()
            }
            Self::FileConstantReadOnly { name } => {
                format!("la constante de fichier `{name}` est en lecture seule")
            }
            Self::FileOperationInvalid { operation, reason } => {
                format!("opération de fichier `{operation}` invalide : {reason}")
            }
            Self::StringOperationRequiresModule => {
                "les opérations de texte exigent un import explicite de `texte.eh`".to_string()
            }
            Self::InputOperationRequiresModule => {
                "l'entrée console exige un import explicite de `saisie.eh`".to_string()
            }
            Self::InputDestinationInvalid => {
                "la destination de l'entrée console doit être l'adresse non nulle d'un texte dynamique possédé".to_string()
            }
            Self::TextSourceInvalid => {
                "la source de texte doit être un texte immuable `texte`/`string` ou un identifiant `TexteDynamique` possédé existant".to_string()
            }
            Self::WritablePointerProvenanceInvalid => {
                "un pointeur de sortie accessible en écriture doit être l'adresse directe d'une variable locale ou un paramètre de sortie transmis approuvé ; les pointeurs de tas, de membre, d'index, nuls ou de provenance inconnue ne sont pas acceptés".to_string()
            }
            Self::MathHeaderLanguageMismatch { path, expected } => format!(
                "l'en-tête du module mathématique `{path}` ne correspond pas à la langue du programme ; utilisez `{expected}`"
            ),
            Self::MathOperationRequiresModule => {
                "les opérations mathématiques exigent un import explicite de `maths.eh`".to_string()
            }
            Self::MathTypeRequiresModule => {
                "les types de statut mathématique exigent un import explicite de `maths.eh`".to_string()
            }
            Self::MathConstantReadOnly { name } => {
                format!("la constante mathématique `{name}` est en lecture seule")
            }
            Self::MathOutputPointerInvalid { expected } => format!(
                "le pointeur de sortie mathématique doit être l'adresse non nulle d'une variable `{expected}` accessible en écriture ou un paramètre de sortie transmis approuvé"
            ),
            Self::WritableOutputParameterReassigned { name } => format!(
                "le paramètre de sortie accessible en écriture `{name}` ne doit pas être réaffecté ni voir son adresse prise"
            ),
            Self::UnsupportedExternalAbiType { type_name } => format!(
                "le type `{type_name}` n'est pas pris en charge par l'ABI C natif scalaire initial"
            ),
            Self::DuplicateExternalDeclaration { name } => {
                format!("déclaration C native en double `{name}`")
            }
            Self::InvalidNativeSymbol { name } => {
                format!("`{name}` n'est pas un nom de symbole C natif valide")
            }
            Self::ConflictingExternalDeclaration { name } => format!(
                "la déclaration C native `{name}` entre en conflit avec une signature externe existante"
            ),
            Self::EmptyExternalBlock => {
                "un bloc de déclarations C externes doit contenir au moins une fonction".to_string()
            }
            Self::StringTypeRequiresModule => {
                "le type texte dynamique exige un import explicite de `texte.eh`".to_string()
            }
            Self::StringResourceCopyForbidden => {
                "un texte dynamique ne peut pas être copié ou affecté ; utilisez un pointeur/référence autorisé"
                    .to_string()
            }
            Self::StringAggregatePosition { type_name } => format!(
                "le type texte dynamique `{type_name}` ne peut pas être stocké dans une structure, un tableau fixe ou un tableau dynamique"
            ),
            Self::StringPointerPosition { type_name } => format!(
                "le pointeur de texte dynamique `{type_name}` ne peut pas être stocké dans un agrégat ou une collection"
            ),
            Self::StringResourceReturnForbidden => {
                "un texte dynamique ou un pointeur de texte dynamique ne peut pas être retourné par valeur depuis une fonction"
                    .to_string()
            }
            Self::StringQueryExpressionInvalid => {
                "TexteLongueur/TexteCapacite/TexteComparer exigent une variable texte dynamique existante"
                    .to_string()
            }
            Self::InvalidMemoryOperation { problem } => match problem {
                MemoryProblem::SizeRequiresTypedPointer => {
                    "MemoireTaille exige un pointeur typé enregistré".to_string()
                }
                MemoryProblem::PointerRequired => {
                    "les opérations mémoire étendues exigent des arguments pointeurs typés".to_string()
                }
                MemoryProblem::NullQuery => {
                    "MemoireTaille exige une allocation non nulle enregistrée".to_string()
                }
                MemoryProblem::PointerMismatch => {
                    "MemoireCopier et MemoireDeplacer exigent des pointeurs source et destination du même type d'élément"
                        .to_string()
                }
                MemoryProblem::UnsupportedElement => {
                    "ce type d'élément n'est pas pris en charge par les opérations mémoire étendues"
                        .to_string()
                }
                MemoryProblem::NegativeRange => {
                    "les décalages et nombres mémoire doivent être non négatifs".to_string()
                }
            },
            Self::InvalidCollectionOperation { problem } => match problem {
                CollectionProblem::MissingElementType => {
                    "le type tableau dynamique exige exactement un argument de type d'élément".to_string()
                }
                CollectionProblem::CreateSignature => {
                    "TableauCreer exige exactement un argument de type et une capacité nulle"
                        .to_string()
                }
                CollectionProblem::AppendSignature => {
                    "TableauAjouter exige PointeurAdresse(descripteur) et exactement une valeur"
                        .to_string()
                }
                CollectionProblem::QuerySignature => {
                    "TableauTaille et TableauCapacite exigent exactement une variable descripteur"
                        .to_string()
                }
                CollectionProblem::ResizeSignature => {
                    "TableauRedimensionner exige PointeurAdresse(descripteur), une nouvelle longueur et une valeur de remplissage"
                        .to_string()
                }
                CollectionProblem::FreeSignature => {
                    "TableauLiberer exige PointeurAdresse(descripteur)".to_string()
                }
                CollectionProblem::MutableAccess => {
                    "cette opération de collection exige un accès mutable explicite via PointeurAdresse(descripteur)"
                        .to_string()
                }
                CollectionProblem::DescriptorExpression => {
                    "les opérations de collection exigent une variable descripteur".to_string()
                }
                CollectionProblem::IndexBase => {
                    "l'indexation d'un tableau dynamique exige une variable descripteur".to_string()
                }
                CollectionProblem::InvalidLength => {
                    "la longueur demandée pour le tableau dynamique est invalide".to_string()
                }
            },
            Self::DuplicateModule { module } => format!("le module `{module}` est chargé plusieurs fois"),
            Self::MissingModule { module } => format!("le module dépendant `{module}` n'a pas été résolu"),
            Self::ConflictingFunctionDeclaration { name, module } => format!(
                "déclarations contradictoires pour la fonction `{name}` dans le module `{module}`"
            ),
            Self::DuplicateFunctionDefinition { name, module } => format!(
                "définition en double de la fonction `{name}` dans le module `{module}`"
            ),
            Self::MissingFunctionDefinition { name, module } => format!(
                "la fonction `{name}` déclarée dans le module `{module}` n'a pas d'implémentation"
            ),
            Self::AmbiguousImportedName { name } => format!(
                "le nom importé `{name}` est ambigu ; des modules exposent des déclarations contradictoires"
            ),
            Self::MultipleEntryPoints => {
                "un projet complet doit contenir exactement un point d'entrée".to_string()
            }
            Self::HeaderDependencyRequired { module, name } => format!(
                "la déclaration publique `{name}` du module `{module}` utilise un type qui n'est pas visible par les dépendances propres à l'en-tête"
            ),
            Self::HeaderFunctionDefinitionDeferred => {
                "un en-tête peut déclarer des fonctions mais pas définir leur corps".to_string()
            }
            Self::TooManyFunctions { limit } => format!(
                "le projet dépasse la limite sémantique de {limit} déclarations de fonctions"
            ),
            Self::TooManyStructures { limit } => format!(
                "le projet dépasse la limite sémantique de {limit} structures nominales"
            ),
            Self::NullRequiresPointerContext { found } => match found {
                Some(found) => format!(
                    "`nul` nécessite un contexte de type pointeur, mais `{found}` était attendu ici"
                ),
                None => "`nul` nécessite un contexte de type pointeur".to_string(),
            },
            Self::NullComparisonRequiresPointer => {
                "`nul` ne peut être comparé qu'à un pointeur typé avec `==` ou `!=`".to_string()
            }
            Self::NullDereference => {
                "ce pointeur est définitivement nul et ne peut pas être déréférencé".to_string()
            }
        }
    }
}

fn category_english(category: SymbolKind) -> &'static str {
    match category {
        SymbolKind::Variable => "variable",
        SymbolKind::Parameter => "parameter",
        SymbolKind::Function => "function",
        SymbolKind::EntryPoint => "entry point",
        SymbolKind::LoopCounter => "loop counter",
        SymbolKind::MemoryAllocate => "memory allocation function",
        SymbolKind::MemoryFree => "memory release function",
        SymbolKind::MemoryReallocate => "memory reallocation function",
        SymbolKind::MemorySize => "memory size function",
        SymbolKind::MemoryCopy => "memory copy function",
        SymbolKind::MemoryMove => "memory move function",
        SymbolKind::MemoryFill => "memory fill function",
        SymbolKind::FileConstant(_) => "file constant",
        SymbolKind::MathConstant(_) | SymbolKind::MathStatusConstant(_) => "math constant",
        SymbolKind::ExternalFunction => "external function",
    }
}

fn category_french(category: SymbolKind) -> &'static str {
    match category {
        SymbolKind::Variable => "variable",
        SymbolKind::Parameter => "paramètre",
        SymbolKind::Function => "fonction",
        SymbolKind::EntryPoint => "point d'entrée",
        SymbolKind::LoopCounter => "compteur de boucle",
        SymbolKind::MemoryAllocate => "fonction d'allocation mémoire",
        SymbolKind::MemoryFree => "fonction de libération mémoire",
        SymbolKind::MemoryReallocate => "fonction de réallocation mémoire",
        SymbolKind::MemorySize => "fonction de taille mémoire",
        SymbolKind::MemoryCopy => "fonction de copie mémoire",
        SymbolKind::MemoryMove => "fonction de déplacement mémoire",
        SymbolKind::MemoryFill => "fonction de remplissage mémoire",
        SymbolKind::FileConstant(_) => "constante de fichier",
        SymbolKind::MathConstant(_) | SymbolKind::MathStatusConstant(_) => "constante mathématique",
        SymbolKind::ExternalFunction => "fonction externe",
    }
}

fn context_english(context: TypeContext) -> &'static str {
    match context {
        TypeContext::Initializer => "this initializer",
        TypeContext::Assignment => "this assignment",
        TypeContext::Argument => "this argument",
        TypeContext::Return => "this return",
        TypeContext::LoopRange => "this loop range value",
        TypeContext::LoopStep => "this loop step",
    }
}

fn context_french(context: TypeContext) -> &'static str {
    match context {
        TypeContext::Initializer => "cette initialisation",
        TypeContext::Assignment => "cette affectation",
        TypeContext::Argument => "cet argument",
        TypeContext::Return => "ce retour",
        TypeContext::LoopRange => "cette valeur de plage de boucle",
        TypeContext::LoopStep => "ce pas de boucle",
    }
}

fn pointer_english(problem: PointerProblem) -> &'static str {
    match problem {
        PointerProblem::AddressOfTemporary => {
            "cannot take the address of this expression; use a variable or parameter"
        }
        PointerProblem::DereferenceNonPointer => "cannot dereference a non-pointer value",
        PointerProblem::PointerToVoid => "pointers to `void` are not supported yet",
        PointerProblem::PointerConversion => "pointer conversions are not supported yet",
        PointerProblem::AddressOfLocalEscapes => {
            "returning the address of a local variable or parameter would dangle"
        }
        PointerProblem::AddressOutlivesPointer => {
            "storing the address of a shorter-lived local in this pointer would dangle"
        }
    }
}

fn pointer_french(problem: PointerProblem) -> &'static str {
    match problem {
        PointerProblem::AddressOfTemporary => {
            "impossible de prendre l'adresse de cette expression ; utilisez une variable ou un paramètre"
        }
        PointerProblem::DereferenceNonPointer => {
            "impossible de déréférencer une valeur qui n'est pas un pointeur"
        }
        PointerProblem::PointerToVoid => {
            "les pointeurs vers `vide`/`void` ne sont pas encore pris en charge"
        }
        PointerProblem::PointerConversion => {
            "les conversions de pointeurs ne sont pas encore prises en charge"
        }
        PointerProblem::AddressOfLocalEscapes => {
            "retourner l'adresse d'une variable locale ou d'un paramètre produirait un pointeur invalide"
        }
        PointerProblem::AddressOutlivesPointer => {
            "stocker l'adresse d'une variable locale de portée plus courte dans ce pointeur produirait un pointeur invalide"
        }
    }
}

#[cfg(test)]
mod tests {
    use ec_diagnostics::{Locale, Severity};

    use super::{PointerProblem, SemanticMessage, TypeContext};
    use crate::symbols::SymbolKind;

    #[test]
    fn codes_and_severities_are_stable() {
        assert_eq!(
            SemanticMessage::DuplicateDeclaration {
                name: "x".to_string(),
                category: SymbolKind::Variable
            }
            .code(),
            "E-S0001"
        );
        assert_eq!(
            SemanticMessage::UnresolvedInclude {
                path: "math.eh".to_string()
            }
            .code(),
            "E-S0005"
        );
        assert_eq!(
            SemanticMessage::UnresolvedInclude {
                path: "math.eh".to_string()
            }
            .severity(),
            Severity::Warning
        );
        assert_eq!(
            SemanticMessage::IncompatibleTypes {
                found: "long".to_string(),
                expected: "integer".to_string(),
                context: TypeContext::Assignment
            }
            .code(),
            "E-T0002"
        );
        assert_eq!(
            SemanticMessage::InvalidPointerOperation {
                problem: PointerProblem::AddressOfTemporary
            }
            .code(),
            "E-T0010"
        );
        assert_eq!(SemanticMessage::IntegerOverflow.code(), "E-T0007");
    }

    #[test]
    fn messages_are_localized() {
        let incompatible = SemanticMessage::IncompatibleTypes {
            found: "long".to_string(),
            expected: "integer".to_string(),
            context: TypeContext::Initializer,
        };
        assert!(incompatible
            .render(Locale::English)
            .contains("cannot use a value of type `long` as `integer`"));
        assert!(incompatible
            .render(Locale::French)
            .contains("impossible d'utiliser"));

        let include = SemanticMessage::UnresolvedInclude {
            path: "math.eh".to_string(),
        };
        assert!(include.render(Locale::English).contains("not resolved yet"));
        assert!(include
            .render(Locale::French)
            .contains("n'est pas encore résolue"));
    }

    #[test]
    fn entry_point_messages_are_localized() {
        let count = SemanticMessage::EntryPointParameterCount { found: 1 };
        assert!(count
            .render(Locale::English)
            .contains("no parameters or exactly two"));
        assert!(count
            .render(Locale::French)
            .contains("aucun paramètre ou exactement deux"));
    }
}
