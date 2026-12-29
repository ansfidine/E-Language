//! Semantic analysis and type checking (M04.1/M04.2).
//!
//! Supported: primitives, pointers, arrays, structures, typed HIR, symbol
//! resolution, signatures, arithmetic/comparisons/logical expressions,
//! context-sensitive literals and null pointers, checked constant arithmetic,
//! conversions, calls, control flow, aggregate initialization, the integer
//! ELib Prelude, null pointers and the compiler-assisted `elib.memory` module.
//!
//! Deferred: pointer fields, pointer arrays, pointer arithmetic/indexing,
//! general pointer equality, general include/module resolution, dynamic arrays,
//! dynamic strings, general generics, ownership/borrowing types and file I/O.

use std::collections::{HashMap, HashSet};

use ec_ast as ast;
use ec_diagnostics::{Diagnostics, Locale, Span};
use ec_lexer::{keywords, ContextualIdentity, LanguageMode};
use ec_types::{
    FunctionSignature, Primitive, StructField, TypeId, TypeKind, TypeTable, MAX_AGGREGATE_BYTES,
};

use crate::collection;
use crate::file;
use crate::flow::{block_can_complete, block_guarantees_return, statement_can_complete};
use crate::hir::{
    HirAssign, HirAssignTarget, HirBlock, HirBreak, HirContinue, HirDefine, HirDoWhile,
    HirElseBranch, HirExpr, HirExprKind, HirFor, HirForInitializer, HirFunction, HirIf, HirInclude,
    HirInitializer, HirParam, HirProgram, HirReturn, HirSimplifiedLoop, HirStmt, HirWhile,
};
use crate::input;
use crate::math;
use crate::memory;
use crate::messages::{
    CollectionProblem, LoopControl, MemoryProblem, PointerProblem, SemanticMessage, TypeContext,
};
use crate::prelude::PRELUDE_EXPORTS;
use crate::string;
use crate::symbols::{ScopeId, ScopeKind, SymbolId, SymbolKind, SymbolTable};

/// Conservative semantic expression-recursion limit. The CLI also uses a
/// larger worker stack; this keeps pathological inputs deterministic.
const MAX_EXPRESSION_DEPTH: usize = 192;

/// Maximum initializer elements accepted for one aggregate declaration.
const MAX_INITIALIZER_ELEMENTS: usize = 4096;

/// Project-wide semantic work bounds. These complement the loader's token,
/// declaration, source-byte and module-edge limits.
const MAX_PROJECT_FUNCTIONS: usize = 10_000;
const MAX_PROJECT_STRUCTURES: usize = 10_000;

/// Semantic-analysis options.
#[derive(Debug, Clone, Copy, Default)]
pub struct SemanticOptions {
    /// Emit an optional warning when a declaration shadows an outer one (ADR-020).
    pub shadowing_warning: bool,
}

/// One module in a multi-file semantic project.
#[derive(Debug, Clone)]
pub struct ModuleInput<'a> {
    /// Canonical project-local module identity.
    pub id: String,
    /// Header source index in the project source map.
    pub header_source_index: Option<usize>,
    /// Implementation source index in the project source map.
    pub implementation_source_index: Option<usize>,
    /// Header program (prototypes/imports), if any.
    pub header: Option<&'a ast::Program>,
    /// Implementation program, if any.
    pub implementation: Option<&'a ast::Program>,
    /// Public header dependencies resolved by the driver.
    pub header_dependencies: Vec<String>,
    /// Implementation-only dependencies resolved by the driver.
    pub implementation_dependencies: Vec<String>,
    /// Source paths belonging to this module (for HIR metadata).
    pub source_paths: Vec<String>,
    /// Whether this is the root application module.
    pub is_root: bool,
}

/// Outcome of semantic analysis.
#[derive(Debug)]
pub struct SemanticOutput {
    /// Fully typed HIR for the supported subset.
    pub program: HirProgram,
    /// Symbol table (including the Prelude scope).
    pub symbols: SymbolTable,
    /// Semantic type table.
    pub types: TypeTable,
    /// Function signatures by canonical symbol.
    pub signatures: HashMap<SymbolId, FunctionSignature>,
    /// Localized semantic/type diagnostics.
    pub diagnostics: Diagnostics,
}

/// Analyze a multi-file project with the Prelude implementation injected.
pub fn analyze_project(
    modules: &[ModuleInput<'_>],
    diagnostic_locale: Locale,
    options: SemanticOptions,
) -> SemanticOutput {
    let mut analyzer = Analyzer::new_without_prelude(diagnostic_locale, options);
    analyzer.inject_prelude_implementation();
    analyzer.run_project(modules)
}

/// Analyze a parsed program with default options.
pub fn analyze(program: &ast::Program, diagnostic_locale: Locale) -> SemanticOutput {
    analyze_with_options(program, diagnostic_locale, SemanticOptions::default())
}

/// Analyze a parsed program with explicit options.
pub fn analyze_with_options(
    program: &ast::Program,
    diagnostic_locale: Locale,
    options: SemanticOptions,
) -> SemanticOutput {
    Analyzer::new(diagnostic_locale, options, program.language).run(program)
}

/// Analyze the Prelude source without injecting the Prelude into itself.
///
/// This is the bootstrap mode used to validate/compile `elib/prelude/arithmetic.e`.
pub fn analyze_without_prelude(
    program: &ast::Program,
    diagnostic_locale: Locale,
) -> SemanticOutput {
    Analyzer::new_without_prelude(diagnostic_locale, SemanticOptions::default()).run(program)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum ConstValue {
    Int(i128),
    Float(f64),
    Char(char),
}

/// Conservative function effects used for memory-invalidation checks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct FunctionEffects {
    /// The function may release or reallocate a live heap allocation.
    releases_heap: bool,
    /// The function may write through pointer parameters or pointer fields.
    mutates_pointer_targets: bool,
    /// The function may change a dynamic-array descriptor or logical range.
    mutates_collections: bool,
}

/// Recorded call site used to validate writable-output parameter forwarding.
#[derive(Debug, Clone)]
struct OutputCallRecord {
    caller: Option<SymbolId>,
    callee: SymbolId,
    args: Vec<HirExpr>,
    arg_spans: Vec<Span>,
    source: usize,
}

/// Statically tracked pointer provenance for local-address escape checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointerOrigin {
    /// The pointer value currently points at this local variable/parameter.
    Local(SymbolId),
    /// The pointer came from a caller or was initialized from an external value.
    Caller,
    /// Provenance is unknown (for example a pointer-returning call).
    Unknown,
    /// At least one control-flow path may contain a local address.
    MayLocal,
    /// A call may have replaced the pointer through a pointer-to-pointer
    /// argument. The new value may be a local address (unsafe to return) or a
    /// valid caller/heap pointer (safe to release).
    CallMayLocal,
    /// Pointer returned by the ELib memory module.
    Heap,
}

/// Conservative summary of pointers embedded in one aggregate value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AggregateOrigin {
    /// No pointer to automatic storage is known to be embedded.
    Clean,
    /// Pointer content is caller-provided or otherwise non-local.
    Caller,
    /// A pointer to automatic storage may be embedded.
    MayLocal,
}

/// Conservative abstract nullness state. Only `Null` enables a
/// compile-time rejection; every other state still receives a runtime check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Nullness {
    Null,
    NonNull,
    Uncertain,
}

#[derive(Debug, Clone)]
struct FunctionDeclInfo {
    symbol: SymbolId,
    signature: FunctionSignature,
    public: bool,
    requires_definition: bool,
    defined: bool,
    name_span: Span,
    source_index: usize,
    external: bool,
    native_symbol: Option<String>,
}

#[derive(Debug, Clone)]
struct PublicFunction {
    name: String,
    symbol: SymbolId,
    signature: FunctionSignature,
}

#[derive(Debug, Clone)]
struct PublicStructure {
    name: String,
    ty: TypeId,
}

struct FunctionHeader<'a> {
    function: &'a ast::FunctionDecl,
    symbol: SymbolId,
    param_types: Vec<TypeId>,
    return_type: TypeId,
    is_public: bool,
}

struct Analyzer {
    locale: Locale,
    options: SemanticOptions,
    symbols: SymbolTable,
    types: TypeTable,
    signatures: HashMap<SymbolId, FunctionSignature>,
    diagnostics: Diagnostics,
    includes: Vec<HirInclude>,
    functions: Vec<HirFunction>,
    prelude_scope: ScopeId,
    program_scope: ScopeId,
    pointer_origins: HashMap<SymbolId, PointerOrigin>,
    pointer_nullness: HashMap<SymbolId, Nullness>,
    aggregate_origins: HashMap<SymbolId, AggregateOrigin>,
    loop_depth: usize,
    current_module: String,
    current_source: usize,
    current_language: LanguageMode,
    module_scope: ScopeId,
    module_scopes: HashMap<String, ScopeId>,
    function_declarations: HashMap<(String, String), FunctionDeclInfo>,
    public_functions: HashMap<String, Vec<PublicFunction>>,
    public_structures: HashMap<String, Vec<PublicStructure>>,
    structure_modules: HashMap<ec_types::StructId, String>,
    public_structure_ids: HashSet<ec_types::StructId>,
    header_structure_imports: HashMap<String, HashMap<String, TypeId>>,
    implementation_structure_imports: HashMap<String, HashMap<String, TypeId>>,
    header_declaration_context: bool,
    entry_declarations: Vec<(String, Span, usize)>,
    prelude_aliases_global: bool,
    structures: HashMap<(String, String), TypeId>,
    structure_spans: HashMap<ec_types::StructId, Span>,
    structure_field_spans: HashMap<ec_types::StructId, Vec<Span>>,
    expr_depth: usize,
    suppress_nullness: usize,
    modules: Vec<crate::hir::HirModule>,
    memory_module: bool,
    collection_module: bool,
    file_module: bool,
    string_module: bool,
    input_module: bool,
    math_module: bool,
    current_function: Option<SymbolId>,
    parameter_indices: HashMap<SymbolId, usize>,
    function_output_params: HashMap<SymbolId, HashSet<usize>>,
    output_calls: Vec<OutputCallRecord>,
    current_parameter_writes: HashSet<SymbolId>,
    current_parameter_addresses: HashSet<SymbolId>,
    uses_math_core: bool,
    uses_math_decimal: bool,
    external_native_symbols: HashMap<String, (FunctionSignature, SymbolId)>,
    external_functions: Vec<crate::hir::HirExternalFunction>,
}

impl Analyzer {
    fn new(locale: Locale, options: SemanticOptions, language: LanguageMode) -> Self {
        let mut analyzer = Self::new_without_prelude(locale, options);
        analyzer.current_language = language;
        analyzer.inject_prelude(language);
        analyzer
    }

    fn new_without_prelude(locale: Locale, options: SemanticOptions) -> Self {
        let (symbols, prelude_scope, program_scope) = SymbolTable::new_with_prelude();
        Self {
            locale,
            options,
            symbols,
            types: TypeTable::new(),
            signatures: HashMap::new(),
            diagnostics: Diagnostics::new(),
            includes: Vec::new(),
            functions: Vec::new(),
            prelude_scope,
            program_scope,
            pointer_origins: HashMap::new(),
            pointer_nullness: HashMap::new(),
            aggregate_origins: HashMap::new(),
            loop_depth: 0,
            current_module: "local:main".to_string(),
            current_source: 0,
            current_language: LanguageMode::English,
            module_scope: program_scope,
            module_scopes: HashMap::new(),
            function_declarations: HashMap::new(),
            public_functions: HashMap::new(),
            public_structures: HashMap::new(),
            structure_modules: HashMap::new(),
            public_structure_ids: HashSet::new(),
            header_structure_imports: HashMap::new(),
            implementation_structure_imports: HashMap::new(),
            header_declaration_context: false,
            entry_declarations: Vec::new(),
            prelude_aliases_global: false,
            structures: HashMap::new(),
            structure_spans: HashMap::new(),
            structure_field_spans: HashMap::new(),
            expr_depth: 0,
            suppress_nullness: 0,
            modules: Vec::new(),
            memory_module: false,
            collection_module: false,
            file_module: false,
            string_module: false,
            input_module: false,
            math_module: false,
            current_function: None,
            parameter_indices: HashMap::new(),
            function_output_params: HashMap::new(),
            output_calls: Vec::new(),
            current_parameter_writes: HashSet::new(),
            current_parameter_addresses: HashSet::new(),
            uses_math_core: false,
            uses_math_decimal: false,
            external_native_symbols: HashMap::new(),
            external_functions: Vec::new(),
        }
    }

    fn inject_prelude(&mut self, language: LanguageMode) {
        self.inject_prelude_implementation();
        self.inject_prelude_aliases(language, self.prelude_scope);
    }

    fn inject_prelude_implementation(&mut self) {
        for export in PRELUDE_EXPORTS {
            debug_assert!(export.canonical.starts_with("elib.prelude."));
            let params: Vec<TypeId> = export
                .params
                .iter()
                .map(|primitive| self.types.primitive(*primitive))
                .collect();
            let return_type = self.types.primitive(export.return_type);
            let signature = FunctionSignature {
                params,
                return_type,
            };
            let implementation = match self.symbols.declare(
                self.prelude_scope,
                export.canonical,
                SymbolKind::Function,
                Span::empty(0),
                None,
            ) {
                Ok(symbol) => symbol,
                Err(existing) => existing,
            };
            self.signatures.insert(implementation, signature);
        }
    }

    fn inject_prelude_aliases(&mut self, language: LanguageMode, scope: ScopeId) {
        for export in PRELUDE_EXPORTS {
            let Some(implementation) = self
                .symbols
                .find_in_scope(self.prelude_scope, export.canonical)
            else {
                continue;
            };
            let Some(signature) = self.signatures.get(&implementation).cloned() else {
                continue;
            };
            let public_name = match language {
                LanguageMode::French => export.french,
                LanguageMode::English => export.english,
            };
            if let Ok(alias) = self.symbols.declare(
                scope,
                public_name,
                SymbolKind::Function,
                Span::empty(0),
                None,
            ) {
                self.symbols.set_canonical(alias, implementation);
                self.signatures.insert(alias, signature);
                if scope == self.prelude_scope {
                    self.prelude_aliases_global = true;
                }
            }
        }
    }

    fn run(self, program: &ast::Program) -> SemanticOutput {
        let module = ModuleInput {
            id: "local:main".to_string(),
            header_source_index: None,
            implementation_source_index: Some(0),
            header: None,
            implementation: Some(program),
            header_dependencies: Vec::new(),
            implementation_dependencies: Vec::new(),
            source_paths: vec!["main.e".to_string()],
            is_root: true,
        };
        self.run_project(&[module])
    }

    fn run_project(mut self, modules: &[ModuleInput<'_>]) -> SemanticOutput {
        let root_language = modules
            .iter()
            .find(|module| module.is_root)
            .and_then(|module| module.implementation.or(module.header))
            .map(|program| program.language)
            .unwrap_or(LanguageMode::English);

        for module in modules {
            self.process_module(module);
            if !self
                .modules
                .iter()
                .any(|existing| existing.canonical == module.id)
            {
                self.modules.push(crate::hir::HirModule {
                    canonical: module.id.clone(),
                    source_paths: module.source_paths.clone(),
                });
            }
        }

        self.validate_output_parameter_forwarding();
        self.compute_and_validate_effects();

        if self.entry_declarations.len() > 1 {
            self.current_source = self.entry_declarations[0].2;
            self.report(
                SemanticMessage::MultipleEntryPoints,
                self.entry_declarations[0].1,
            );
        }

        SemanticOutput {
            program: HirProgram {
                language: root_language,
                includes: self.includes,
                modules: self.modules,
                functions: self.functions,
                external_functions: self.external_functions,
                math_core: self.uses_math_core,
                math_decimal: self.uses_math_decimal,
            },
            symbols: self.symbols,
            types: self.types,
            signatures: self.signatures,
            diagnostics: self.diagnostics,
        }
    }

    fn process_module(&mut self, module: &ModuleInput<'_>) {
        self.current_module = module.id.clone();
        self.current_source = module
            .header_source_index
            .or(module.implementation_source_index)
            .unwrap_or(0);
        self.current_language = module
            .implementation
            .or(module.header)
            .map(|program| program.language)
            .unwrap_or(LanguageMode::English);
        if self.module_scopes.contains_key(&module.id) {
            self.report(
                SemanticMessage::DuplicateModule {
                    module: module.id.clone(),
                },
                None::<Span>,
            );
            return;
        }
        let module_scope = self
            .symbols
            .new_scope(self.program_scope, ScopeKind::Module);
        self.module_scope = module_scope;
        self.module_scopes.insert(module.id.clone(), module_scope);
        self.memory_module = false;
        self.collection_module = false;
        self.file_module = false;
        self.string_module = false;
        self.input_module = false;
        self.math_module = false;
        self.header_declaration_context = false;
        self.prepare_structure_imports(module);

        let mut valid_structures = HashSet::new();
        if let (Some(header), Some(source_index)) = (module.header, module.header_source_index) {
            self.current_source = source_index;
            self.current_language = header.language;
            self.process_includes(header);
            self.header_declaration_context = true;
            valid_structures.extend(self.declare_structures(header, true));
            self.declare_header_items(header);
            self.header_declaration_context = false;
        }
        self.report_implementation_type_conflicts(module);

        if let (Some(implementation), Some(source_index)) =
            (module.implementation, module.implementation_source_index)
        {
            self.current_source = source_index;
            self.current_language = implementation.language;
            self.process_includes(implementation);
            valid_structures.extend(self.declare_structures(implementation, false));
            self.declare_implementation_signatures(implementation);
        }
        self.validate_structure_layouts(&valid_structures, &module.id);

        self.link_module_dependencies(module, &module.header_dependencies, true);
        self.link_module_dependencies(module, &module.implementation_dependencies, false);

        // Prelude aliases are injected after local/imported names so a user
        // function can shadow a Prelude name without becoming ambiguous.
        // Single-file analysis already exposes the active aliases globally.
        if !self.prelude_aliases_global {
            self.inject_prelude_aliases(self.current_language, module_scope);
        }

        if let (Some(implementation), Some(source_index)) =
            (module.implementation, module.implementation_source_index)
        {
            self.current_source = source_index;
            self.current_language = implementation.language;
            for item in &implementation.items {
                if let ast::Item::Function(function) = item {
                    self.analyze_function_definition(function);
                }
            }
        }

        self.finish_module(module);
    }

    fn process_includes(&mut self, program: &ast::Program) {
        for item in &program.items {
            let ast::Item::Include(include) = item else {
                continue;
            };
            if include.quoted {
                // Quoted modules were resolved by the driver and linked through
                // ModuleInput::dependencies. They are not textual includes.
                continue;
            }
            if let Some(standard) = crate::standard_modules::resolve(&include.path) {
                match standard {
                    crate::standard_modules::StandardModule::Memory => {
                        self.process_memory_include(include, standard);
                    }
                    crate::standard_modules::StandardModule::Collection => {
                        self.process_collection_include(include, standard);
                    }
                    crate::standard_modules::StandardModule::File => {
                        self.process_file_include(include, standard);
                    }
                    crate::standard_modules::StandardModule::String => {
                        self.process_string_include(include, standard);
                    }
                    crate::standard_modules::StandardModule::Input => {
                        self.process_input_include(include, standard);
                    }
                    crate::standard_modules::StandardModule::Math => {
                        self.process_math_include(include, standard);
                    }
                }
            } else {
                self.includes.push(HirInclude {
                    path: include.path.clone(),
                    span: include.span,
                });
                self.report(
                    SemanticMessage::UnresolvedInclude {
                        path: include.path.clone(),
                    },
                    include.span,
                );
            }
        }
    }

    fn process_file_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        let expected_header = match self.language() {
            LanguageMode::French => standard.french_header(),
            LanguageMode::English => standard.english_header(),
        };
        if include.path != expected_header {
            self.report(
                SemanticMessage::FileHeaderLanguageMismatch {
                    path: include.path.clone(),
                    expected: expected_header.to_string(),
                },
                include.span,
            );
        }
        if self.file_module {
            return;
        }
        self.file_module = true;
        for (name, constant) in file::constants(self.language()) {
            let ty = match constant {
                file::FileConstant::Mode(_) => self.types.file_mode(),
                file::FileConstant::Status(_) => self.types.file_status(),
            };
            let _ = self.symbols.declare(
                self.module_scope,
                name,
                SymbolKind::FileConstant(constant),
                include.span,
                Some(ty),
            );
        }
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn process_string_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        let expected_header = match self.language() {
            LanguageMode::French => standard.french_header(),
            LanguageMode::English => standard.english_header(),
        };
        if include.path != expected_header {
            self.report(
                SemanticMessage::StringHeaderLanguageMismatch {
                    path: include.path.clone(),
                    expected: expected_header.to_string(),
                },
                include.span,
            );
        }
        if self.string_module {
            return;
        }
        self.string_module = true;
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn process_input_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        let expected_header = match self.language() {
            LanguageMode::French => standard.french_header(),
            LanguageMode::English => standard.english_header(),
        };
        if include.path != expected_header {
            self.report(
                SemanticMessage::InputHeaderLanguageMismatch {
                    path: include.path.clone(),
                    expected: expected_header.to_string(),
                },
                include.span,
            );
        }
        if self.input_module {
            return;
        }
        self.input_module = true;
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn process_math_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        let expected_header = match self.language() {
            LanguageMode::French => standard.french_header(),
            LanguageMode::English => standard.english_header(),
        };
        if include.path != expected_header {
            self.report(
                SemanticMessage::MathHeaderLanguageMismatch {
                    path: include.path.clone(),
                    expected: expected_header.to_string(),
                },
                include.span,
            );
        }
        if self.math_module {
            return;
        }
        self.math_module = true;
        let decimal = self.types.primitive(Primitive::Decimal);
        for constant in math::MathConstant::ALL {
            let _ = self.symbols.declare(
                self.module_scope,
                constant.name(),
                SymbolKind::MathConstant(constant),
                include.span,
                Some(decimal),
            );
        }
        let status = self.types.math_status();
        for constant in math::MathStatus::ALL {
            let _ = self.symbols.declare(
                self.module_scope,
                constant.name(self.language()),
                SymbolKind::MathStatusConstant(constant),
                include.span,
                Some(status),
            );
        }
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn process_collection_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        if self.collection_module {
            return;
        }
        self.collection_module = true;
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn process_memory_include(
        &mut self,
        include: &ast::IncludeDecl,
        standard: crate::standard_modules::StandardModule,
    ) {
        let expected_header = match self.language() {
            LanguageMode::French => standard.french_header(),
            LanguageMode::English => standard.english_header(),
        };
        if memory::header_name(&include.path) != Some(expected_header) {
            self.report(
                SemanticMessage::MemoryHeaderLanguageMismatch {
                    path: include.path.clone(),
                    expected: expected_header.to_string(),
                },
                include.span,
            );
        }
        if self.memory_module {
            self.report(
                SemanticMessage::DuplicateMemoryImport {
                    path: include.path.clone(),
                },
                include.span,
            );
            return;
        }
        self.memory_module = true;
        let exports = memory::exports(self.language());
        for (name, export) in exports {
            let kind = match export {
                memory::MemoryExport::Allocate => SymbolKind::MemoryAllocate,
                memory::MemoryExport::Free => SymbolKind::MemoryFree,
                memory::MemoryExport::Reallocate => SymbolKind::MemoryReallocate,
                memory::MemoryExport::Size => SymbolKind::MemorySize,
                memory::MemoryExport::Copy => SymbolKind::MemoryCopy,
                memory::MemoryExport::Move => SymbolKind::MemoryMove,
                memory::MemoryExport::Fill => SymbolKind::MemoryFill,
            };
            let _ = self
                .symbols
                .declare(self.module_scope, name, kind, include.span, None);
        }
        if !self
            .modules
            .iter()
            .any(|module| module.canonical == standard.canonical())
        {
            self.modules.push(crate::hir::HirModule {
                canonical: standard.canonical().to_string(),
                source_paths: vec![include.path.clone()],
            });
        }
    }

    fn declare_header_items(&mut self, header: &ast::Program) {
        for item in &header.items {
            match item {
                ast::Item::Struct(_) => {}
                ast::Item::Function(_) => {
                    self.report(
                        SemanticMessage::HeaderFunctionDefinitionDeferred,
                        entity_span(item),
                    );
                }
                ast::Item::Prototype(prototype) => {
                    self.declare_signature(
                        &prototype.name,
                        prototype.name_span,
                        false,
                        &prototype.params,
                        Some(&prototype.return_type),
                        &prototype.return_array_dimensions,
                        true,
                        true,
                    );
                }
                ast::Item::Include(_) => {}
                ast::Item::ExternalBlock(block) => self.declare_external_block(block),
            }
        }
    }

    fn declare_implementation_signatures(&mut self, implementation: &ast::Program) {
        for item in &implementation.items {
            match item {
                ast::Item::Prototype(prototype) => {
                    self.declare_signature(
                        &prototype.name,
                        prototype.name_span,
                        false,
                        &prototype.params,
                        Some(&prototype.return_type),
                        &prototype.return_array_dimensions,
                        false,
                        true,
                    );
                }
                ast::Item::Function(function) => {
                    let definition = self.declare_signature(
                        &function.name,
                        function.name_span,
                        function.is_entry_point,
                        &function.params,
                        function.return_type.as_ref(),
                        &function.return_array_dimensions,
                        false,
                        true,
                    );
                    if let Some((symbol, _)) = definition {
                        if let Some(info) = self
                            .function_declarations
                            .get_mut(&(self.current_module.clone(), function.name.clone()))
                        {
                            if info.symbol == symbol {
                                if info.defined {
                                    self.report(
                                        SemanticMessage::DuplicateDeclaration {
                                            name: function.name.clone(),
                                            category: if function.is_entry_point {
                                                SymbolKind::EntryPoint
                                            } else {
                                                SymbolKind::Function
                                            },
                                        },
                                        function.name_span,
                                    );
                                    self.report(
                                        SemanticMessage::DuplicateFunctionDefinition {
                                            name: function.name.clone(),
                                            module: self.current_module.clone(),
                                        },
                                        function.name_span,
                                    );
                                } else {
                                    info.defined = true;
                                }
                            }
                        }
                    }
                }
                ast::Item::Struct(_) | ast::Item::Include(_) => {}
                ast::Item::ExternalBlock(block) => self.declare_external_block(block),
            }
        }
    }

    fn declare_external_block(&mut self, block: &ast::ExternalBlock) {
        if block.abi != "C" {
            return;
        }
        if block.functions.is_empty() {
            self.report(SemanticMessage::EmptyExternalBlock, block.span);
            return;
        }
        for function in &block.functions {
            self.declare_external_function(function);
        }
    }

    fn declare_external_function(&mut self, function: &ast::ExternalFunctionDecl) {
        if !function
            .params
            .iter()
            .all(|param| !param.is_array && param.array_dimensions.is_empty())
        {
            self.report(
                SemanticMessage::UnsupportedExternalAbiType {
                    type_name: "array parameter".to_string(),
                },
                function.name_span,
            );
            return;
        }
        let return_type = match self.lower_external_type(&function.return_type) {
            Some(ty) => ty,
            None => return,
        };
        let mut param_types = Vec::with_capacity(function.params.len());
        for param in &function.params {
            let Some(ty) = self.lower_external_type(&param.ty) else {
                return;
            };
            param_types.push(ty);
        }
        let signature = FunctionSignature {
            params: param_types,
            return_type,
        };
        let native_symbol = function
            .native_symbol
            .clone()
            .unwrap_or_else(|| function.name.clone());
        if !valid_native_symbol(&native_symbol) {
            self.report(
                SemanticMessage::InvalidNativeSymbol {
                    name: native_symbol,
                },
                function.native_symbol_span.unwrap_or(function.name_span),
            );
            return;
        }
        let key = (self.current_module.clone(), function.name.clone());
        if let Some(info) = self.function_declarations.get(&key).cloned() {
            if info.external
                && info.signature == signature
                && info.native_symbol.as_deref() == Some(native_symbol.as_str())
            {
                return;
            }
            self.report(
                SemanticMessage::DuplicateExternalDeclaration {
                    name: function.name.clone(),
                },
                function.name_span,
            );
            return;
        }
        if let Some((existing, _)) = self.external_native_symbols.get(&native_symbol).cloned() {
            if existing != signature {
                self.report(
                    SemanticMessage::ConflictingExternalDeclaration {
                        name: native_symbol,
                    },
                    function.name_span,
                );
                return;
            }
        }
        let symbol = match self.symbols.declare(
            self.module_scope,
            &function.name,
            SymbolKind::ExternalFunction,
            function.name_span,
            None,
        ) {
            Ok(symbol) => symbol,
            Err(existing) => {
                if self
                    .symbols
                    .symbol(existing)
                    .map(|symbol| symbol.kind == SymbolKind::ExternalFunction)
                    .unwrap_or(false)
                {
                    existing
                } else {
                    self.report(
                        SemanticMessage::DuplicateExternalDeclaration {
                            name: function.name.clone(),
                        },
                        function.name_span,
                    );
                    return;
                }
            }
        };
        self.signatures.insert(symbol, signature.clone());
        self.function_declarations.insert(
            key,
            FunctionDeclInfo {
                symbol,
                signature: signature.clone(),
                public: true,
                requires_definition: false,
                defined: true,
                name_span: function.name_span,
                source_index: self.current_source,
                external: true,
                native_symbol: Some(native_symbol.clone()),
            },
        );
        self.external_native_symbols
            .insert(native_symbol.clone(), (signature.clone(), symbol));
        let param_scope = self
            .symbols
            .new_scope(self.module_scope, ScopeKind::Function);
        let mut params = Vec::with_capacity(function.params.len());
        for (param, ty) in function.params.iter().zip(signature.params.iter().copied()) {
            let param_symbol = self.declare_symbol(
                param_scope,
                &param.name,
                SymbolKind::Parameter,
                param.name_span,
                Some(ty),
            );
            params.push(crate::hir::HirParam {
                symbol: param_symbol,
                name: param.name.clone(),
                ty,
                ty_span: param.ty.span,
                is_array: false,
                span: param.span,
            });
        }
        if !self
            .external_functions
            .iter()
            .any(|existing| existing.native_symbol == native_symbol)
        {
            self.external_functions
                .push(crate::hir::HirExternalFunction {
                    symbol,
                    name: function.name.clone(),
                    native_symbol,
                    params,
                    return_type,
                    span: function.span,
                    source_index: self.current_source,
                });
        }
    }

    fn lower_external_type(&mut self, syntax: &ast::TypeRef) -> Option<TypeId> {
        let primitive = match syntax.kind {
            ast::TypeKind::Integer => Primitive::Integer,
            ast::TypeKind::Long => Primitive::Long,
            ast::TypeKind::Decimal => Primitive::Decimal,
            ast::TypeKind::Boolean => Primitive::Boolean,
            ast::TypeKind::Void => Primitive::Void,
            _ => {
                self.report(
                    SemanticMessage::UnsupportedExternalAbiType {
                        type_name: external_type_label(&syntax.kind),
                    },
                    syntax.span,
                );
                return None;
            }
        };
        Some(self.types.primitive(primitive))
    }

    #[allow(clippy::too_many_arguments)]
    fn declare_signature(
        &mut self,
        name: &str,
        name_span: Span,
        is_entry_point: bool,
        params: &[ast::Param],
        return_type: Option<&ast::TypeRef>,
        return_array_dimensions: &[ast::ArrayDimension],
        public: bool,
        requires_definition: bool,
    ) -> Option<(SymbolId, FunctionSignature)> {
        let mut param_types = Vec::with_capacity(params.len());
        for param in params {
            let base = self.lower_type(&param.ty);
            let ty = self.apply_array_dimensions(base, &param.array_dimensions);
            if param.is_array && param.array_dimensions.is_empty() && !is_entry_point {
                self.report(
                    SemanticMessage::InvalidAggregateUse {
                        found: "unbounded array parameter".to_string(),
                    },
                    param.ty.span,
                );
                param_types.push(self.types.error());
                continue;
            }
            if self.types.contains_dynamic_array(ty) {
                let pointer_to_descriptor = self
                    .types
                    .pointer_target(ty)
                    .map(|target| self.types.is_dynamic_array(target))
                    .unwrap_or(false);
                if !pointer_to_descriptor {
                    self.report(
                        SemanticMessage::DynamicArrayDescriptorPosition,
                        param.ty.span,
                    );
                    param_types.push(self.types.error());
                    continue;
                }
            }
            if self.types.is_file(ty) {
                self.report(SemanticMessage::FileResourceCopyForbidden, param.ty.span);
                param_types.push(self.types.error());
                continue;
            }
            if self.types.is_dynamic_string(ty) {
                self.report(SemanticMessage::StringResourceCopyForbidden, param.ty.span);
                param_types.push(self.types.error());
                continue;
            }
            if self.types.contains_dynamic_string_reference(ty)
                && self.types.pointer_target(ty) != Some(self.types.dynamic_string())
            {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::StringPointerPosition { type_name },
                    param.ty.span,
                );
                param_types.push(self.types.error());
                continue;
            }
            if self.types.contains_file_reference(ty)
                && self.types.pointer_target(ty) != Some(self.types.file())
            {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::FilePointerPosition { type_name },
                    param.ty.span,
                );
                param_types.push(self.types.error());
                continue;
            }
            param_types.push(ty);
        }
        let return_type_span = return_type.map(|syntax| syntax.span);
        let mut return_type = if is_entry_point {
            self.types.primitive(Primitive::Integer)
        } else {
            let base = return_type
                .map(|syntax| self.lower_type(syntax))
                .unwrap_or_else(|| self.types.error());
            self.apply_array_dimensions(base, return_array_dimensions)
        };
        if self.types.is_file(return_type) || self.types.contains_file_reference(return_type) {
            self.report(
                SemanticMessage::FileResourceReturnForbidden,
                return_type_span,
            );
            return_type = self.types.error();
        }
        if self.types.is_dynamic_string(return_type)
            || self.types.contains_dynamic_string_reference(return_type)
        {
            self.report(
                SemanticMessage::StringResourceReturnForbidden,
                return_type_span,
            );
            return_type = self.types.error();
        }
        if self.types.contains_dynamic_array(return_type) {
            self.report(
                SemanticMessage::DynamicArrayDescriptorPosition,
                return_type_span,
            );
        }
        if is_entry_point {
            self.validate_entry_point_parts(name_span, params, &param_types);
        }
        let signature = FunctionSignature {
            params: param_types,
            return_type,
        };
        let key = (self.current_module.clone(), name.to_string());

        if let Some(info) = self.function_declarations.get(&key).cloned() {
            if info.signature != signature {
                self.report(
                    SemanticMessage::ConflictingFunctionDeclaration {
                        name: name.to_string(),
                        module: self.current_module.clone(),
                    },
                    name_span,
                );
                return Some((info.symbol, info.signature));
            }
            let info = self
                .function_declarations
                .get_mut(&key)
                .expect("function declaration");
            info.public |= public;
            info.requires_definition |= requires_definition;
            return Some((info.symbol, info.signature.clone()));
        }

        if self.function_declarations.len() >= MAX_PROJECT_FUNCTIONS {
            self.report(
                SemanticMessage::TooManyFunctions {
                    limit: MAX_PROJECT_FUNCTIONS,
                },
                name_span,
            );
            return None;
        }
        let kind = if is_entry_point {
            SymbolKind::EntryPoint
        } else {
            SymbolKind::Function
        };
        let symbol = self.declare_symbol(self.module_scope, name, kind, name_span, None);
        if let Some(existing) = self.symbols.symbol(symbol) {
            if !matches!(existing.kind, SymbolKind::Function | SymbolKind::EntryPoint) {
                self.report(
                    SemanticMessage::ConflictingFunctionDeclaration {
                        name: name.to_string(),
                        module: self.current_module.clone(),
                    },
                    name_span,
                );
                return None;
            }
        }
        self.signatures.insert(symbol, signature.clone());
        self.function_declarations.insert(
            key,
            FunctionDeclInfo {
                symbol,
                signature: signature.clone(),
                public,
                requires_definition,
                defined: false,
                name_span,
                source_index: self.current_source,
                external: false,
                native_symbol: None,
            },
        );
        if is_entry_point {
            self.entry_declarations
                .push((name.to_string(), name_span, self.current_source));
        }
        Some((symbol, signature))
    }

    fn report_implementation_type_conflicts(&mut self, module: &ModuleInput<'_>) {
        let Some(imports) = self
            .implementation_structure_imports
            .get(&module.id)
            .cloned()
        else {
            return;
        };
        for name in imports.keys() {
            if self
                .structures
                .contains_key(&(module.id.clone(), name.clone()))
            {
                self.current_source = module
                    .implementation_source_index
                    .or(module.header_source_index)
                    .unwrap_or(0);
                self.report(
                    SemanticMessage::AmbiguousImportedName { name: name.clone() },
                    None::<Span>,
                );
            }
        }
    }

    fn prepare_structure_imports(&mut self, module: &ModuleInput<'_>) {
        let header_source = module.header_source_index.unwrap_or(0);
        let implementation_source = module.implementation_source_index.unwrap_or(header_source);
        let mut header_map: HashMap<String, TypeId> = HashMap::new();
        for dependency in &module.header_dependencies {
            let Some(public) = self.public_structures.get(dependency).cloned() else {
                continue;
            };
            for structure in public {
                if let Some(existing) = header_map.get(&structure.name) {
                    if *existing != structure.ty {
                        self.current_source = header_source;
                        self.report(
                            SemanticMessage::AmbiguousImportedName {
                                name: structure.name,
                            },
                            None::<Span>,
                        );
                    }
                } else {
                    header_map.insert(structure.name, structure.ty);
                }
            }
        }
        let mut implementation_map: HashMap<String, TypeId> = HashMap::new();
        for dependency in &module.implementation_dependencies {
            let Some(public) = self.public_structures.get(dependency).cloned() else {
                continue;
            };
            for structure in public {
                if let Some(existing) = header_map.get(&structure.name) {
                    if *existing != structure.ty {
                        self.current_source = implementation_source;
                        self.report(
                            SemanticMessage::AmbiguousImportedName {
                                name: structure.name,
                            },
                            None::<Span>,
                        );
                    }
                    continue;
                }
                if let Some(existing) = implementation_map.get(&structure.name) {
                    if *existing != structure.ty {
                        self.current_source = implementation_source;
                        self.report(
                            SemanticMessage::AmbiguousImportedName {
                                name: structure.name,
                            },
                            None::<Span>,
                        );
                    }
                } else {
                    implementation_map.insert(structure.name, structure.ty);
                }
            }
        }
        self.header_structure_imports
            .insert(module.id.clone(), header_map);
        self.implementation_structure_imports
            .insert(module.id.clone(), implementation_map);
    }

    fn link_module_dependencies(
        &mut self,
        module: &ModuleInput<'_>,
        dependencies: &[String],
        header_context: bool,
    ) {
        if header_context {
            if let Some(source_index) = module.header_source_index {
                self.current_source = source_index;
            }
        } else if let Some(source_index) = module.implementation_source_index {
            self.current_source = source_index;
        }
        for dependency in dependencies {
            if dependency == &module.id {
                continue;
            }
            let Some(public_functions) = self.public_functions.get(dependency).cloned() else {
                self.report(
                    SemanticMessage::MissingModule {
                        module: dependency.clone(),
                    },
                    None::<Span>,
                );
                continue;
            };
            for function in public_functions {
                if self
                    .function_declarations
                    .contains_key(&(module.id.clone(), function.name.clone()))
                {
                    self.report(
                        SemanticMessage::AmbiguousImportedName {
                            name: function.name.clone(),
                        },
                        None::<Span>,
                    );
                    continue;
                }
                if let Some(existing) = self
                    .symbols
                    .find_in_scope(self.module_scope, &function.name)
                {
                    if self.symbols.canonical_symbol(existing) == function.symbol {
                        continue;
                    }
                    self.report(
                        SemanticMessage::AmbiguousImportedName {
                            name: function.name.clone(),
                        },
                        None::<Span>,
                    );
                    continue;
                }
                match self.symbols.declare(
                    self.module_scope,
                    function.name.clone(),
                    SymbolKind::Function,
                    Span::empty(0),
                    None,
                ) {
                    Ok(alias) => {
                        self.symbols.set_canonical(alias, function.symbol);
                        self.signatures.insert(alias, function.signature);
                    }
                    Err(existing) => {
                        if self.symbols.canonical_symbol(existing) != function.symbol {
                            self.report(
                                SemanticMessage::AmbiguousImportedName {
                                    name: function.name,
                                },
                                None::<Span>,
                            );
                        }
                    }
                }
            }
        }
    }

    fn analyze_function_definition(&mut self, function: &ast::FunctionDecl) {
        let key = (self.current_module.clone(), function.name.clone());
        let Some(info) = self.function_declarations.get(&key).cloned() else {
            return;
        };
        let header = FunctionHeader {
            function,
            symbol: info.symbol,
            param_types: info.signature.params.clone(),
            return_type: info.signature.return_type,
            is_public: info.public,
        };
        let hir = self.analyze_function_body(header);
        self.functions.push(hir);
    }

    fn finish_module(&mut self, module: &ModuleInput<'_>) {
        let declarations: Vec<FunctionDeclInfo> = self
            .function_declarations
            .iter()
            .filter(|((module_id, _), _)| module_id == &module.id)
            .map(|(_, info)| info.clone())
            .collect();
        let mut public = Vec::new();
        for info in declarations {
            if info.requires_definition && !info.defined {
                let name = self
                    .function_declarations
                    .iter()
                    .find(|(_, candidate)| candidate.symbol == info.symbol)
                    .map(|((_, name), _)| name.clone())
                    .unwrap_or_else(|| "?".to_string());
                self.current_source = info.source_index;
                self.report(
                    SemanticMessage::MissingFunctionDefinition {
                        name,
                        module: module.id.clone(),
                    },
                    info.name_span,
                );
            }
            if info.public {
                if let Some(((_, name), _)) = self
                    .function_declarations
                    .iter()
                    .find(|(_, candidate)| candidate.symbol == info.symbol)
                {
                    public.push(PublicFunction {
                        name: name.clone(),
                        symbol: info.symbol,
                        signature: info.signature.clone(),
                    });
                }
            }
        }
        public.sort_by(|left, right| left.name.cmp(&right.name));
        self.public_functions.insert(module.id.clone(), public);

        let structure_ids: Vec<ec_types::StructId> = self
            .structure_modules
            .iter()
            .filter(|(id, module_id)| {
                module_id.as_str() == module.id && self.public_structure_ids.contains(id)
            })
            .map(|(id, _)| *id)
            .collect();
        let mut public_structures = Vec::with_capacity(structure_ids.len());
        for id in structure_ids {
            let Some(name) = self
                .types
                .structure_info(id)
                .map(|structure| structure.name.clone())
            else {
                continue;
            };
            public_structures.push(PublicStructure {
                name,
                ty: self.types.structure(id),
            });
        }
        public_structures.sort_by(|left, right| left.name.cmp(&right.name));
        self.public_structures
            .insert(module.id.clone(), public_structures);
    }

    // --- Structures --------------------------------------------------------

    /// Multi-stage structure resolution:
    /// 1. discover every nominal name and predeclare its type identity;
    /// 2. resolve all fields with all pointer targets visible;
    /// 3. reject forward by-value dependencies and recursive value layouts;
    /// 4. compute native layouts for the acyclic by-value graph.
    fn declare_structures(
        &mut self,
        program: &ast::Program,
        public: bool,
    ) -> HashSet<ec_types::StructId> {
        let mut valid = HashSet::new();
        if self.types.structures().len() >= MAX_PROJECT_STRUCTURES {
            self.report(
                SemanticMessage::TooManyStructures {
                    limit: MAX_PROJECT_STRUCTURES,
                },
                None::<Span>,
            );
            return valid;
        }
        let mut seen = HashSet::new();
        let mut declarations = Vec::new();
        for item in &program.items {
            let ast::Item::Struct(declaration) = item else {
                continue;
            };
            if !seen.insert(declaration.name.clone()) {
                self.report(
                    SemanticMessage::DuplicateStructure {
                        name: declaration.name.clone(),
                    },
                    declaration.name_span,
                );
                continue;
            }
            if self
                .structures
                .contains_key(&(self.current_module.clone(), declaration.name.clone()))
            {
                self.report(
                    SemanticMessage::DuplicateStructure {
                        name: declaration.name.clone(),
                    },
                    declaration.name_span,
                );
                continue;
            }
            let imported = self
                .header_structure_imports
                .get(&self.current_module)
                .map(|structures| structures.contains_key(&declaration.name))
                .unwrap_or(false)
                || (!self.header_declaration_context
                    && self
                        .implementation_structure_imports
                        .get(&self.current_module)
                        .map(|structures| structures.contains_key(&declaration.name))
                        .unwrap_or(false));
            if imported {
                self.report(
                    SemanticMessage::AmbiguousImportedName {
                        name: declaration.name.clone(),
                    },
                    declaration.name_span,
                );
                continue;
            }
            let id = self.types.add_structure_shell(declaration.name.clone());
            let ty = self.types.structure(id);
            self.structures
                .insert((self.current_module.clone(), declaration.name.clone()), ty);
            self.structure_modules
                .insert(id, self.current_module.clone());
            if public {
                self.public_structure_ids.insert(id);
            }
            self.structure_spans.insert(id, declaration.name_span);
            declarations.push((declaration, id));
        }

        for (declaration, id) in &declarations {
            if let Some((fields, spans)) = self.resolve_structure_fields(declaration) {
                if self.types.set_structure_fields(*id, fields) {
                    self.structure_field_spans.insert(*id, spans);
                    valid.insert(*id);
                }
            }
        }
        valid
    }

    fn resolve_structure_fields(
        &mut self,
        declaration: &ast::StructDecl,
    ) -> Option<(Vec<StructField>, Vec<Span>)> {
        let mut fields = Vec::with_capacity(declaration.fields.len());
        let mut spans = Vec::with_capacity(declaration.fields.len());
        let mut names = HashSet::new();
        let mut invalid = false;
        for field in &declaration.fields {
            if !names.insert(field.name.clone()) {
                self.report(
                    SemanticMessage::DuplicateField {
                        field: field.name.clone(),
                    },
                    field.name_span,
                );
                invalid = true;
                continue;
            }
            let base = self.lower_type(&field.ty);
            let ty = self.apply_array_dimensions(base, &field.array_dimensions);
            if self.types.is_error(ty) {
                invalid = true;
                continue;
            }
            if self.types.is_void(ty) {
                self.report(
                    SemanticMessage::InvalidVariableType {
                        type_name: self.type_name(ty),
                    },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self.types.contains_dynamic_array(ty) {
                self.report(
                    SemanticMessage::DynamicArrayDescriptorPosition,
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self.types.contains_file(ty) {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::FileAggregatePosition { type_name },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self.types.contains_file_reference(ty) {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::FilePointerPosition { type_name },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self.types.contains_dynamic_string(ty) {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::StringAggregatePosition { type_name },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self.types.contains_dynamic_string_reference(ty) {
                let type_name = self.type_name(ty);
                self.report(
                    SemanticMessage::StringPointerPosition { type_name },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            if self
                .types
                .pointer_target(ty)
                .map(|target| self.types.is_void(target))
                .unwrap_or(false)
            {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerToVoid,
                    },
                    field.ty.span,
                );
                invalid = true;
                continue;
            }
            fields.push(StructField {
                name: field.name.clone(),
                ty,
            });
            spans.push(field.span);
        }
        if invalid || fields.is_empty() {
            if fields.is_empty() && !invalid {
                self.report(
                    SemanticMessage::InvalidAggregateLayout {
                        reason: "a structure must contain at least one field".to_string(),
                    },
                    declaration.name_span,
                );
            }
            return None;
        }
        Some((fields, spans))
    }

    fn by_value_dependencies(&self, ty: TypeId, out: &mut Vec<ec_types::StructId>) {
        match self.types.kind(ty) {
            Some(TypeKind::Struct(id)) => out.push(id),
            Some(TypeKind::Array(element, _)) => {
                self.by_value_dependencies(element, out);
            }
            _ => {}
        }
    }

    fn validate_structure_layouts(&mut self, valid: &HashSet<ec_types::StructId>, module_id: &str) {
        let infos: Vec<(ec_types::StructId, String, Vec<StructField>)> = self
            .types
            .structures()
            .iter()
            .map(|structure| {
                (
                    structure.id,
                    structure.name.clone(),
                    structure.fields.clone(),
                )
            })
            .collect();
        let mut dependencies: Vec<Vec<ec_types::StructId>> = vec![Vec::new(); infos.len()];
        for (id, _, fields) in &infos {
            let mut deps = Vec::new();
            for field in fields {
                self.by_value_dependencies(field.ty, &mut deps);
            }
            deps.sort_unstable();
            deps.dedup();
            dependencies[id.index()] = deps;
        }

        let mut color = vec![0u8; infos.len()];
        let mut recursive = HashSet::new();
        for start in 0..infos.len() {
            if color[start] != 0 {
                continue;
            }
            let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
            color[start] = 1;
            while let Some((node, next)) = stack.last_mut() {
                if *next < dependencies[*node].len() {
                    let dependency = dependencies[*node][*next].index();
                    *next += 1;
                    if dependency >= infos.len() {
                        continue;
                    }
                    match color[dependency] {
                        0 => {
                            color[dependency] = 1;
                            stack.push((dependency, 0));
                        }
                        1 => {
                            if let Some(position) =
                                stack.iter().position(|(value, _)| *value == dependency)
                            {
                                for (value, _) in &stack[position..] {
                                    recursive.insert(infos[*value].0);
                                }
                            }
                        }
                        _ => {}
                    }
                } else {
                    color[*node] = 2;
                    stack.pop();
                }
            }
        }

        for (id, name, fields) in &infos {
            if self.structure_modules.get(id).map(String::as_str) != Some(module_id) {
                continue;
            }
            if recursive.contains(id) {
                self.report(
                    SemanticMessage::RecursiveValueLayout {
                        structure: name.clone(),
                    },
                    self.structure_spans.get(id).copied(),
                );
                continue;
            }
            if !valid.contains(id) {
                continue;
            }
            for (field_index, field) in fields.iter().enumerate() {
                let mut deps = Vec::new();
                self.by_value_dependencies(field.ty, &mut deps);
                for dependency in deps {
                    if dependency.index() > id.index() {
                        let dependency_name = self
                            .types
                            .structure_info(dependency)
                            .map(|structure| structure.name.clone())
                            .unwrap_or_else(|| "unknown".to_string());
                        let span = self
                            .structure_field_spans
                            .get(id)
                            .and_then(|spans| spans.get(field_index))
                            .copied();
                        self.report(
                            SemanticMessage::ForwardByValueStructure {
                                structure: name.clone(),
                                dependency: dependency_name,
                            },
                            span,
                        );
                    }
                }
            }
            let ty = self.types.structure(*id);
            match self.types.aggregate_size(ty) {
                Some(size) if size <= MAX_AGGREGATE_BYTES => {}
                _ => {
                    self.report(
                        SemanticMessage::InvalidAggregateLayout {
                            reason: format!(
                                "structure `{name}` exceeds the {MAX_AGGREGATE_BYTES} byte aggregate limit or has no valid layout"
                            ),
                        },
                        self.structure_spans.get(id).copied(),
                    );
                }
            }
        }
    }

    fn apply_array_dimensions(
        &mut self,
        mut base: TypeId,
        dimensions: &[ast::ArrayDimension],
    ) -> TypeId {
        if dimensions.is_empty() {
            return base;
        }
        if self.types.is_error(base) {
            return base;
        }
        for dimension in dimensions.iter().rev() {
            let Some(length) = evaluate_dimension(&dimension.value) else {
                self.report(
                    SemanticMessage::InvalidArrayLength {
                        found: "non-constant or invalid expression".to_string(),
                    },
                    dimension.span,
                );
                return self.types.error();
            };
            if length <= 0 || length > usize::MAX as i128 {
                self.report(
                    SemanticMessage::InvalidArrayLength {
                        found: length.to_string(),
                    },
                    dimension.span,
                );
                return self.types.error();
            }
            let length = length as usize;
            if self.types.contains_dynamic_array(base) {
                self.report(
                    SemanticMessage::DynamicArrayDescriptorPosition,
                    dimension.span,
                );
                return self.types.error();
            }
            base = self.types.array(base, length);
            if self
                .types
                .aggregate_size(base)
                .map(|size| size > MAX_AGGREGATE_BYTES)
                .unwrap_or(true)
            {
                self.report(
                    SemanticMessage::InvalidAggregateLayout {
                        reason: format!(
                            "array type exceeds the {} byte aggregate limit",
                            MAX_AGGREGATE_BYTES
                        ),
                    },
                    dimension.span,
                );
                return self.types.error();
            }
        }
        base
    }

    // --- Functions and signatures -----------------------------------------

    fn validate_entry_point_parts(
        &mut self,
        name_span: Span,
        params: &[ast::Param],
        param_types: &[TypeId],
    ) {
        if param_types.is_empty() {
            return;
        }
        if param_types.len() != 2 {
            self.report(
                SemanticMessage::EntryPointParameterCount {
                    found: param_types.len(),
                },
                name_span,
            );
            return;
        }
        if self.types.kind(param_types[0]) != Some(TypeKind::Integer) {
            self.report(
                SemanticMessage::EntryPointFirstParameterType,
                params[0].ty.span,
            );
        }
        let second = &params[1];
        if self.types.kind(param_types[1]) != Some(TypeKind::String) || !second.is_array {
            self.report(
                SemanticMessage::EntryPointSecondParameterType,
                second.ty.span,
            );
        }
    }

    fn analyze_function_body(&mut self, header: FunctionHeader<'_>) -> HirFunction {
        self.loop_depth = 0;
        // Nullness is a per-function flow state. Provenance uses stable symbol
        // IDs and is intentionally retained across function analyses.
        self.pointer_nullness.clear();
        let previous_function = self.current_function;
        self.current_function = Some(self.symbols.canonical_symbol(header.symbol));
        self.current_parameter_writes.clear();
        self.current_parameter_addresses.clear();
        let function_scope = self
            .symbols
            .new_scope(self.module_scope, ScopeKind::Function);
        let mut params = Vec::with_capacity(header.function.params.len());
        for (index, (param, ty)) in header
            .function
            .params
            .iter()
            .zip(header.param_types.iter().copied())
            .enumerate()
        {
            let symbol = self.declare_symbol(
                function_scope,
                &param.name,
                SymbolKind::Parameter,
                param.name_span,
                Some(ty),
            );
            self.parameter_indices.insert(symbol, index);
            if self.types.is_pointer(ty) {
                self.pointer_origins.insert(symbol, PointerOrigin::Caller);
                self.pointer_nullness.insert(symbol, Nullness::Uncertain);
            }
            if self.type_may_contain_pointer_aggregate(ty, 0) {
                self.aggregate_origins
                    .insert(symbol, AggregateOrigin::Caller);
            }
            params.push(HirParam {
                symbol,
                name: param.name.clone(),
                ty,
                ty_span: param.ty.span,
                is_array: param.is_array,
                span: param.span,
            });
        }

        let body =
            self.analyze_block_in_scope(&header.function.body, function_scope, header.return_type);
        if !self.types.is_void(header.return_type) && !block_guarantees_return(&body) {
            self.report(
                SemanticMessage::MissingReturnStatement,
                header.function.name_span,
            );
        }

        if let Some(function) = self.current_function {
            let outputs = self
                .function_output_params
                .get(&function)
                .cloned()
                .unwrap_or_default();
            for index in outputs {
                let Some(parameter) = params.get(index) else {
                    continue;
                };
                if self.current_parameter_writes.contains(&parameter.symbol)
                    || self.current_parameter_addresses.contains(&parameter.symbol)
                {
                    self.report(
                        SemanticMessage::WritableOutputParameterReassigned {
                            name: parameter.name.clone(),
                        },
                        parameter.span,
                    );
                }
            }
        }
        self.current_function = previous_function;
        HirFunction {
            symbol: header.symbol,
            name: header.function.name.clone(),
            module: self.current_module.clone(),
            source_index: self.current_source,
            is_entry_point: header.function.is_entry_point,
            is_public: header.is_public,
            name_span: header.function.name_span,
            params,
            return_type: header.return_type,
            return_type_span: header.function.return_type.as_ref().map(|ty| ty.span),
            body,
            span: header.function.span,
        }
    }

    fn collection_element_supported(&self, ty: TypeId) -> bool {
        match self.types.kind(ty) {
            Some(TypeKind::Byte)
            | Some(TypeKind::Short)
            | Some(TypeKind::Integer)
            | Some(TypeKind::Long)
            | Some(TypeKind::Decimal)
            | Some(TypeKind::Double)
            | Some(TypeKind::Boolean)
            | Some(TypeKind::Character)
            | Some(TypeKind::String) => true,
            Some(TypeKind::Struct(_)) => {
                !self.types.contains_pointer(ty)
                    && !self.types.contains_dynamic_array(ty)
                    && !self.types.contains_file_reference(ty)
                    && !self.types.contains_dynamic_string_reference(ty)
            }
            _ => false,
        }
    }

    fn resolve_structure_name(&mut self, name: &str, span: Span) -> Option<TypeId> {
        if let Some(ty) = self
            .structures
            .get(&(self.current_module.clone(), name.to_string()))
            .copied()
        {
            return Some(ty);
        }
        let header_import = self
            .header_structure_imports
            .get(&self.current_module)
            .and_then(|structures| structures.get(name))
            .copied();
        if self.header_declaration_context {
            if let Some(ty) = header_import {
                return Some(ty);
            }
            let implementation_import = self
                .implementation_structure_imports
                .get(&self.current_module)
                .and_then(|structures| structures.get(name))
                .copied();
            if let Some(ty) = implementation_import {
                self.report(
                    SemanticMessage::HeaderDependencyRequired {
                        module: self.current_module.clone(),
                        name: name.to_string(),
                    },
                    span,
                );
                return Some(ty);
            }
        } else {
            let implementation_import = self
                .implementation_structure_imports
                .get(&self.current_module)
                .and_then(|structures| structures.get(name))
                .copied();
            if let Some(ty) = header_import.or(implementation_import) {
                return Some(ty);
            }
        }
        let suggestion = keywords::type_case_variant(self.language(), name).map(str::to_string);
        self.report(
            SemanticMessage::UnknownStructure {
                name: name.to_string(),
                suggestion,
            },
            span,
        );
        None
    }

    fn lower_type(&mut self, syntax: &ast::TypeRef) -> TypeId {
        match &syntax.kind {
            ast::TypeKind::Byte => self.types.primitive(Primitive::Byte),
            ast::TypeKind::Short => self.types.primitive(Primitive::Short),
            ast::TypeKind::Integer => self.types.primitive(Primitive::Integer),
            ast::TypeKind::Long => self.types.primitive(Primitive::Long),
            ast::TypeKind::Decimal => self.types.primitive(Primitive::Decimal),
            ast::TypeKind::Double => self.types.primitive(Primitive::Double),
            ast::TypeKind::Boolean => self.types.primitive(Primitive::Boolean),
            ast::TypeKind::Character => self.types.primitive(Primitive::Character),
            ast::TypeKind::String => self.types.primitive(Primitive::String),
            ast::TypeKind::Void => self.types.primitive(Primitive::Void),
            ast::TypeKind::Pointer(inner) => {
                let target = self.lower_type(inner);
                self.types.pointer(target)
            }
            ast::TypeKind::Generic { name, arguments } => {
                if name != collection::type_name(self.language()) {
                    self.report(
                        SemanticMessage::UnsupportedGenericType { name: name.clone() },
                        syntax.span,
                    );
                    return self.types.error();
                }
                if !self.collection_module {
                    self.report(SemanticMessage::DynamicArrayRequiresModule, syntax.span);
                    return self.types.error();
                }
                if arguments.len() != 1 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::MissingElementType,
                        },
                        syntax.span,
                    );
                    return self.types.error();
                }
                let element = self.lower_type(&arguments[0]);
                if self.types.is_error(element) {
                    return self.types.error();
                }
                if !self.collection_element_supported(element) {
                    self.report(
                        SemanticMessage::UnsupportedDynamicArrayElement {
                            found: self.type_name(element),
                        },
                        arguments[0].span,
                    );
                    return self.types.error();
                }
                self.types.dynamic_array(element)
            }
            ast::TypeKind::Named(name) => {
                if name == string::type_name(self.language()) {
                    if !self.string_module {
                        self.report(SemanticMessage::StringTypeRequiresModule, syntax.span);
                        return self.types.error();
                    }
                    return self.types.dynamic_string();
                }
                if name == file::type_name(self.language())
                    || name == file::mode_type_name(self.language())
                    || name == file::status_type_name(self.language())
                {
                    if !self.file_module {
                        self.report(SemanticMessage::FileTypeRequiresModule, syntax.span);
                        return self.types.error();
                    }
                    if name == file::type_name(self.language()) {
                        return self.types.file();
                    }
                    if name == file::mode_type_name(self.language()) {
                        return self.types.file_mode();
                    }
                    return self.types.file_status();
                }
                if name == math::status_type_name(self.language()) {
                    if !self.math_module {
                        self.report(SemanticMessage::MathTypeRequiresModule, syntax.span);
                        return self.types.error();
                    }
                    return self.types.math_status();
                }
                if name == collection::type_name(self.language()) {
                    if !self.collection_module {
                        self.report(SemanticMessage::DynamicArrayRequiresModule, syntax.span);
                    } else {
                        self.report(
                            SemanticMessage::InvalidCollectionOperation {
                                problem: CollectionProblem::MissingElementType,
                            },
                            syntax.span,
                        );
                    }
                    return self.types.error();
                }
                match self.resolve_structure_name(name, syntax.span) {
                    Some(ty) => ty,
                    None => self.types.error(),
                }
            }
        }
    }

    // --- Statements --------------------------------------------------------

    fn analyze_block_in_scope(
        &mut self,
        block: &ast::Block,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirBlock {
        let mut statements = Vec::with_capacity(block.statements.len());
        let mut reachable = true;
        for statement in &block.statements {
            if !reachable {
                self.report(
                    SemanticMessage::UnreachableCode,
                    ast_statement_span(statement),
                );
                let origins = self.pointer_origins.clone();
                let nullness = self.pointer_nullness.clone();
                let aggregates = self.aggregate_origins.clone();
                self.suppress_nullness += 1;
                let hir = self.analyze_statement(statement, scope, return_type);
                self.suppress_nullness -= 1;
                self.pointer_origins = origins;
                self.pointer_nullness = nullness;
                self.aggregate_origins = aggregates;
                statements.push(hir);
                continue;
            }
            let hir = self.analyze_statement(statement, scope, return_type);
            if !statement_can_complete(&hir) {
                reachable = false;
            }
            statements.push(hir);
        }
        HirBlock {
            scope,
            statements,
            span: block.span,
        }
    }

    fn analyze_statement(
        &mut self,
        statement: &ast::Stmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirStmt {
        match statement {
            ast::Stmt::Block(block) => {
                let child = self.symbols.new_scope(scope, ScopeKind::Block);
                HirStmt::Block(self.analyze_block_in_scope(block, child, return_type))
            }
            ast::Stmt::Define(define) => HirStmt::Define(self.analyze_define(define, scope)),
            ast::Stmt::Assign(assign) => HirStmt::Assign(self.analyze_assign(assign, scope)),
            ast::Stmt::If(statement) => HirStmt::If(self.analyze_if(statement, scope, return_type)),
            ast::Stmt::While(statement) => {
                HirStmt::While(self.analyze_while(statement, scope, return_type))
            }
            ast::Stmt::For(statement) => {
                HirStmt::For(Box::new(self.analyze_for(statement, scope, return_type)))
            }
            ast::Stmt::DoWhile(statement) => {
                HirStmt::DoWhile(self.analyze_do_while(statement, scope, return_type))
            }
            ast::Stmt::SimplifiedLoop(statement) => {
                HirStmt::SimplifiedLoop(self.analyze_simplified_loop(statement, scope, return_type))
            }
            ast::Stmt::Break(statement) => {
                if self.loop_depth == 0 {
                    self.report(
                        SemanticMessage::LoopControlOutsideLoop {
                            control: LoopControl::Break,
                        },
                        statement.span,
                    );
                }
                HirStmt::Break(HirBreak {
                    span: statement.span,
                })
            }
            ast::Stmt::Continue(statement) => {
                if self.loop_depth == 0 {
                    self.report(
                        SemanticMessage::LoopControlOutsideLoop {
                            control: LoopControl::Continue,
                        },
                        statement.span,
                    );
                }
                HirStmt::Continue(HirContinue {
                    span: statement.span,
                })
            }
            ast::Stmt::Expression(expression) => {
                let expression = self.check_expr(expression, scope, None);
                if !self.types.is_error(expression.ty) && !self.types.is_void(expression.ty) {
                    self.report(SemanticMessage::InvalidExpressionStatement, expression.span);
                }
                HirStmt::Expression(expression)
            }
            ast::Stmt::Display(display) => {
                let value = self.check_expr(&display.value, scope, None);
                if !self.types.is_error(value.ty) && !self.displayable(value.ty) {
                    let found = self.type_name(value.ty);
                    self.report(SemanticMessage::InvalidDisplayType { found }, value.span);
                }
                if self.types.is_dynamic_string(value.ty) && hir_identifier(&value).is_none() {
                    self.report(SemanticMessage::StringQueryExpressionInvalid, value.span);
                }
                HirStmt::Display(value)
            }
            ast::Stmt::Return(ret) => {
                let value = match &ret.value {
                    Some(expression) => {
                        if self.types.is_void(return_type) {
                            self.report(SemanticMessage::ReturnValueInVoid, expression.span());
                            Some(self.check_expr(expression, scope, None))
                        } else {
                            let value = self.check_expr(expression, scope, Some(return_type));
                            Some(self.coerce(
                                value,
                                return_type,
                                TypeContext::Return,
                                expression.span(),
                            ))
                        }
                    }
                    None => {
                        if !self.types.is_void(return_type) {
                            self.report(SemanticMessage::MissingReturnValue, ret.span);
                        }
                        None
                    }
                };
                if let Some(expression) = &value {
                    let pointer_escape = self.types.is_pointer(return_type)
                        && (matches!(
                            self.pointer_origin_of(expression),
                            PointerOrigin::Local(_)
                                | PointerOrigin::MayLocal
                                | PointerOrigin::CallMayLocal
                        ) || self.escapes_local_address(expression));
                    let aggregate_escape = self.type_may_contain_pointer_aggregate(return_type, 0)
                        && self.aggregate_origin_of(expression) == AggregateOrigin::MayLocal;
                    if pointer_escape || aggregate_escape {
                        self.report(
                            SemanticMessage::InvalidPointerOperation {
                                problem: PointerProblem::AddressOfLocalEscapes,
                            },
                            expression.span,
                        );
                    }
                }
                HirStmt::Return(HirReturn {
                    value,
                    span: ret.span,
                })
            }
        }
    }

    fn analyze_define(&mut self, define: &ast::DefineStmt, scope: ScopeId) -> HirDefine {
        let declared = self.lower_type(&define.ty);
        let declared = self.apply_array_dimensions(declared, &define.array_dimensions);
        let ty = self.validate_variable_type(declared, define.ty.span, define.name_span);
        if self.types.is_file(ty)
            && !define
                .value
                .as_ref()
                .map(|value| is_file_init_expr(value, self.language()))
                .unwrap_or(false)
        {
            self.report(SemanticMessage::FileResourceCopyForbidden, define.name_span);
        }
        if self.types.is_dynamic_string(ty)
            && !define
                .value
                .as_ref()
                .map(|value| is_string_create_expr(value, self.language()))
                .unwrap_or(false)
        {
            self.report(
                SemanticMessage::StringResourceCopyForbidden,
                define.name_span,
            );
        }
        if self.types.is_dynamic_array(ty) {
            let creation = match define.value.as_ref() {
                Some(ast::Expr::Call { callee, .. }) => {
                    collection::operation(callee, self.language())
                        == Some(collection::CollectionOperation::Create)
                }
                _ => false,
            };
            if !creation {
                self.report(
                    SemanticMessage::DynamicArrayDescriptorCopy,
                    define.name_span,
                );
            }
        }
        if define.value.is_none() && self.types.is_aggregate(ty) && self.types.contains_pointer(ty)
        {
            self.report(
                SemanticMessage::ImplicitPointerInitialization {
                    type_name: self.type_name(ty),
                },
                define.name_span,
            );
        }
        // The initializer is checked before the new name is declared, so
        // `define integer x = x + 1;` cannot read the variable being defined.
        // If an outer declaration exists, it is resolved instead (ADR-020).
        let initializer =
            self.check_declaration_initializer(ty, define.value.as_ref(), define.name_span, scope);
        let symbol = self.declare_symbol(
            scope,
            &define.name,
            SymbolKind::Variable,
            define.name_span,
            Some(ty),
        );
        self.maybe_warn_shadow(scope, &define.name, define.name_span);
        if self.types.is_pointer(ty) {
            let nullness = match &initializer {
                HirInitializer::Expr(value) => {
                    let origin = self.pointer_origin_of(value);
                    self.check_pointer_target_lifetime(symbol, origin, value.span);
                    self.pointer_origins.insert(symbol, origin);
                    self.nullness_of_hir(value)
                }
                _ => Nullness::Uncertain,
            };
            self.pointer_nullness.insert(symbol, nullness);
        }
        if self.type_may_contain_pointer_aggregate(ty, 0) {
            let origin = self.aggregate_origin_of_initializer(&initializer);
            self.aggregate_origins.insert(symbol, origin);
        }
        HirDefine {
            symbol,
            name: define.name.clone(),
            ty,
            ty_span: define.ty.span,
            initializer,
            span: define.span,
        }
    }

    fn check_declaration_initializer(
        &mut self,
        ty: TypeId,
        value: Option<&ast::Expr>,
        name_span: Span,
        scope: ScopeId,
    ) -> HirInitializer {
        let Some(value) = value else {
            if !self.types.is_aggregate(ty) && !self.types.is_error(ty) {
                self.report(
                    SemanticMessage::MissingInitializer {
                        name: self.type_name(ty),
                    },
                    name_span,
                );
            }
            return HirInitializer::None;
        };

        if self.types.is_error(ty) {
            return HirInitializer::None;
        }

        if let ast::Expr::InitializerList { elements, span } = value {
            return self.check_initializer_list(ty, elements, *span, scope);
        }

        let checked = self.check_expr(value, scope, Some(ty));
        let checked = self.coerce(checked, ty, TypeContext::Initializer, value.span());
        HirInitializer::Expr(checked)
    }

    fn check_initializer_list(
        &mut self,
        ty: TypeId,
        elements: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirInitializer {
        if elements.len() > MAX_INITIALIZER_ELEMENTS {
            self.report(
                SemanticMessage::InitializerTooLarge {
                    found: elements.len(),
                },
                span,
            );
            return HirInitializer::None;
        }
        let Some(kind) = self.types.kind(ty) else {
            return HirInitializer::None;
        };
        match kind {
            TypeKind::Array(element_ty, length) => {
                if elements.len() != length {
                    self.report(
                        SemanticMessage::InvalidArrayInitializer {
                            expected: length,
                            found: elements.len(),
                        },
                        span,
                    );
                }
                let mut checked = Vec::with_capacity(elements.len());
                for element in elements {
                    checked.push(self.check_initializer_value(element_ty, element, scope));
                }
                HirInitializer::List(checked)
            }
            TypeKind::Struct(struct_id) => {
                let fields = self
                    .types
                    .structure_info(struct_id)
                    .map(|structure| structure.fields.clone())
                    .unwrap_or_default();
                if elements.len() != fields.len() {
                    let structure = self
                        .types
                        .structure_info(struct_id)
                        .map(|structure| structure.name.clone())
                        .unwrap_or_default();
                    self.report(
                        SemanticMessage::InvalidStructInitializer {
                            structure,
                            expected: fields.len(),
                            found: elements.len(),
                        },
                        span,
                    );
                }
                let mut checked = Vec::with_capacity(elements.len());
                for (element, field) in elements.iter().zip(fields.iter()) {
                    checked.push(self.check_initializer_value(field.ty, element, scope));
                }
                HirInitializer::List(checked)
            }
            _ => {
                self.report(
                    SemanticMessage::InitializerNotAllowed {
                        found: self.type_name(ty),
                    },
                    span,
                );
                HirInitializer::None
            }
        }
    }

    fn check_initializer_value(
        &mut self,
        ty: TypeId,
        element: &ast::Expr,
        scope: ScopeId,
    ) -> HirInitializer {
        if let ast::Expr::InitializerList { elements, span } = element {
            if self.types.is_aggregate(ty) {
                return self.check_initializer_list(ty, elements, *span, scope);
            }
            self.report(
                SemanticMessage::InitializerNotAllowed {
                    found: self.type_name(ty),
                },
                *span,
            );
            return HirInitializer::None;
        }
        let checked = self.check_expr(element, scope, Some(ty));
        let checked = self.coerce(checked, ty, TypeContext::Initializer, element.span());
        HirInitializer::Expr(checked)
    }

    fn analyze_assign(&mut self, assign: &ast::AssignStmt, scope: ScopeId) -> HirAssign {
        let (target, target_ty) = self.check_assign_target(&assign.target, scope);
        let written = match &target {
            HirAssignTarget::Variable {
                symbol: Some(symbol),
                ..
            } => Some(*symbol),
            HirAssignTarget::PointerValue { operand, .. } => self.pointer_pointee_symbol(operand),
            _ => None,
        };
        if let Some(symbol) = written {
            if self
                .symbols
                .symbol(symbol)
                .map(|symbol| symbol.kind == SymbolKind::Parameter)
                .unwrap_or(false)
            {
                self.current_parameter_writes.insert(symbol);
            }
        }
        if self.types.is_file(target_ty) {
            self.report(SemanticMessage::FileResourceCopyForbidden, assign.span);
        }
        if self.types.is_dynamic_string(target_ty) {
            self.report(SemanticMessage::StringResourceCopyForbidden, assign.span);
        }
        if self.types.is_dynamic_array(target_ty) {
            self.report(SemanticMessage::DynamicArrayDescriptorCopy, assign.span);
        }
        let value = self.check_expr(&assign.value, scope, Some(target_ty));
        let value = self.coerce(
            value,
            target_ty,
            TypeContext::Assignment,
            assign.value.span(),
        );
        if self.types.is_pointer(target_ty)
            && matches!(self.pointer_origin_of(&value), PointerOrigin::Local(_))
            && !self.assignment_target_is_local(&target)
        {
            self.report(
                SemanticMessage::InvalidPointerOperation {
                    problem: PointerProblem::AddressOfLocalEscapes,
                },
                value.span,
            );
        }
        if self.type_may_contain_pointer_aggregate(target_ty, 0)
            && self.aggregate_origin_of(&value) == AggregateOrigin::MayLocal
            && !self.assignment_target_is_local(&target)
        {
            self.report(
                SemanticMessage::InvalidPointerOperation {
                    problem: PointerProblem::AddressOfLocalEscapes,
                },
                value.span,
            );
        }
        if self.types.is_pointer(target_ty) {
            let origin = self.pointer_origin_of(&value);
            let nullness = self.nullness_of_hir(&value);
            match &target {
                HirAssignTarget::Variable {
                    symbol: Some(symbol),
                    ..
                } => {
                    self.check_pointer_target_lifetime(*symbol, origin, assign.value.span());
                    self.pointer_origins.insert(*symbol, origin);
                    self.pointer_nullness.insert(*symbol, nullness);
                }
                HirAssignTarget::PointerValue { operand, .. } => {
                    let pointee = self.pointer_pointee_symbol(operand).filter(|symbol| {
                        self.symbols
                            .symbol(*symbol)
                            .and_then(|symbol| symbol.type_id)
                            .map(|ty| self.types.is_pointer(ty))
                            .unwrap_or(false)
                    });
                    if let Some(symbol) = pointee {
                        self.check_pointer_target_lifetime(symbol, origin, assign.value.span());
                        self.pointer_origins.insert(symbol, origin);
                        // Writing through a pointer may update any alias of the
                        // pointee, so only the statically identified target keeps
                        // refined nullness.
                        self.weaken_all_pointer_nullness();
                        self.pointer_nullness.insert(symbol, nullness);
                    } else {
                        self.weaken_all_pointer_nullness();
                    }
                }
                _ => {}
            }
        }
        match &target {
            HirAssignTarget::Variable {
                symbol: Some(symbol),
                ty,
                ..
            } => self.update_aggregate_origin(*symbol, *ty, &value, true),
            HirAssignTarget::Variable { symbol: None, .. } => {}
            HirAssignTarget::PointerValue { operand, ty, .. } => {
                if let Some(symbol) = self.pointer_root_symbol(operand) {
                    // A pointer may target one element/field rather than the
                    // whole aggregate. Merge conservatively so a partial update
                    // cannot erase another element's local-address summary.
                    self.update_aggregate_origin(symbol, *ty, &value, false);
                }
            }
            HirAssignTarget::Expression { expression, ty, .. } => {
                if let Some(symbol) = self.pointer_root_symbol(expression) {
                    self.update_aggregate_origin(symbol, *ty, &value, false);
                }
            }
        }
        HirAssign {
            target,
            value,
            span: assign.span,
        }
    }

    fn check_condition(&mut self, condition: &ast::Expr, scope: ScopeId, span: Span) -> HirExpr {
        let boolean = self.types.primitive(Primitive::Boolean);
        let value = self.check_expr(condition, scope, Some(boolean));
        if !self.types.is_error(value.ty) && self.types.kind(value.ty) != Some(TypeKind::Boolean) {
            let found = self.type_name(value.ty);
            self.report(SemanticMessage::InvalidCondition { found }, span);
        }
        value
    }

    fn analyze_if(
        &mut self,
        statement: &ast::IfStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirIf {
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        let constant = condition_constant(&condition);
        let pure = !expression_contains_call(&condition);
        let incoming = self.pointer_origins.clone();
        let incoming_nullness = self.pointer_nullness.clone();
        let incoming_aggregates = self.aggregate_origins.clone();
        let then_unreachable =
            constant == Some(false) || (pure && self.condition_contradicts(&condition, true));
        let else_unreachable =
            constant == Some(true) || (pure && self.condition_contradicts(&condition, false));

        let (then_block, then_completes, then_nullness, then_state, then_aggregates) =
            if then_unreachable {
                let saved_origins = self.pointer_origins.clone();
                let saved_nullness = self.pointer_nullness.clone();
                let saved_aggregates = self.aggregate_origins.clone();
                self.suppress_nullness += 1;
                let then_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                let block =
                    self.analyze_block_in_scope(&statement.then_block, then_scope, return_type);
                self.suppress_nullness -= 1;
                self.pointer_origins = saved_origins;
                self.pointer_nullness = saved_nullness;
                self.aggregate_origins = saved_aggregates;
                (
                    block,
                    false,
                    incoming_nullness.clone(),
                    incoming.clone(),
                    incoming_aggregates.clone(),
                )
            } else {
                if pure {
                    self.apply_condition_refinements(&condition, true);
                }
                let then_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                let block =
                    self.analyze_block_in_scope(&statement.then_block, then_scope, return_type);
                let completes = block_can_complete(&block);
                let nullness = self.pointer_nullness.clone();
                let aggregates = self.aggregate_origins.clone();
                let mut state = incoming.clone();
                self.apply_pointer_block(&block, &mut state, false);
                (block, completes, nullness, state, aggregates)
            };

        self.pointer_origins = incoming.clone();
        self.pointer_nullness = incoming_nullness.clone();
        self.aggregate_origins = incoming_aggregates.clone();
        let (else_branch, else_completes, else_nullness, else_state, else_aggregates) =
            if else_unreachable {
                let saved_origins = self.pointer_origins.clone();
                let saved_nullness = self.pointer_nullness.clone();
                let saved_aggregates = self.aggregate_origins.clone();
                self.suppress_nullness += 1;
                let branch = match &statement.else_branch {
                    None => None,
                    Some(ast::ElseBranch::Block(block)) => {
                        let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                        Some(HirElseBranch::Block(self.analyze_block_in_scope(
                            block,
                            else_scope,
                            return_type,
                        )))
                    }
                    Some(ast::ElseBranch::If(nested)) => {
                        let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                        Some(HirElseBranch::If(Box::new(self.analyze_if(
                            nested,
                            else_scope,
                            return_type,
                        ))))
                    }
                };
                self.suppress_nullness -= 1;
                self.pointer_origins = saved_origins;
                self.pointer_nullness = saved_nullness;
                self.aggregate_origins = saved_aggregates;
                (
                    branch,
                    false,
                    incoming_nullness.clone(),
                    incoming.clone(),
                    incoming_aggregates.clone(),
                )
            } else {
                if pure {
                    self.apply_condition_refinements(&condition, false);
                }
                match &statement.else_branch {
                    None => (
                        None,
                        true,
                        incoming_nullness.clone(),
                        incoming.clone(),
                        incoming_aggregates.clone(),
                    ),
                    Some(ast::ElseBranch::Block(block)) => {
                        let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                        let hir = self.analyze_block_in_scope(block, else_scope, return_type);
                        let completes = block_can_complete(&hir);
                        let aggregates = self.aggregate_origins.clone();
                        let mut state = incoming.clone();
                        self.apply_pointer_block(&hir, &mut state, false);
                        (
                            Some(HirElseBranch::Block(hir)),
                            completes,
                            self.pointer_nullness.clone(),
                            state,
                            aggregates,
                        )
                    }
                    Some(ast::ElseBranch::If(nested)) => {
                        let else_scope = self.symbols.new_scope(scope, ScopeKind::Block);
                        let hir = self.analyze_if(nested, else_scope, return_type);
                        let completes = block_can_complete(&HirBlock {
                            scope: else_scope,
                            statements: vec![HirStmt::If(hir.clone())],
                            span: hir.span,
                        });
                        let aggregates = self.aggregate_origins.clone();
                        let mut state = incoming.clone();
                        self.apply_pointer_statement(
                            &HirStmt::If(hir.clone()),
                            &mut state,
                            0,
                            false,
                        );
                        (
                            Some(HirElseBranch::If(Box::new(hir))),
                            completes,
                            self.pointer_nullness.clone(),
                            state,
                            aggregates,
                        )
                    }
                }
            };
        self.pointer_origins = merge_reachable_states(
            &incoming,
            then_completes,
            &then_state,
            else_completes,
            &else_state,
        );
        self.pointer_nullness = match (then_completes, else_completes) {
            (true, true) => Self::merge_nullness(&then_nullness, &else_nullness),
            (true, false) => then_nullness,
            (false, true) => else_nullness,
            (false, false) => incoming_nullness,
        };
        self.aggregate_origins = match (then_completes, else_completes) {
            (true, true) => merge_aggregate_origins(&then_aggregates, &else_aggregates),
            (true, false) => then_aggregates,
            (false, true) => else_aggregates,
            (false, false) => incoming_aggregates,
        };
        HirIf {
            condition,
            then_block,
            else_branch,
            span: statement.span,
        }
    }

    fn analyze_while(
        &mut self,
        statement: &ast::WhileStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirWhile {
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        if !expression_contains_call(&condition) {
            self.apply_condition_refinements(&condition, true);
        }
        // Repeated execution may carry pointer values from later iterations.
        self.weaken_all_pointer_nullness();
        let before = self.pointer_origins.clone();
        let before_aggregates = self.aggregate_origins.clone();
        let body_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        self.pointer_origins = self.loop_pointer_exit(&body, None, &before);
        self.aggregate_origins =
            merge_aggregate_origins(&before_aggregates, &self.aggregate_origins);
        self.weaken_all_pointer_nullness();
        HirWhile {
            condition,
            body,
            span: statement.span,
        }
    }

    fn analyze_do_while(
        &mut self,
        statement: &ast::DoWhileStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirDoWhile {
        let before = self.pointer_origins.clone();
        let before_aggregates = self.aggregate_origins.clone();
        self.weaken_all_pointer_nullness();
        let body_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        let condition =
            self.check_condition(&statement.condition, scope, statement.condition.span());
        self.pointer_origins = self.loop_pointer_exit(&body, None, &before);
        self.aggregate_origins =
            merge_aggregate_origins(&before_aggregates, &self.aggregate_origins);
        self.weaken_all_pointer_nullness();
        HirDoWhile {
            body,
            condition,
            span: statement.span,
        }
    }

    fn analyze_simplified_loop(
        &mut self,
        statement: &ast::SimplifiedLoopStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirSimplifiedLoop {
        let counter_ty = match &statement.counter {
            None => self.types.primitive(Primitive::Integer),
            Some(counter) => {
                let declared = self.lower_type(&counter.ty);
                if self.types.is_error(declared) {
                    self.types.error()
                } else if !self.types.is_integer(declared) {
                    self.report(
                        SemanticMessage::InvalidLoopCounterType {
                            found: self.type_name(declared),
                        },
                        counter.ty.span,
                    );
                    self.types.error()
                } else {
                    declared
                }
            }
        };

        // Range expressions are evaluated once, in source order, in the
        // enclosing scope. The counter is not visible here.
        let start = self.check_expr(&statement.start, scope, Some(counter_ty));
        let start = self.coerce(
            start,
            counter_ty,
            TypeContext::LoopRange,
            statement.start.span(),
        );
        let end = self.check_expr(&statement.end, scope, Some(counter_ty));
        let end = self.coerce(
            end,
            counter_ty,
            TypeContext::LoopRange,
            statement.end.span(),
        );
        let step = statement.step.as_ref().map(|step| {
            let checked = self.check_expr(step, scope, Some(counter_ty));
            if !self.types.is_error(checked.ty) && !self.types.is_integer(checked.ty) {
                let found = self.type_name(checked.ty);
                self.report(SemanticMessage::InvalidLoopStepType { found }, step.span());
                return self.error_expr(step.span());
            }
            let checked = self.coerce(checked, counter_ty, TypeContext::LoopStep, step.span());
            if let Some(ConstValue::Int(value)) = self.const_value(&checked) {
                if value <= 0 {
                    self.report(
                        SemanticMessage::InvalidLoopStepValue {
                            found: value.to_string(),
                        },
                        step.span(),
                    );
                }
            }
            checked
        });

        let (counter_name, counter_span, implicit_counter) = match &statement.counter {
            Some(counter) => (counter.name.clone(), counter.name_span, false),
            None => (
                keywords::contextual_spelling(self.language(), ContextualIdentity::ImplicitCounter)
                    .unwrap_or("counter")
                    .to_string(),
                statement.loop_span,
                true,
            ),
        };

        // The counter shares the body block scope so a declaration with the
        // same name is a duplicate declaration, and so it disappears after the
        // loop. Nested loops create nested body scopes and naturally shadow.
        let body_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        let counter = self.declare_symbol(
            body_scope,
            &counter_name,
            SymbolKind::LoopCounter,
            counter_span,
            Some(counter_ty),
        );
        let before = self.pointer_origins.clone();
        let before_aggregates = self.aggregate_origins.clone();
        self.weaken_all_pointer_nullness();
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        if let Some(exit) = self.pointer_loop_exit(&body, None, &before, true) {
            self.pointer_origins = exit;
        }
        self.aggregate_origins =
            merge_aggregate_origins(&before_aggregates, &self.aggregate_origins);
        self.weaken_all_pointer_nullness();

        HirSimplifiedLoop {
            counter,
            counter_name,
            counter_ty,
            implicit_counter,
            start,
            end,
            step,
            body,
            loop_span: statement.loop_span,
            span: statement.span,
        }
    }

    fn analyze_for(
        &mut self,
        statement: &ast::ForStmt,
        scope: ScopeId,
        return_type: TypeId,
    ) -> HirFor {
        let loop_scope = self.symbols.new_scope(scope, ScopeKind::Block);
        let initializer = match &statement.initializer {
            None => None,
            Some(ast::ForInitializer::Define(define)) => Some(HirForInitializer::Define(
                self.analyze_define(define, loop_scope),
            )),
            Some(ast::ForInitializer::Assign(assign)) => Some(HirForInitializer::Assign(
                self.analyze_assign(assign, loop_scope),
            )),
        };
        let condition = statement
            .condition
            .as_ref()
            .map(|condition| self.check_condition(condition, loop_scope, condition.span()));
        let loop_entry = self.pointer_origins.clone();
        let loop_entry_aggregates = self.aggregate_origins.clone();
        if let Some(condition) = &condition {
            if !expression_contains_call(condition) {
                self.apply_condition_refinements(condition, true);
            }
        }
        self.weaken_all_pointer_nullness();

        // Type-check/analyze the body first, then the update, matching the
        // execution order (initializer -> condition -> body -> update).
        let body_scope = self.symbols.new_scope(loop_scope, ScopeKind::Block);
        self.loop_depth += 1;
        let body = self.analyze_block_in_scope(&statement.body, body_scope, return_type);
        self.loop_depth -= 1;
        let update = statement
            .update
            .as_ref()
            .map(|update| self.analyze_assign(update, loop_scope));
        self.pointer_origins = self.loop_pointer_exit(&body, update.as_ref(), &loop_entry);
        self.aggregate_origins =
            merge_aggregate_origins(&loop_entry_aggregates, &self.aggregate_origins);
        self.weaken_all_pointer_nullness();
        HirFor {
            scope: loop_scope,
            initializer,
            condition,
            update,
            body,
            span: statement.span,
        }
    }

    fn validate_variable_type(&mut self, ty: TypeId, ty_span: Span, name_span: Span) -> TypeId {
        if self.types.is_void(ty) {
            let type_name = self.type_name(ty);
            self.report(
                SemanticMessage::InvalidVariableType { type_name },
                name_span,
            );
            return self.types.error();
        }
        if self.types.contains_dynamic_array(ty) && !self.types.is_dynamic_array(ty) {
            let pointer_to_descriptor = self
                .types
                .pointer_target(ty)
                .map(|target| self.types.is_dynamic_array(target))
                .unwrap_or(false);
            if !pointer_to_descriptor {
                self.report(SemanticMessage::DynamicArrayDescriptorPosition, ty_span);
                return self.types.error();
            }
        }
        if self.types.contains_file(ty) && !self.types.is_file(ty) {
            let type_name = self.type_name(ty);
            self.report(
                SemanticMessage::FileAggregatePosition { type_name },
                ty_span,
            );
            return self.types.error();
        }
        if self.types.contains_file_reference(ty)
            && !self.types.is_file(ty)
            && self.types.pointer_target(ty) != Some(self.types.file())
        {
            let type_name = self.type_name(ty);
            self.report(SemanticMessage::FilePointerPosition { type_name }, ty_span);
            return self.types.error();
        }
        if self.types.contains_dynamic_string(ty) && !self.types.is_dynamic_string(ty) {
            let type_name = self.type_name(ty);
            self.report(
                SemanticMessage::StringAggregatePosition { type_name },
                ty_span,
            );
            return self.types.error();
        }
        if self.types.contains_dynamic_string_reference(ty)
            && !self.types.is_dynamic_string(ty)
            && self.types.pointer_target(ty) != Some(self.types.dynamic_string())
        {
            let type_name = self.type_name(ty);
            self.report(
                SemanticMessage::StringPointerPosition { type_name },
                ty_span,
            );
            return self.types.error();
        }
        if let Some(target) = self.types.pointer_target(ty) {
            if self.types.is_void(target) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerToVoid,
                    },
                    ty_span,
                );
                return self.types.error();
            }
        }
        ty
    }

    fn check_assign_target(
        &mut self,
        target: &ast::AssignTarget,
        scope: ScopeId,
    ) -> (HirAssignTarget, TypeId) {
        match target {
            ast::AssignTarget::Variable { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                let (kind, type_id) = match symbol.and_then(|id| self.symbols.symbol(id)) {
                    Some(symbol) => (Some(symbol.kind), symbol.type_id),
                    None => (None, None),
                };
                if matches!(kind, Some(SymbolKind::LoopCounter)) {
                    self.report(
                        SemanticMessage::LoopCounterReadOnly { name: name.clone() },
                        *span,
                    );
                }
                let ty = if matches!(kind, Some(SymbolKind::Function | SymbolKind::EntryPoint)) {
                    self.report(SemanticMessage::InvalidAssignmentTarget, *span);
                    self.types.error()
                } else if let Some(SymbolKind::FileConstant(_)) = kind {
                    self.report(
                        SemanticMessage::FileConstantReadOnly { name: name.clone() },
                        *span,
                    );
                    self.types.error()
                } else if matches!(
                    kind,
                    Some(SymbolKind::MathConstant(_) | SymbolKind::MathStatusConstant(_))
                ) {
                    self.report(
                        SemanticMessage::MathConstantReadOnly { name: name.clone() },
                        *span,
                    );
                    self.types.error()
                } else {
                    type_id.unwrap_or_else(|| self.types.error())
                };
                (
                    HirAssignTarget::Variable {
                        name: name.clone(),
                        symbol,
                        ty,
                        span: *span,
                    },
                    ty,
                )
            }
            ast::AssignTarget::PointerValue { operand, span } => {
                let expression = self.check_expr(operand, scope, None);
                if self.suppress_nullness == 0
                    && self.types.is_pointer(expression.ty)
                    && self.nullness_of_hir(&expression) == Nullness::Null
                {
                    self.report(SemanticMessage::NullDereference, expression.span);
                }
                match self.types.pointer_target(expression.ty) {
                    Some(ty) => (
                        HirAssignTarget::PointerValue {
                            operand: Box::new(expression),
                            ty,
                            span: *span,
                        },
                        ty,
                    ),
                    None => {
                        if !self.types.is_error(expression.ty) {
                            self.report(
                                SemanticMessage::InvalidPointerOperation {
                                    problem: PointerProblem::DereferenceNonPointer,
                                },
                                *span,
                            );
                        }
                        let error = self.types.error();
                        (
                            HirAssignTarget::PointerValue {
                                operand: Box::new(expression),
                                ty: error,
                                span: *span,
                            },
                            error,
                        )
                    }
                }
            }
            ast::AssignTarget::Expression { expression, span } => {
                if !ast_is_lvalue(expression) {
                    self.report(SemanticMessage::InvalidAssignmentTarget, *span);
                }
                let checked = self.check_expr(expression, scope, None);
                let ty = checked.ty;
                (
                    HirAssignTarget::Expression {
                        expression: checked,
                        ty,
                        span: *span,
                    },
                    ty,
                )
            }
        }
    }

    // --- Expressions -------------------------------------------------------

    fn check_expr(
        &mut self,
        expression: &ast::Expr,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if self.expr_depth >= MAX_EXPRESSION_DEPTH {
            self.report(SemanticMessage::ExpressionTooComplex, expression.span());
            return self.error_expr(expression.span());
        }
        self.expr_depth += 1;
        let result = self.check_expr_inner(expression, scope, expected);
        self.expr_depth -= 1;
        result
    }

    fn check_expr_inner(
        &mut self,
        expression: &ast::Expr,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        match expression {
            ast::Expr::IntegerLiteral { text, span } => {
                self.check_integer_literal(text, *span, expected)
            }
            ast::Expr::FloatLiteral { text, span } => {
                self.check_float_literal(text, *span, expected)
            }
            ast::Expr::BooleanLiteral { value, span } => HirExpr {
                kind: HirExprKind::BooleanLiteral { value: *value },
                ty: self.types.primitive(Primitive::Boolean),
                span: *span,
            },
            ast::Expr::CharacterLiteral { value, span } => HirExpr {
                kind: HirExprKind::CharacterLiteral { value: *value },
                ty: self.types.primitive(Primitive::Character),
                span: *span,
            },
            ast::Expr::StringLiteral { value, span } => HirExpr {
                kind: HirExprKind::StringLiteral {
                    value: value.clone(),
                },
                ty: self.types.primitive(Primitive::String),
                span: *span,
            },
            ast::Expr::NullLiteral { span } => self.check_null_literal(*span, expected),
            ast::Expr::Identifier { name, span } => {
                let symbol = self.resolve(scope, name, *span);
                let (kind, type_id) = match symbol.and_then(|id| self.symbols.symbol(id)) {
                    Some(symbol) => (Some(symbol.kind), symbol.type_id),
                    None => (None, None),
                };
                if matches!(kind, Some(SymbolKind::Function | SymbolKind::EntryPoint)) {
                    self.report(
                        SemanticMessage::FunctionUsedAsValue { name: name.clone() },
                        *span,
                    );
                    return self.error_expr(*span);
                }
                let ty = type_id.unwrap_or_else(|| self.types.error());
                if let Some(SymbolKind::FileConstant(constant)) = kind {
                    let kind = match constant {
                        file::FileConstant::Mode(mode) => HirExprKind::FileModeConstant { mode },
                        file::FileConstant::Status(status) => {
                            HirExprKind::FileStatusConstant { status }
                        }
                    };
                    return HirExpr {
                        kind,
                        ty,
                        span: *span,
                    };
                }
                if let Some(SymbolKind::MathConstant(constant)) = kind {
                    return HirExpr {
                        kind: HirExprKind::MathConstant { constant },
                        ty,
                        span: *span,
                    };
                }
                if let Some(SymbolKind::MathStatusConstant(status)) = kind {
                    return HirExpr {
                        kind: HirExprKind::MathStatusConstant { status },
                        ty,
                        span: *span,
                    };
                }
                HirExpr {
                    kind: HirExprKind::Identifier {
                        name: name.clone(),
                        symbol,
                    },
                    ty,
                    span: *span,
                }
            }
            ast::Expr::Parenthesized { inner, span } => {
                let inner = self.check_expr(inner, scope, expected);
                let ty = inner.ty;
                HirExpr {
                    kind: HirExprKind::Parenthesized {
                        inner: Box::new(inner),
                    },
                    ty,
                    span: *span,
                }
            }
            ast::Expr::Unary { op, operand, span } => {
                self.check_unary(*op, operand, *span, scope, expected)
            }
            ast::Expr::Binary {
                op,
                left,
                right,
                span,
            } => self.check_binary(*op, left, right, *span, scope, expected),
            ast::Expr::Call {
                callee,
                callee_span,
                type_arguments,
                args,
                span,
            } => self.check_call(callee, *callee_span, type_arguments, args, *span, scope),
            ast::Expr::Convert { ty, value, span } => {
                self.check_conversion(ty, value, *span, scope)
            }
            ast::Expr::PointerAddress { operand, span } => {
                self.check_address(operand, *span, scope, expected)
            }
            ast::Expr::PointerValue { operand, span } => self.check_deref(operand, *span, scope),
            ast::Expr::Index { base, index, span } => {
                let base = self.check_expr(base, scope, None);
                if self.types.is_error(base.ty) {
                    return self.error_expr(*span);
                }
                let integer = self.types.primitive(Primitive::Integer);
                let index_expr = self.check_expr(index, scope, Some(integer));
                if self.types.is_error(index_expr.ty) {
                    return self.error_expr(*span);
                }
                if !self.types.is_integer(index_expr.ty)
                    && self.types.kind(index_expr.ty) != Some(TypeKind::Character)
                {
                    let found = self.type_name(index_expr.ty);
                    self.report(SemanticMessage::InvalidIndexType { found }, index_expr.span);
                    return self.error_expr(*span);
                }

                if let Some(element) = self.types.dynamic_array_element(base.ty) {
                    if !matches!(
                        base.kind,
                        HirExprKind::Identifier { .. } | HirExprKind::PointerValue { .. }
                    ) {
                        self.report(
                            SemanticMessage::InvalidCollectionOperation {
                                problem: CollectionProblem::IndexBase,
                            },
                            base.span,
                        );
                        return self.error_expr(*span);
                    }
                    return HirExpr {
                        kind: HirExprKind::DynamicArrayIndex {
                            array: Box::new(base),
                            index: Box::new(index_expr),
                            element_ty: element,
                        },
                        ty: element,
                        span: *span,
                    };
                }

                if let Some((element, length)) = self.types.array_info(base.ty) {
                    if let Some(ConstValue::Int(value)) = self.const_value(&index_expr) {
                        if value < 0 || value as u128 >= length as u128 {
                            self.report(
                                SemanticMessage::ConstantIndexOutOfBounds {
                                    index: value,
                                    length,
                                },
                                index_expr.span,
                            );
                            return self.error_expr(*span);
                        }
                    }
                    return HirExpr {
                        kind: HirExprKind::Index {
                            base: Box::new(base),
                            index: Box::new(index_expr),
                        },
                        ty: element,
                        span: *span,
                    };
                }

                if let Some(element) = self.types.pointer_target(base.ty) {
                    if !self.memory_module {
                        self.report(SemanticMessage::HeapIndexRequiresMemoryModule, *span);
                        return self.error_expr(*span);
                    }
                    if matches!(self.pointer_origin_of(&base), PointerOrigin::Local(_)) {
                        let found = self.type_name(base.ty);
                        self.report(
                            SemanticMessage::HeapIndexBaseNotAllocation { found },
                            base.span,
                        );
                        return self.error_expr(*span);
                    }
                    return HirExpr {
                        kind: HirExprKind::HeapIndex {
                            base: Box::new(base),
                            index: Box::new(index_expr),
                            element_ty: element,
                        },
                        ty: element,
                        span: *span,
                    };
                }

                let found = self.type_name(base.ty);
                self.report(SemanticMessage::InvalidIndexBase { found }, base.span);
                self.error_expr(*span)
            }
            ast::Expr::Member {
                base,
                field,
                field_span,
                span,
            } => {
                let base = self.check_expr(base, scope, None);
                if self.types.is_error(base.ty) {
                    return self.error_expr(*span);
                }
                let Some(struct_id) = self.types.struct_id(base.ty) else {
                    let found = self.type_name(base.ty);
                    self.report(SemanticMessage::InvalidMemberBase { found }, base.span);
                    return self.error_expr(*span);
                };
                let Some((field_index, field_info)) = self.types.struct_field(struct_id, field)
                else {
                    let structure = self
                        .types
                        .structure_info(struct_id)
                        .map(|structure| structure.name.clone())
                        .unwrap_or_default();
                    self.report(
                        SemanticMessage::UnknownField {
                            field: field.clone(),
                            structure,
                        },
                        *field_span,
                    );
                    return self.error_expr(*span);
                };
                let ty = field_info.ty;
                HirExpr {
                    kind: HirExprKind::Member {
                        base: Box::new(base),
                        struct_id,
                        field_index,
                    },
                    ty,
                    span: *span,
                }
            }
            ast::Expr::InitializerList { span, .. } => {
                self.report(
                    SemanticMessage::InitializerNotAllowed {
                        found: "this position".to_string(),
                    },
                    *span,
                );
                self.error_expr(*span)
            }
            ast::Expr::NamedInitializer {
                type_name,
                type_span,
                fields,
                span,
            } => {
                self.check_named_initializer(type_name, *type_span, fields, *span, expected, scope)
            }
        }
    }

    fn check_named_initializer(
        &mut self,
        type_name: &str,
        type_span: Span,
        fields: &[ast::NamedField],
        span: Span,
        expected: Option<TypeId>,
        scope: ScopeId,
    ) -> HirExpr {
        if fields.len() > MAX_INITIALIZER_ELEMENTS {
            self.report(
                SemanticMessage::InitializerTooLarge {
                    found: fields.len(),
                },
                span,
            );
            return self.error_expr(span);
        }
        let Some(struct_ty) = self.resolve_structure_name(type_name, type_span) else {
            return self.error_expr(span);
        };
        let Some(struct_id) = self.types.struct_id(struct_ty) else {
            return self.error_expr(span);
        };
        if let Some(expected) = expected {
            if !self.types.is_error(expected) && expected != struct_ty {
                let found = self.type_name(struct_ty);
                let expected_name = self.type_name(expected);
                self.report(
                    SemanticMessage::IncompatibleTypes {
                        found,
                        expected: expected_name,
                        context: TypeContext::Initializer,
                    },
                    type_span,
                );
            }
        }
        let Some(structure) = self.types.structure_info(struct_id) else {
            return self.error_expr(span);
        };
        let structure_name = structure.name.clone();
        let field_info = structure.fields.clone();
        let mut seen = std::collections::HashSet::new();
        let mut resolved = Vec::new();
        for field in fields {
            if !seen.insert(field.name.clone()) {
                self.report(
                    SemanticMessage::DuplicateInitializerField {
                        field: field.name.clone(),
                    },
                    field.name_span,
                );
                continue;
            }
            let Some((index, info)) = self
                .types
                .struct_field(struct_id, &field.name)
                .map(|(index, info)| (index, info.clone()))
            else {
                self.report(
                    SemanticMessage::UnknownField {
                        field: field.name.clone(),
                        structure: structure_name.clone(),
                    },
                    field.name_span,
                );
                continue;
            };
            let initializer = self.check_initializer_value(info.ty, &field.value, scope);
            resolved.push((index, initializer));
        }
        for info in &field_info {
            if !seen.contains(&info.name) {
                self.report(
                    SemanticMessage::MissingInitializerField {
                        field: info.name.clone(),
                        structure: structure_name.clone(),
                    },
                    type_span,
                );
            }
        }
        HirExpr {
            kind: HirExprKind::NamedInitializer {
                struct_id,
                fields: resolved,
            },
            ty: struct_ty,
            span,
        }
    }

    fn check_integer_literal(
        &mut self,
        text: &str,
        span: Span,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if let Some(target) = expected {
            if self.types.is_float(target) {
                let parsed = match text.parse::<f64>() {
                    Ok(value) => value,
                    Err(_) => {
                        let expected_name = self.type_name(target);
                        self.report(
                            SemanticMessage::InvalidLiteral {
                                text: text.to_string(),
                                expected: expected_name,
                            },
                            span,
                        );
                        return self.error_expr(span);
                    }
                };
                let valid = parsed.is_finite()
                    && (self.types.kind(target) != Some(TypeKind::Decimal)
                        || (parsed as f32).is_finite());
                if !valid {
                    let expected_name = self.type_name(target);
                    self.report(
                        SemanticMessage::InvalidLiteral {
                            text: text.to_string(),
                            expected: expected_name,
                        },
                        span,
                    );
                    return self.error_expr(span);
                }
                return HirExpr {
                    kind: HirExprKind::FloatLiteral {
                        text: text.to_string(),
                        value: parsed,
                    },
                    ty: target,
                    span,
                };
            }
        }

        let target = match expected {
            Some(ty) if self.types.is_integer(ty) => ty,
            _ => self.types.primitive(Primitive::Integer),
        };
        let value = match text.parse::<i128>() {
            Ok(value) => value,
            Err(_) => {
                let expected_name = self.type_name(target);
                self.report(
                    SemanticMessage::InvalidLiteral {
                        text: text.to_string(),
                        expected: expected_name,
                    },
                    span,
                );
                return self.error_expr(span);
            }
        };
        if !self.integer_fits(value, target) {
            let expected_name = self.type_name(target);
            self.report(
                SemanticMessage::InvalidLiteral {
                    text: text.to_string(),
                    expected: expected_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        HirExpr {
            kind: HirExprKind::IntegerLiteral {
                text: text.to_string(),
                value,
            },
            ty: target,
            span,
        }
    }

    fn check_float_literal(&mut self, text: &str, span: Span, expected: Option<TypeId>) -> HirExpr {
        let target = match expected {
            Some(ty) if self.types.is_float(ty) => ty,
            _ => self.types.primitive(Primitive::Double),
        };
        let valid = if self.types.kind(target) == Some(TypeKind::Decimal) {
            text.parse::<f32>()
                .map(|value| value.is_finite())
                .unwrap_or(false)
        } else {
            text.parse::<f64>()
                .map(|value| value.is_finite())
                .unwrap_or(false)
        };
        if !valid {
            let expected_name = self.type_name(target);
            self.report(
                SemanticMessage::InvalidLiteral {
                    text: text.to_string(),
                    expected: expected_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        let value = if self.types.kind(target) == Some(TypeKind::Decimal) {
            text.parse::<f32>().expect("validated") as f64
        } else {
            text.parse::<f64>().expect("validated")
        };
        HirExpr {
            kind: HirExprKind::FloatLiteral {
                text: text.to_string(),
                value,
            },
            ty: target,
            span,
        }
    }

    fn check_unary(
        &mut self,
        op: ast::UnaryOp,
        operand: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if op == ast::UnaryOp::Not {
            let boolean = self.types.primitive(Primitive::Boolean);
            let operand = self.check_expr(operand, scope, Some(boolean));
            if self.types.is_error(operand.ty) {
                return self.error_expr(span);
            }
            if self.types.kind(operand.ty) != Some(TypeKind::Boolean) {
                let found = self.type_name(operand.ty);
                self.report(SemanticMessage::InvalidLogicalOperand { found }, span);
                return self.error_expr(span);
            }
            return HirExpr {
                kind: HirExprKind::Unary {
                    op: ast::UnaryOp::Not,
                    operand: Box::new(operand),
                },
                ty: boolean,
                span,
            };
        }
        if op == ast::UnaryOp::Negate {
            if let ast::Expr::IntegerLiteral { text, .. } = operand {
                let target = match expected {
                    Some(ty) if self.types.is_integer(ty) => ty,
                    _ => self.types.primitive(Primitive::Integer),
                };
                if let Some((min, _)) = self.types.integer_bounds(target) {
                    if let Ok(magnitude) = text.parse::<i128>() {
                        if magnitude > 0 && magnitude == -min {
                            return HirExpr {
                                kind: HirExprKind::IntegerLiteral {
                                    text: format!("-{text}"),
                                    value: min,
                                },
                                ty: target,
                                span,
                            };
                        }
                    }
                }
            }
        }

        let operand = self.check_expr(operand, scope, expected);
        if self.types.is_error(operand.ty) {
            return self.error_expr(span);
        }
        if !self.types.is_numeric(operand.ty) {
            let found = self.type_name(operand.ty);
            self.report(SemanticMessage::InvalidArithmeticOperand { found }, span);
            return self.error_expr(span);
        }
        let ty = operand.ty;
        if let Some(ConstValue::Int(value)) = self.const_value(&operand) {
            let result = match op {
                ast::UnaryOp::Plus => Some(value),
                ast::UnaryOp::Negate => value.checked_neg(),
                ast::UnaryOp::Not => None,
            };
            let Some(result) = result else {
                self.report(SemanticMessage::IntegerOverflow, span);
                return self.error_expr(span);
            };
            if !self.integer_fits(result, ty) {
                self.report(SemanticMessage::IntegerOverflow, span);
                return self.error_expr(span);
            }
        }
        HirExpr {
            kind: HirExprKind::Unary {
                op,
                operand: Box::new(operand),
            },
            ty,
            span,
        }
    }

    fn check_binary(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        match op {
            ast::BinaryOp::Add
            | ast::BinaryOp::Subtract
            | ast::BinaryOp::Multiply
            | ast::BinaryOp::Divide
            | ast::BinaryOp::Remainder => {
                self.check_arithmetic(op, left_ast, right_ast, span, scope, expected)
            }
            ast::BinaryOp::Equal
            | ast::BinaryOp::NotEqual
            | ast::BinaryOp::Less
            | ast::BinaryOp::LessEqual
            | ast::BinaryOp::Greater
            | ast::BinaryOp::GreaterEqual => {
                self.check_comparison(op, left_ast, right_ast, span, scope)
            }
            ast::BinaryOp::LogicalAnd | ast::BinaryOp::LogicalOr => {
                self.check_logical(op, left_ast, right_ast, span, scope)
            }
        }
    }

    fn check_logical(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let boolean = self.types.primitive(Primitive::Boolean);
        let left = self.check_expr(left_ast, scope, Some(boolean));
        let before_right = self.pointer_nullness.clone();
        let before_right_aggregates = self.aggregate_origins.clone();
        if !expression_contains_call(&left) && !ast_expression_contains_call(right_ast) {
            self.apply_condition_refinements(&left, matches!(op, ast::BinaryOp::LogicalAnd));
        }
        let right = self.check_expr(right_ast, scope, Some(boolean));
        let after_right = self.pointer_nullness.clone();
        self.pointer_nullness = Self::merge_nullness(&before_right, &after_right);
        self.aggregate_origins =
            merge_aggregate_origins(&before_right_aggregates, &self.aggregate_origins);
        let mut invalid = false;
        for operand in [&left, &right] {
            if !self.types.is_error(operand.ty)
                && self.types.kind(operand.ty) != Some(TypeKind::Boolean)
            {
                let found = self.type_name(operand.ty);
                self.report(
                    SemanticMessage::InvalidLogicalOperand { found },
                    operand.span,
                );
                invalid = true;
            }
        }
        if invalid || self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        HirExpr {
            kind: HirExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            ty: boolean,
            span,
        }
    }

    fn check_comparison(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        // Null comparisons are typed by the non-null pointer operand. Ordering
        // and null-to-null comparisons require an explicit future decision.
        let left_null = is_null_literal(left_ast);
        let right_null = is_null_literal(right_ast);
        if left_null || right_null {
            if left_null && right_null
                || !matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual)
            {
                self.report(SemanticMessage::NullComparisonRequiresPointer, span);
                return self.error_expr(span);
            }
            let (pointer_ast, null_ast) = if left_null {
                (right_ast, left_ast)
            } else {
                (left_ast, right_ast)
            };
            let pointer = self.check_expr(pointer_ast, scope, None);
            if self.types.is_error(pointer.ty) {
                return self.error_expr(span);
            }
            if !self.types.is_pointer(pointer.ty) {
                self.report(SemanticMessage::NullComparisonRequiresPointer, span);
                return self.error_expr(span);
            }
            let null = self.check_expr(null_ast, scope, Some(pointer.ty));
            if self.types.is_error(null.ty) {
                return self.error_expr(span);
            }
            let (left, right) = if left_null {
                (null, pointer)
            } else {
                (pointer, null)
            };
            return HirExpr {
                kind: HirExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                ty: self.types.primitive(Primitive::Boolean),
                span,
            };
        }
        let left_is_literal = is_context_literal(left_ast);
        let right_is_literal = is_context_literal(right_ast);
        let (left, right) = if left_is_literal && !right_is_literal {
            let right = self.check_expr(right_ast, scope, None);
            let left_expected = if self.types.is_numeric(right.ty) {
                Some(right.ty)
            } else {
                None
            };
            let left = self.check_expr(left_ast, scope, left_expected);
            (left, right)
        } else {
            let left = self.check_expr(left_ast, scope, None);
            let right_expected = if self.types.is_numeric(left.ty) {
                Some(left.ty)
            } else {
                None
            };
            let right = self.check_expr(right_ast, scope, right_expected);
            (left, right)
        };
        if self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        let boolean = self.types.primitive(Primitive::Boolean);
        if self.types.is_numeric(left.ty) && self.types.is_numeric(right.ty) {
            if let Some(common) = self.common_arithmetic_type(left.ty, right.ty) {
                return HirExpr {
                    kind: HirExprKind::Binary {
                        op,
                        left: Box::new(self.apply_implicit(left, common)),
                        right: Box::new(self.apply_implicit(right, common)),
                    },
                    ty: boolean,
                    span,
                };
            }
        } else if (self.types.kind(left.ty) == Some(TypeKind::Boolean)
            && self.types.kind(right.ty) == Some(TypeKind::Boolean)
            && matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual))
            || (self.types.kind(left.ty) == Some(TypeKind::Character)
                && self.types.kind(right.ty) == Some(TypeKind::Character))
            || (matches!(
                (self.types.kind(left.ty), self.types.kind(right.ty)),
                (Some(TypeKind::FileStatus), Some(TypeKind::FileStatus))
                    | (Some(TypeKind::MathStatus), Some(TypeKind::MathStatus))
                    | (Some(TypeKind::FileMode), Some(TypeKind::FileMode))
            ) && matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual))
        {
            return HirExpr {
                kind: HirExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                ty: boolean,
                span,
            };
        }
        let left_name = self.type_name(left.ty);
        let right_name = self.type_name(right.ty);
        self.report(
            SemanticMessage::InvalidComparisonOperands {
                left: left_name,
                right: right_name,
                operator: comparison_operator_text(op).to_string(),
            },
            span,
        );
        self.error_expr(span)
    }

    fn check_arithmetic(
        &mut self,
        op: ast::BinaryOp,
        left_ast: &ast::Expr,
        right_ast: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        // Type literal operands from the non-literal operand when exactly one
        // side is a literal. This keeps `byteValue + 1` and `1 + byteValue`
        // identical, instead of letting source order pick `byte` vs `integer`.
        let left_is_literal = is_context_literal(left_ast);
        let right_is_literal = is_context_literal(right_ast);
        let (mut left, right) = if left_is_literal && !right_is_literal {
            let right = self.check_expr(right_ast, scope, expected);
            let left_expected = if self.types.is_numeric(right.ty) {
                Some(right.ty)
            } else {
                expected
            };
            let left = self.check_expr(left_ast, scope, left_expected);
            (left, right)
        } else {
            let left = self.check_expr(left_ast, scope, expected);
            let right_expected = if self.types.is_numeric(left.ty) {
                Some(left.ty)
            } else {
                expected
            };
            let right = self.check_expr(right_ast, scope, right_expected);
            (left, right)
        };
        if self.types.is_error(left.ty) || self.types.is_error(right.ty) {
            return self.error_expr(span);
        }
        let mut common = self.common_arithmetic_type(left.ty, right.ty);
        if common.is_none() && self.types.is_float(right.ty) && is_context_literal(left_ast) {
            // Context-sensitive literal retry: `1 + decimalValue` should type the
            // literal from the floating operand rather than fail on int/decimal.
            // Restricted to literals to avoid duplicating diagnostics. If the
            // retry fails, discard its speculative diagnostics so the original
            // incompatible-operands diagnostic is reported exactly once.
            let before_retry = self.diagnostics.len();
            let retried = self.check_expr(left_ast, scope, Some(right.ty));
            if !self.types.is_error(retried.ty) {
                left = retried;
                common = self.common_arithmetic_type(left.ty, right.ty);
            } else {
                self.diagnostics.truncate(before_retry);
            }
        }
        let Some(common) = common else {
            let left_name = self.type_name(left.ty);
            let right_name = self.type_name(right.ty);
            self.report(
                SemanticMessage::InvalidArithmeticOperands {
                    left: left_name,
                    right: right_name,
                },
                span,
            );
            return self.error_expr(span);
        };
        if matches!(op, ast::BinaryOp::Remainder) && self.types.is_float(common) {
            let left_name = self.type_name(left.ty);
            let right_name = self.type_name(right.ty);
            self.report(
                SemanticMessage::InvalidArithmeticOperands {
                    left: left_name,
                    right: right_name,
                },
                span,
            );
            return self.error_expr(span);
        }
        let left = self.apply_implicit(left, common);
        let right = self.apply_implicit(right, common);

        if matches!(op, ast::BinaryOp::Divide | ast::BinaryOp::Remainder) {
            if let Some(ConstValue::Int(0)) = self.const_value(&right) {
                self.report(
                    SemanticMessage::DivisionByZero {
                        remainder: matches!(op, ast::BinaryOp::Remainder),
                    },
                    span,
                );
                return self.error_expr(span);
            }
        }

        if let (Some(ConstValue::Int(a)), Some(ConstValue::Int(b))) =
            (self.const_value(&left), self.const_value(&right))
        {
            if self.types.is_integer(common) {
                if matches!(op, ast::BinaryOp::Divide | ast::BinaryOp::Remainder) && b == -1 {
                    if let Some((min, _)) = self.types.integer_bounds(common) {
                        if a == min {
                            // ADR-010: signed-minimum division/remainder by -1 is a
                            // checked-arithmetic error for every supported width.
                            self.report(SemanticMessage::IntegerOverflow, span);
                            return self.error_expr(span);
                        }
                    }
                }
                let result = match op {
                    ast::BinaryOp::Add => a.checked_add(b),
                    ast::BinaryOp::Subtract => a.checked_sub(b),
                    ast::BinaryOp::Multiply => a.checked_mul(b),
                    ast::BinaryOp::Divide => a.checked_div(b),
                    ast::BinaryOp::Remainder => a.checked_rem(b),
                    _ => None,
                };
                let Some(result) = result else {
                    self.report(SemanticMessage::IntegerOverflow, span);
                    return self.error_expr(span);
                };
                if !self.integer_fits(result, common) {
                    self.report(SemanticMessage::IntegerOverflow, span);
                    return self.error_expr(span);
                }
            }
        }

        HirExpr {
            kind: HirExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            ty: common,
            span,
        }
    }

    fn check_call(
        &mut self,
        callee: &str,
        callee_span: Span,
        type_arguments: &[ast::TypeRef],
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if is_file_write_name(callee, self.language()) {
            return self.check_file_write(args, span, scope);
        }
        if is_read_path_name(callee, self.language()) {
            return self.check_file_read_path(args, span, scope);
        }
        if let Some(operation) = input::operation(callee, self.language()) {
            return self.check_input_operation(operation, callee, args, span, scope);
        }
        if let Some(operation) = math::operation(callee, self.language()) {
            return self.check_math_operation(operation, callee, args, span, scope);
        }
        if let Some(operation) = file::operation(callee, self.language()) {
            return self.check_file_operation(operation, callee, args, span, scope);
        }
        if let Some(operation) = string::operation(callee, self.language()) {
            return self.check_string_operation(operation, callee, args, span, scope);
        }
        if let Some(operation) = collection::operation(callee, self.language()) {
            return self.check_collection_call(operation, type_arguments, args, span, scope);
        }
        let Some(symbol) = self.resolve(scope, callee, callee_span) else {
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        };
        let kind = self.symbols.symbol(symbol).map(|symbol| symbol.kind);
        if matches!(
            kind,
            Some(
                SymbolKind::MemoryAllocate
                    | SymbolKind::MemoryFree
                    | SymbolKind::MemoryReallocate
                    | SymbolKind::MemorySize
                    | SymbolKind::MemoryCopy
                    | SymbolKind::MemoryMove
                    | SymbolKind::MemoryFill
            )
        ) {
            return self.check_memory_call(
                kind.expect("memory kind"),
                callee,
                type_arguments,
                args,
                span,
                scope,
            );
        }
        if !matches!(
            kind,
            Some(SymbolKind::Function | SymbolKind::ExternalFunction | SymbolKind::EntryPoint)
        ) {
            self.report(
                SemanticMessage::NotCallable {
                    name: callee.to_string(),
                },
                callee_span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if !type_arguments.is_empty() {
            self.report(
                SemanticMessage::UnsupportedTypedCall {
                    function: callee.to_string(),
                },
                callee_span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let canonical = self.symbols.canonical_symbol(symbol);
        if self
            .symbols
            .symbol(canonical)
            .map(|symbol| symbol.kind == SymbolKind::ExternalFunction)
            .unwrap_or(false)
        {
            let Some(signature) = self.signatures.get(&canonical).cloned() else {
                self.report(
                    SemanticMessage::NotCallable {
                        name: callee.to_string(),
                    },
                    callee_span,
                );
                return self.error_expr(span);
            };
            return self.check_external_call(canonical, callee, &signature, args, span, scope);
        }
        let Some(signature) = self.signatures.get(&canonical).cloned() else {
            self.report(
                SemanticMessage::NotCallable {
                    name: callee.to_string(),
                },
                callee_span,
            );
            return self.error_expr(span);
        };

        let mut hir_args = Vec::with_capacity(args.len());
        if signature.params.len() != args.len() {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: signature.params.len(),
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                hir_args.push(self.check_expr(argument, scope, None));
            }
            return self.error_expr(span);
        }
        for (argument, expected) in args.iter().zip(signature.params.iter().copied()) {
            let value = self.check_expr(argument, scope, Some(expected));
            let value = self.coerce(value, expected, TypeContext::Argument, argument.span());
            hir_args.push(value);
        }
        // A call may mutate pointer variables through pointer-to-pointer
        // arguments or otherwise return aliases. Refined nullness is not
        // propagated across an arbitrary call boundary.
        self.record_output_call(canonical, &hir_args, args);
        self.weaken_mutated_pointer_targets(&hir_args, &signature.params);
        self.weaken_all_pointer_nullness();
        HirExpr {
            kind: HirExprKind::Call {
                symbol: Some(canonical),
                args: hir_args,
            },
            ty: signature.return_type,
            span,
        }
    }

    fn aggregate_mutation_target(
        &self,
        argument: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> Option<SymbolId> {
        match &argument.kind {
            HirExprKind::PointerAddress { operand } => self.lvalue_root_symbol_in(operand, state),
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self
                .symbols
                .symbol(*symbol)
                .and_then(|symbol| symbol.type_id)
                .map(|ty| self.types.is_pointer(ty))
                .unwrap_or(false) =>
            {
                Some(*symbol)
            }
            HirExprKind::PointerValue { operand } => self
                .pointer_symbol_of(operand)
                .or_else(|| self.lvalue_root_symbol(operand)),
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.aggregate_mutation_target(value, state)
            }
            _ => None,
        }
    }

    fn argument_may_carry_local_pointer(&self, argument: &HirExpr) -> bool {
        if matches!(
            self.aggregate_origin_of(argument),
            AggregateOrigin::MayLocal | AggregateOrigin::Caller
        ) {
            return true;
        }
        matches!(
            self.pointer_origin_of(argument),
            PointerOrigin::Local(_)
                | PointerOrigin::MayLocal
                | PointerOrigin::CallMayLocal
                | PointerOrigin::Caller
        )
    }

    /// Conservatively mark pointer variables whose address or alias may be
    /// written through a call. The callee may store any pointer, including the
    /// address of its own automatic storage, through that slot.
    fn weaken_mutated_pointer_targets(&mut self, args: &[HirExpr], params: &[TypeId]) {
        for (argument, expected) in args.iter().zip(params.iter().copied()) {
            let Some(target) = self.types.pointer_target(expected) else {
                continue;
            };
            if !self.types.is_pointer(target) {
                continue;
            }
            let slot = self.pointer_slot_target(argument, &self.pointer_origins);
            if let Some(symbol) = slot {
                self.pointer_origins
                    .insert(symbol, PointerOrigin::CallMayLocal);
            } else {
                // An unknown pointer-to-pointer alias may target any pointer
                // variable. Refuse to keep a precise provenance claim.
                for origin in self.pointer_origins.values_mut() {
                    if !matches!(origin, PointerOrigin::Local(_) | PointerOrigin::MayLocal) {
                        *origin = PointerOrigin::CallMayLocal;
                    }
                }
            }
        }
        for (index, (argument, expected)) in args.iter().zip(params.iter().copied()).enumerate() {
            let Some(pointee) = self.types.pointer_target(expected) else {
                continue;
            };
            if !self.types.is_aggregate(pointee) || !self.types.contains_pointer(pointee) {
                continue;
            }
            let Some(target_symbol) =
                self.aggregate_mutation_target(argument, &self.pointer_origins)
            else {
                continue;
            };
            let may_store_local = args.iter().enumerate().any(|(other_index, other)| {
                other_index != index && self.argument_may_carry_local_pointer(other)
            });
            if may_store_local {
                self.aggregate_origins
                    .insert(target_symbol, AggregateOrigin::MayLocal);
            }
        }
    }

    /// Pointer variable whose storage may be written through a
    /// pointer-to-pointer argument.
    fn pointer_slot_target(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => self.lvalue_root_symbol_in(operand, state),
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self
                .symbols
                .symbol(*symbol)
                .and_then(|symbol| symbol.type_id)
                .map(|ty| {
                    self.types
                        .pointer_target(ty)
                        .map(|target| self.types.is_pointer(target))
                        .unwrap_or(false)
                })
                .unwrap_or(false) =>
            {
                match state.get(symbol) {
                    Some(PointerOrigin::Local(target)) => Some(*target),
                    _ => None,
                }
            }
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_slot_target(value, state)
            }
            _ => None,
        }
    }

    fn check_file_write(&mut self, args: &[ast::Expr], span: Span, scope: ScopeId) -> HirExpr {
        if !self.file_module {
            self.report(SemanticMessage::FileWriteRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if args.len() != 2 {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: "write".to_string(),
                    expected: 2,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let string = self.types.primitive(Primitive::String);
        let path = self.check_expr(&args[0], scope, Some(string));
        let path = self.coerce(path, string, TypeContext::Argument, args[0].span());
        let content = self.check_text_source(&args[1], scope);
        let (Some(content), false) = (content, self.types.is_error(path.ty)) else {
            return self.error_expr(span);
        };
        let boolean = self.types.primitive(Primitive::Boolean);
        HirExpr {
            kind: HirExprKind::FileWritePath {
                path: Box::new(path),
                content: Box::new(content),
            },
            ty: boolean,
            span,
        }
    }

    fn check_text_source(&mut self, argument: &ast::Expr, scope: ScopeId) -> Option<HirExpr> {
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        let string = self.types.primitive(Primitive::String);
        if self.types.is_dynamic_string(expression.ty) {
            if hir_identifier(&expression).is_none() {
                self.report(SemanticMessage::TextSourceInvalid, argument.span());
                return None;
            }
            return Some(HirExpr {
                kind: HirExprKind::DynamicStringView {
                    string: Box::new(expression),
                },
                ty: string,
                span: argument.span(),
            });
        }
        let coerced = self.coerce(expression, string, TypeContext::Argument, argument.span());
        if self.types.is_error(coerced.ty) {
            None
        } else {
            Some(coerced)
        }
    }

    fn check_string_operation(
        &mut self,
        operation: string::StringOperation,
        callee: &str,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if !self.string_module {
            self.report(SemanticMessage::StringOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let expected = match operation {
            string::StringOperation::Create => 0,
            string::StringOperation::Append => 2,
            string::StringOperation::Length | string::StringOperation::Capacity => 1,
            string::StringOperation::Reserve => 2,
            string::StringOperation::Clear | string::StringOperation::Free => 1,
            string::StringOperation::Compare => 2,
        };
        if args.len() != expected {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let dynamic = self.types.dynamic_string();
        let string_ty = self.types.primitive(Primitive::String);
        let long = self.types.primitive(Primitive::Long);
        let integer = self.types.primitive(Primitive::Integer);
        let void = self.types.primitive(Primitive::Void);
        match operation {
            string::StringOperation::Create => HirExpr {
                kind: HirExprKind::DynamicStringCreate,
                ty: dynamic,
                span,
            },
            string::StringOperation::Append => {
                let Some(target) = self.check_dynamic_string_pointer(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let text = self.check_expr(&args[1], scope, Some(string_ty));
                let text = self.coerce(text, string_ty, TypeContext::Argument, args[1].span());
                if self.types.is_error(text.ty) {
                    return self.error_expr(span);
                }
                HirExpr {
                    kind: HirExprKind::DynamicStringAppend {
                        string: Box::new(target),
                        text: Box::new(text),
                    },
                    ty: self.types.primitive(Primitive::Boolean),
                    span,
                }
            }
            string::StringOperation::Length | string::StringOperation::Capacity => {
                let Some(value) = self.check_dynamic_string_query(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let kind = if operation == string::StringOperation::Length {
                    HirExprKind::DynamicStringLength {
                        string: Box::new(value),
                    }
                } else {
                    HirExprKind::DynamicStringCapacity {
                        string: Box::new(value),
                    }
                };
                HirExpr {
                    kind,
                    ty: long,
                    span,
                }
            }
            string::StringOperation::Reserve => {
                let Some(target) = self.check_dynamic_string_pointer(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let requested = self.check_expr(&args[1], scope, Some(long));
                let requested = self.coerce(requested, long, TypeContext::Argument, args[1].span());
                if self.types.is_error(requested.ty) {
                    return self.error_expr(span);
                }
                HirExpr {
                    kind: HirExprKind::DynamicStringReserve {
                        string: Box::new(target),
                        requested: Box::new(requested),
                    },
                    ty: self.types.primitive(Primitive::Boolean),
                    span,
                }
            }
            string::StringOperation::Clear | string::StringOperation::Free => {
                let Some(target) = self.check_dynamic_string_pointer(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let kind = if operation == string::StringOperation::Clear {
                    HirExprKind::DynamicStringClear {
                        string: Box::new(target),
                    }
                } else {
                    HirExprKind::DynamicStringFree {
                        string: Box::new(target),
                    }
                };
                HirExpr {
                    kind,
                    ty: void,
                    span,
                }
            }
            string::StringOperation::Compare => {
                let Some(left) = self.check_dynamic_string_query(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let Some(right) = self.check_dynamic_string_query(&args[1], scope) else {
                    return self.error_expr(span);
                };
                HirExpr {
                    kind: HirExprKind::DynamicStringCompare {
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    ty: integer,
                    span,
                }
            }
        }
    }

    fn check_dynamic_string_pointer(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        if is_null_literal(argument) {
            self.report(
                SemanticMessage::StringOperationRequiresModule,
                argument.span(),
            );
            return None;
        }
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        let dynamic = self.types.dynamic_string();
        if self.types.pointer_target(expression.ty) != Some(dynamic) {
            self.report(
                SemanticMessage::StringQueryExpressionInvalid,
                argument.span(),
            );
            return None;
        }
        if !self.require_writable_output(&expression, argument.span()) {
            return None;
        }
        Some(expression)
    }

    fn check_dynamic_string_query(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        if !self.types.is_dynamic_string(expression.ty) || hir_identifier(&expression).is_none() {
            self.report(
                SemanticMessage::StringQueryExpressionInvalid,
                argument.span(),
            );
            return None;
        }
        Some(expression)
    }

    fn check_external_call(
        &mut self,
        symbol: SymbolId,
        callee: &str,
        signature: &FunctionSignature,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if signature.params.len() != args.len() {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: signature.params.len(),
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let mut hir_args = Vec::with_capacity(args.len());
        for (argument, expected) in args.iter().zip(signature.params.iter().copied()) {
            let value = self.check_expr(argument, scope, Some(expected));
            if self.types.is_error(value.ty) {
                return self.error_expr(span);
            }
            if value.ty != expected {
                self.report(
                    SemanticMessage::IncompatibleTypes {
                        found: self.type_name(value.ty),
                        expected: self.type_name(expected),
                        context: TypeContext::Argument,
                    },
                    argument.span(),
                );
                return self.error_expr(span);
            }
            hir_args.push(value);
        }
        HirExpr {
            kind: HirExprKind::ExternalCall {
                symbol,
                args: hir_args,
            },
            ty: signature.return_type,
            span,
        }
    }

    fn check_math_operation(
        &mut self,
        operation: math::MathOperation,
        callee: &str,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if !self.math_module {
            self.report(SemanticMessage::MathOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if args.len() != operation.argument_count() {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: operation.argument_count(),
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if operation.is_advanced() {
            return self.check_advanced_math(operation, args, span, scope);
        }
        let checked = match operation {
            math::MathOperation::Abs => {
                let value = self.check_math_numeric_argument(&args[0], scope);
                if !self.is_math_numeric(value.ty) {
                    self.report(
                        SemanticMessage::IncompatibleTypes {
                            found: self.type_name(value.ty),
                            expected: "integer, long or decimal".to_string(),
                            context: TypeContext::Argument,
                        },
                        args[0].span(),
                    );
                    return self.error_expr(span);
                }
                vec![value]
            }
            math::MathOperation::Min | math::MathOperation::Max => {
                let left = self.check_math_numeric_argument(&args[0], scope);
                if !self.is_math_numeric(left.ty) {
                    self.report(
                        SemanticMessage::IncompatibleTypes {
                            found: self.type_name(left.ty),
                            expected: "integer, long or decimal".to_string(),
                            context: TypeContext::Argument,
                        },
                        args[0].span(),
                    );
                    return self.error_expr(span);
                }
                let right = self.check_math_numeric_argument(&args[1], scope);
                if right.ty != left.ty {
                    self.report(
                        SemanticMessage::IncompatibleTypes {
                            found: self.type_name(right.ty),
                            expected: self.type_name(left.ty),
                            context: TypeContext::Argument,
                        },
                        args[1].span(),
                    );
                    return self.error_expr(span);
                }
                vec![left, right]
            }
            math::MathOperation::Pow => {
                let left = self.check_math_decimal_argument(&args[0], scope);
                let right = self.check_math_decimal_argument(&args[1], scope);
                let (Some(left), Some(right)) = (left, right) else {
                    return self.error_expr(span);
                };
                vec![left, right]
            }
            _ => {
                let Some(value) = self.check_math_decimal_argument(&args[0], scope) else {
                    return self.error_expr(span);
                };
                vec![value]
            }
        };
        let ty = if operation.is_numeric_dispatch() {
            checked[0].ty
        } else {
            self.types.primitive(Primitive::Decimal)
        };
        self.uses_math_core = true;
        if !operation.is_numeric_dispatch() || self.types.kind(ty) == Some(TypeKind::Decimal) {
            self.uses_math_decimal = true;
        }
        HirExpr {
            kind: HirExprKind::MathCall {
                operation,
                args: checked,
            },
            ty,
            span,
        }
    }

    fn check_advanced_math(
        &mut self,
        operation: math::MathOperation,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let status = self.types.math_status();
        let (value_args, expected) = match operation {
            math::MathOperation::TryAbs => {
                let value = self.check_math_numeric_argument(&args[0], scope);
                if !self.is_math_numeric(value.ty) {
                    self.report(
                        SemanticMessage::IncompatibleTypes {
                            found: self.type_name(value.ty),
                            expected: "integer, long or decimal".to_string(),
                            context: TypeContext::Argument,
                        },
                        args[0].span(),
                    );
                    return self.error_expr(span);
                }
                (vec![value.clone()], value.ty)
            }
            math::MathOperation::TryPow => {
                let left = self.check_math_decimal_argument(&args[0], scope);
                let right = self.check_math_decimal_argument(&args[1], scope);
                let (Some(left), Some(right)) = (left, right) else {
                    return self.error_expr(span);
                };
                (vec![left, right], self.types.primitive(Primitive::Decimal))
            }
            _ => {
                let Some(value) = self.check_math_decimal_argument(&args[0], scope) else {
                    return self.error_expr(span);
                };
                (vec![value], self.types.primitive(Primitive::Decimal))
            }
        };
        let output = self.check_math_output_pointer(&args[args.len() - 1], expected, scope);
        let Some(output) = output else {
            return self.error_expr(span);
        };
        let mut checked = value_args;
        checked.push(output);
        self.uses_math_core = true;
        if !matches!(operation, math::MathOperation::TryAbs)
            || self.types.kind(expected) == Some(TypeKind::Decimal)
        {
            self.uses_math_decimal = true;
        }
        HirExpr {
            kind: HirExprKind::MathTryCall {
                operation,
                args: checked,
            },
            ty: status,
            span,
        }
    }

    fn check_math_numeric_argument(&mut self, argument: &ast::Expr, scope: ScopeId) -> HirExpr {
        let value = self.check_expr(argument, scope, None);
        if self.types.is_error(value.ty) {
            return value;
        }
        if self.types.kind(value.ty) == Some(TypeKind::Double) && is_float_literal_expr(argument) {
            return self.check_expr(
                argument,
                scope,
                Some(self.types.primitive(Primitive::Decimal)),
            );
        }
        if !self.is_math_numeric(value.ty) {
            self.report(
                SemanticMessage::IncompatibleTypes {
                    found: self.type_name(value.ty),
                    expected: "integer, long or decimal".to_string(),
                    context: TypeContext::Argument,
                },
                argument.span(),
            );
            return self.error_expr(argument.span());
        }
        value
    }

    fn check_math_decimal_argument(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        let value = self.check_expr(argument, scope, None);
        if self.types.kind(value.ty) == Some(TypeKind::Decimal) {
            return Some(value);
        }
        if self.types.kind(value.ty) == Some(TypeKind::Double) && is_float_literal_expr(argument) {
            let value = self.check_expr(
                argument,
                scope,
                Some(self.types.primitive(Primitive::Decimal)),
            );
            if self.types.kind(value.ty) == Some(TypeKind::Decimal) {
                return Some(value);
            }
        }
        self.report(
            SemanticMessage::IncompatibleTypes {
                found: self.type_name(value.ty),
                expected: "decimal".to_string(),
                context: TypeContext::Argument,
            },
            argument.span(),
        );
        None
    }

    fn check_math_output_pointer(
        &mut self,
        argument: &ast::Expr,
        expected: TypeId,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        if is_null_literal(argument) {
            self.report(
                SemanticMessage::MathOutputPointerInvalid {
                    expected: self.type_name(expected),
                },
                argument.span(),
            );
            return None;
        }
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        if self.types.pointer_target(expression.ty) != Some(expected) {
            self.report(
                SemanticMessage::MathOutputPointerInvalid {
                    expected: self.type_name(expected),
                },
                argument.span(),
            );
            return None;
        }
        if !self.require_writable_output(&expression, argument.span()) {
            return None;
        }
        Some(expression)
    }

    fn is_math_numeric(&self, ty: TypeId) -> bool {
        matches!(
            self.types.kind(ty),
            Some(TypeKind::Integer | TypeKind::Long | TypeKind::Decimal)
        )
    }

    fn check_input_operation(
        &mut self,
        _operation: input::InputOperation,
        callee: &str,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if !self.input_module {
            self.report(SemanticMessage::InputOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if !self.string_module {
            self.report(SemanticMessage::StringOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if args.len() != 1 {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: 1,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if is_null_literal(&args[0]) {
            self.report(SemanticMessage::InputDestinationInvalid, args[0].span());
            return self.error_expr(span);
        }
        let Some(destination) = self.check_dynamic_string_pointer(&args[0], scope) else {
            return self.error_expr(span);
        };
        HirExpr {
            kind: HirExprKind::InputLine {
                destination: Box::new(destination),
            },
            ty: self.types.primitive(Primitive::Boolean),
            span,
        }
    }

    fn check_file_operation(
        &mut self,
        operation: file::FileOperation,
        callee: &str,
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if !self.file_module {
            self.report(SemanticMessage::FileOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let expected = match operation {
            file::FileOperation::Init => 0,
            file::FileOperation::Open => 3,
            file::FileOperation::Close => 1,
            file::FileOperation::Write => 3,
            file::FileOperation::Exists => 2,
            file::FileOperation::Size => 2,
            file::FileOperation::Read => 4,
            file::FileOperation::End => 2,
        };
        if args.len() != expected {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let string = self.types.primitive(Primitive::String);
        let long = self.types.primitive(Primitive::Long);
        let boolean = self.types.primitive(Primitive::Boolean);
        let status = self.types.file_status();
        let (kind, ty) = match operation {
            file::FileOperation::Init => (HirExprKind::FileInit, self.types.file()),
            file::FileOperation::Open => {
                let resource = self.check_file_resource_pointer(&args[0], scope);
                let path = self.check_expr(&args[1], scope, Some(string));
                let path = self.coerce(path, string, TypeContext::Argument, args[1].span());
                let mode = self.check_expr(&args[2], scope, Some(self.types.file_mode()));
                let mode = self.file_mode_value(&args[2], &mode);
                let Some(resource) = resource else {
                    return self.error_expr(span);
                };
                if self.types.is_error(path.ty) {
                    return self.error_expr(span);
                }
                let Some(mode) = mode else {
                    return self.error_expr(span);
                };
                (
                    HirExprKind::FileOpen {
                        resource: Box::new(resource),
                        path: Box::new(path),
                        mode,
                    },
                    status,
                )
            }
            file::FileOperation::Close => {
                let Some(resource) = self.check_file_resource_pointer(&args[0], scope) else {
                    return self.error_expr(span);
                };
                (
                    HirExprKind::FileClose {
                        resource: Box::new(resource),
                    },
                    status,
                )
            }
            file::FileOperation::Write => {
                let resource = self.check_file_resource_pointer(&args[0], scope);
                let content = self.check_text_source(&args[1], scope);
                let progress = self.check_file_output_pointer(&args[2], long, scope);
                let (Some(content), Some(resource), Some(progress)) = (content, resource, progress)
                else {
                    return self.error_expr(span);
                };
                (
                    HirExprKind::FileWrite {
                        resource: Box::new(resource),
                        content: Box::new(content),
                        progress: Box::new(progress),
                    },
                    status,
                )
            }
            file::FileOperation::Exists => {
                let path = self.check_expr(&args[0], scope, Some(string));
                let path = self.coerce(path, string, TypeContext::Argument, args[0].span());
                let exists = self.check_file_output_pointer(&args[1], boolean, scope);
                let Some(exists) = exists else {
                    return self.error_expr(span);
                };
                if self.types.is_error(path.ty) {
                    return self.error_expr(span);
                }
                (
                    HirExprKind::FileExists {
                        path: Box::new(path),
                        exists: Box::new(exists),
                    },
                    status,
                )
            }
            file::FileOperation::Size => {
                let resource = self.check_file_resource_pointer(&args[0], scope);
                let size = self.check_file_output_pointer(&args[1], long, scope);
                let (Some(resource), Some(size)) = (resource, size) else {
                    return self.error_expr(span);
                };
                (
                    HirExprKind::FileSize {
                        resource: Box::new(resource),
                        size: Box::new(size),
                    },
                    status,
                )
            }
            file::FileOperation::Read => {
                let resource = self.check_file_resource_pointer(&args[0], scope);
                let destination = self.check_dynamic_string_pointer(&args[1], scope);
                let requested = self.check_expr(&args[2], scope, Some(long));
                let requested = self.coerce(requested, long, TypeContext::Argument, args[2].span());
                let completed = self.check_file_output_pointer(&args[3], long, scope);
                let (Some(resource), Some(destination), Some(completed)) =
                    (resource, destination, completed)
                else {
                    return self.error_expr(span);
                };
                if self.types.is_error(requested.ty) {
                    return self.error_expr(span);
                }
                (
                    HirExprKind::FileRead {
                        resource: Box::new(resource),
                        destination: Box::new(destination),
                        requested: Box::new(requested),
                        completed: Box::new(completed),
                    },
                    status,
                )
            }
            file::FileOperation::End => {
                let resource = self.check_file_resource_pointer(&args[0], scope);
                let end = self.check_file_output_pointer(&args[1], boolean, scope);
                let (Some(resource), Some(end)) = (resource, end) else {
                    return self.error_expr(span);
                };
                (
                    HirExprKind::FileEnd {
                        resource: Box::new(resource),
                        end: Box::new(end),
                    },
                    status,
                )
            }
        };
        HirExpr { kind, ty, span }
    }

    fn check_file_read_path(&mut self, args: &[ast::Expr], span: Span, scope: ScopeId) -> HirExpr {
        if !self.file_module {
            self.report(SemanticMessage::FileOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if !self.string_module {
            self.report(SemanticMessage::StringOperationRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        if args.len() != 2 {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: "read".to_string(),
                    expected: 2,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let string = self.types.primitive(Primitive::String);
        let path = self.check_expr(&args[0], scope, Some(string));
        let path = self.coerce(path, string, TypeContext::Argument, args[0].span());
        let destination = self.check_dynamic_string_pointer(&args[1], scope);
        let Some(destination) = destination else {
            return self.error_expr(span);
        };
        if self.types.is_error(path.ty) {
            return self.error_expr(span);
        }
        HirExpr {
            kind: HirExprKind::FileReadPath {
                path: Box::new(path),
                destination: Box::new(destination),
            },
            ty: self.types.primitive(Primitive::Boolean),
            span,
        }
    }

    fn check_file_resource_pointer(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        if is_null_literal(argument) {
            self.report(
                SemanticMessage::FileOperationInvalid {
                    operation: "resource".to_string(),
                    reason: "resource pointer must not be null".to_string(),
                },
                argument.span(),
            );
            return None;
        }
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        let file = self.types.file();
        if self.types.pointer_target(expression.ty) != Some(file) {
            self.report(
                SemanticMessage::FileOperationInvalid {
                    operation: "resource".to_string(),
                    reason: "expected Pointer<File>".to_string(),
                },
                argument.span(),
            );
            return None;
        }
        if !self.require_writable_output(&expression, argument.span()) {
            return None;
        }
        Some(expression)
    }

    fn mark_writable_output_parameter(&mut self, symbol: SymbolId) {
        let (Some(function), Some(index)) = (
            self.current_function,
            self.parameter_indices.get(&symbol).copied(),
        ) else {
            return;
        };
        self.function_output_params
            .entry(function)
            .or_default()
            .insert(index);
    }

    fn require_writable_output(&mut self, expression: &HirExpr, span: Span) -> bool {
        match &expression.kind {
            HirExprKind::Parenthesized { inner } => self.require_writable_output(inner, span),
            HirExprKind::PointerAddress { operand } if hir_identifier(operand).is_some() => true,
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self
                .symbols
                .symbol(*symbol)
                .map(|symbol| symbol.kind == SymbolKind::Parameter)
                .unwrap_or(false) =>
            {
                self.mark_writable_output_parameter(*symbol);
                true
            }
            _ => {
                self.report(SemanticMessage::WritablePointerProvenanceInvalid, span);
                false
            }
        }
    }

    fn record_output_call(
        &mut self,
        callee: SymbolId,
        args: &[HirExpr],
        syntax_args: &[ast::Expr],
    ) {
        if !args
            .iter()
            .any(|argument| self.types.is_pointer(argument.ty))
        {
            return;
        }
        self.output_calls.push(OutputCallRecord {
            caller: self.current_function,
            callee,
            args: args.to_vec(),
            arg_spans: syntax_args.iter().map(|argument| argument.span()).collect(),
            source: self.current_source,
        });
    }

    fn writable_output_argument_valid(
        &self,
        expression: &HirExpr,
        caller: Option<SymbolId>,
    ) -> bool {
        match &expression.kind {
            HirExprKind::Parenthesized { inner } => {
                self.writable_output_argument_valid(inner, caller)
            }
            HirExprKind::PointerAddress { operand } => hir_identifier(operand).is_some(),
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => {
                let Some(caller) = caller else {
                    return false;
                };
                let Some(index) = self.parameter_indices.get(symbol).copied() else {
                    return false;
                };
                self.function_output_params
                    .get(&caller)
                    .map(|outputs| outputs.contains(&index))
                    .unwrap_or(false)
            }
            _ => false,
        }
    }

    fn validate_output_parameter_forwarding(&mut self) {
        loop {
            let mut changed = false;
            let calls = self.output_calls.clone();
            for call in &calls {
                let Some(outputs) = self.function_output_params.get(&call.callee).cloned() else {
                    continue;
                };
                for index in outputs {
                    let Some(argument) = call.args.get(index) else {
                        continue;
                    };
                    let parameter = forwarded_parameter_symbol(argument);
                    let (Some(caller), Some(parameter)) = (call.caller, parameter) else {
                        continue;
                    };
                    let Some(parameter_index) = self.parameter_indices.get(&parameter).copied()
                    else {
                        continue;
                    };
                    if self
                        .function_output_params
                        .entry(caller)
                        .or_default()
                        .insert(parameter_index)
                    {
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let calls = self.output_calls.clone();
        for call in &calls {
            let Some(outputs) = self.function_output_params.get(&call.callee).cloned() else {
                continue;
            };
            for index in outputs {
                let Some(argument) = call.args.get(index) else {
                    continue;
                };
                if self.writable_output_argument_valid(argument, call.caller) {
                    continue;
                }
                let span = call.arg_spans.get(index).copied().unwrap_or(argument.span);
                self.current_source = call.source;
                self.report(SemanticMessage::WritablePointerProvenanceInvalid, span);
            }
        }
    }

    fn check_file_output_pointer(
        &mut self,
        argument: &ast::Expr,
        expected: TypeId,
        scope: ScopeId,
    ) -> Option<HirExpr> {
        if is_null_literal(argument) {
            self.report(
                SemanticMessage::FileOutputPointerInvalid {
                    expected: self.type_name(expected),
                },
                argument.span(),
            );
            return None;
        }
        let expression = self.check_expr(argument, scope, None);
        if self.types.is_error(expression.ty) {
            return None;
        }
        if self.types.pointer_target(expression.ty) != Some(expected) {
            self.report(
                SemanticMessage::FileOutputPointerInvalid {
                    expected: self.type_name(expected),
                },
                argument.span(),
            );
            return None;
        }
        if !self.require_writable_output(&expression, argument.span()) {
            return None;
        }
        Some(expression)
    }

    fn file_mode_value(
        &mut self,
        argument: &ast::Expr,
        expression: &HirExpr,
    ) -> Option<file::FileMode> {
        if self.types.is_error(expression.ty) {
            return None;
        }
        match expression.kind {
            HirExprKind::FileModeConstant { mode } => Some(mode),
            _ => {
                self.report(SemanticMessage::FileModeInvalid, argument.span());
                None
            }
        }
    }

    fn check_collection_call(
        &mut self,
        operation: collection::CollectionOperation,
        type_arguments: &[ast::TypeRef],
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        if !self.collection_module {
            self.report(SemanticMessage::DynamicArrayRequiresModule, span);
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        match operation {
            collection::CollectionOperation::Create => {
                let element = if type_arguments.len() == 1 {
                    self.lower_type(&type_arguments[0])
                } else {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::CreateSignature,
                        },
                        span,
                    );
                    self.types.error()
                };
                if args.len() != 1 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::CreateSignature,
                        },
                        span,
                    );
                    for argument in args {
                        let _ = self.check_expr(argument, scope, None);
                    }
                    return self.error_expr(span);
                }
                let long = self.types.primitive(Primitive::Long);
                let capacity = self.check_expr(&args[0], scope, Some(long));
                let capacity = self.coerce(capacity, long, TypeContext::Argument, args[0].span());
                if !self.types.is_error(capacity.ty)
                    && !matches!(self.const_value(&capacity), Some(ConstValue::Int(0)))
                {
                    self.report(SemanticMessage::DynamicArrayNonZeroCapacity, args[0].span());
                    return self.error_expr(span);
                }
                if self.types.is_error(element) || self.types.is_error(capacity.ty) {
                    return self.error_expr(span);
                }
                if !self.collection_element_supported(element) {
                    self.report(
                        SemanticMessage::UnsupportedDynamicArrayElement {
                            found: self.type_name(element),
                        },
                        type_arguments[0].span,
                    );
                    return self.error_expr(span);
                }
                let array = self.types.dynamic_array(element);
                HirExpr {
                    kind: HirExprKind::DynamicArrayCreate {
                        element_ty: element,
                        capacity: Box::new(capacity),
                    },
                    ty: array,
                    span,
                }
            }
            collection::CollectionOperation::Append => {
                if args.len() != 2 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::AppendSignature,
                        },
                        span,
                    );
                    for argument in args {
                        let _ = self.check_expr(argument, scope, None);
                    }
                    return self.error_expr(span);
                }
                let Some((array, element)) =
                    self.check_mutable_descriptor_argument(&args[0], scope)
                else {
                    let _ = self.check_expr(&args[1], scope, None);
                    return self.error_expr(span);
                };
                let value = self.check_expr(&args[1], scope, Some(element));
                let value = self.coerce(value, element, TypeContext::Argument, args[1].span());
                if self.types.is_error(value.ty) {
                    return self.error_expr(span);
                }
                let boolean = self.types.primitive(Primitive::Boolean);
                HirExpr {
                    kind: HirExprKind::DynamicArrayAppend {
                        array: Box::new(array),
                        value: Box::new(value),
                        element_ty: element,
                    },
                    ty: boolean,
                    span,
                }
            }
            collection::CollectionOperation::Length | collection::CollectionOperation::Capacity => {
                if args.len() != 1 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::QuerySignature,
                        },
                        span,
                    );
                    for argument in args {
                        let _ = self.check_expr(argument, scope, None);
                    }
                    return self.error_expr(span);
                }
                let Some((array, _)) = self.check_descriptor_argument(&args[0], scope) else {
                    return self.error_expr(span);
                };
                let long = self.types.primitive(Primitive::Long);
                let kind = if operation == collection::CollectionOperation::Length {
                    HirExprKind::DynamicArrayLength {
                        array: Box::new(array),
                    }
                } else {
                    HirExprKind::DynamicArrayCapacity {
                        array: Box::new(array),
                    }
                };
                HirExpr {
                    kind,
                    ty: long,
                    span,
                }
            }
            collection::CollectionOperation::Resize => {
                if args.len() != 3 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::ResizeSignature,
                        },
                        span,
                    );
                    for argument in args {
                        let _ = self.check_expr(argument, scope, None);
                    }
                    return self.error_expr(span);
                }
                let Some((array, element)) =
                    self.check_mutable_descriptor_argument(&args[0], scope)
                else {
                    let _ = self.check_expr(&args[1], scope, None);
                    let _ = self.check_expr(&args[2], scope, None);
                    return self.error_expr(span);
                };
                let long = self.types.primitive(Primitive::Long);
                let length = self.check_expr(&args[1], scope, Some(long));
                let length = self.coerce(length, long, TypeContext::Argument, args[1].span());
                if let Some(ConstValue::Int(value)) = self.const_value(&length) {
                    if value < 0 {
                        self.report(
                            SemanticMessage::InvalidCollectionOperation {
                                problem: CollectionProblem::InvalidLength,
                            },
                            args[1].span(),
                        );
                        return self.error_expr(span);
                    }
                }
                let fill = self.check_expr(&args[2], scope, Some(element));
                let fill = self.coerce(fill, element, TypeContext::Argument, args[2].span());
                if self.types.is_error(length.ty) || self.types.is_error(fill.ty) {
                    return self.error_expr(span);
                }
                let boolean = self.types.primitive(Primitive::Boolean);
                HirExpr {
                    kind: HirExprKind::DynamicArrayResize {
                        array: Box::new(array),
                        length: Box::new(length),
                        fill: Box::new(fill),
                        element_ty: element,
                    },
                    ty: boolean,
                    span,
                }
            }
            collection::CollectionOperation::Free => {
                if args.len() != 1 {
                    self.report(
                        SemanticMessage::InvalidCollectionOperation {
                            problem: CollectionProblem::FreeSignature,
                        },
                        span,
                    );
                    for argument in args {
                        let _ = self.check_expr(argument, scope, None);
                    }
                    return self.error_expr(span);
                }
                let Some((array, element)) =
                    self.check_mutable_descriptor_argument(&args[0], scope)
                else {
                    return self.error_expr(span);
                };
                let void = self.types.primitive(Primitive::Void);
                HirExpr {
                    kind: HirExprKind::DynamicArrayFree {
                        array: Box::new(array),
                        element_ty: element,
                    },
                    ty: void,
                    span,
                }
            }
        }
    }

    fn check_mutable_descriptor_argument(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<(HirExpr, TypeId)> {
        if let ast::Expr::PointerAddress {
            operand,
            span: pointer_span,
        } = argument
        {
            let operand = self.check_expr(operand, scope, None);
            if self.types.is_error(operand.ty) {
                return None;
            }
            let Some(element) = self.types.dynamic_array_element(operand.ty) else {
                self.report(
                    SemanticMessage::InvalidCollectionOperation {
                        problem: CollectionProblem::MutableAccess,
                    },
                    argument.span(),
                );
                return None;
            };
            if !matches!(operand.kind, HirExprKind::Identifier { .. }) {
                self.report(
                    SemanticMessage::InvalidCollectionOperation {
                        problem: CollectionProblem::DescriptorExpression,
                    },
                    operand.span,
                );
                return None;
            }
            let pointer = self.types.pointer(operand.ty);
            return Some((
                HirExpr {
                    kind: HirExprKind::PointerAddress {
                        operand: Box::new(operand),
                    },
                    ty: pointer,
                    span: *pointer_span,
                },
                element,
            ));
        }
        let pointer = self.check_expr(argument, scope, None);
        if self.types.is_error(pointer.ty) {
            return None;
        }
        let Some(element) = self
            .types
            .pointer_target(pointer.ty)
            .and_then(|target| self.types.dynamic_array_element(target))
        else {
            self.report(
                SemanticMessage::InvalidCollectionOperation {
                    problem: CollectionProblem::MutableAccess,
                },
                argument.span(),
            );
            return None;
        };
        if !matches!(
            pointer.kind,
            HirExprKind::Identifier { .. } | HirExprKind::PointerValue { .. }
        ) {
            self.report(
                SemanticMessage::InvalidCollectionOperation {
                    problem: CollectionProblem::DescriptorExpression,
                },
                pointer.span,
            );
            return None;
        }
        Some((pointer, element))
    }

    fn check_descriptor_argument(
        &mut self,
        argument: &ast::Expr,
        scope: ScopeId,
    ) -> Option<(HirExpr, TypeId)> {
        let descriptor = self.check_expr(argument, scope, None);
        if self.types.is_error(descriptor.ty) {
            return None;
        }
        let Some(element) = self.types.dynamic_array_element(descriptor.ty) else {
            self.report(
                SemanticMessage::InvalidCollectionOperation {
                    problem: CollectionProblem::DescriptorExpression,
                },
                argument.span(),
            );
            return None;
        };
        if !matches!(
            descriptor.kind,
            HirExprKind::Identifier { .. } | HirExprKind::PointerValue { .. }
        ) {
            self.report(
                SemanticMessage::InvalidCollectionOperation {
                    problem: CollectionProblem::DescriptorExpression,
                },
                descriptor.span,
            );
            return None;
        }
        Some((descriptor, element))
    }

    fn check_memory_call(
        &mut self,
        kind: SymbolKind,
        callee: &str,
        type_arguments: &[ast::TypeRef],
        args: &[ast::Expr],
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let expected_type_arguments = match kind {
            SymbolKind::MemoryAllocate | SymbolKind::MemoryReallocate => 1,
            _ => 0,
        };
        if type_arguments.len() != expected_type_arguments {
            self.report(
                SemanticMessage::TypedCallArity {
                    function: callee.to_string(),
                    expected: expected_type_arguments,
                    found: type_arguments.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }
        let expected_arguments = match kind {
            SymbolKind::MemoryAllocate => 1,
            SymbolKind::MemoryReallocate => 2,
            SymbolKind::MemoryFree => 1,
            SymbolKind::MemorySize => 1,
            SymbolKind::MemoryCopy | SymbolKind::MemoryMove => 5,
            SymbolKind::MemoryFill => 4,
            _ => 0,
        };
        if args.len() != expected_arguments {
            self.report(
                SemanticMessage::IncorrectArgumentCount {
                    function: callee.to_string(),
                    expected: expected_arguments,
                    found: args.len(),
                },
                span,
            );
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        }

        if matches!(kind, SymbolKind::MemoryFree) {
            let pointer = self.check_release_pointer(&args[0], None, scope);
            self.weaken_all_pointer_nullness();
            return HirExpr {
                kind: HirExprKind::MemoryFree {
                    pointer: Box::new(pointer),
                },
                ty: self.types.primitive(Primitive::Void),
                span,
            };
        }

        if matches!(kind, SymbolKind::MemorySize) {
            if is_null_literal(&args[0]) {
                self.report(
                    SemanticMessage::InvalidMemoryOperation {
                        problem: MemoryProblem::NullQuery,
                    },
                    args[0].span(),
                );
                return self.error_expr(span);
            }
            let pointer = self.check_expr(&args[0], scope, None);
            if self.types.is_error(pointer.ty) {
                return self.error_expr(span);
            }
            let Some(element_ty) = self.types.pointer_target(pointer.ty) else {
                self.report(
                    SemanticMessage::InvalidMemoryOperation {
                        problem: MemoryProblem::SizeRequiresTypedPointer,
                    },
                    args[0].span(),
                );
                return self.error_expr(span);
            };
            if !self.memory_allocation_element_supported(element_ty) {
                self.report(
                    SemanticMessage::UnsupportedAllocationType {
                        found: self.type_name(element_ty),
                    },
                    args[0].span(),
                );
                return self.error_expr(span);
            }
            let long = self.types.primitive(Primitive::Long);
            return HirExpr {
                kind: HirExprKind::MemorySize {
                    element_ty,
                    pointer: Box::new(pointer),
                },
                ty: long,
                span,
            };
        }

        if matches!(
            kind,
            SymbolKind::MemoryCopy | SymbolKind::MemoryMove | SymbolKind::MemoryFill
        ) {
            let destination = self.check_memory_pointer(&args[0], scope);
            let Some(destination_ty) = destination
                .as_ref()
                .and_then(|pointer| self.types.pointer_target(pointer.ty))
            else {
                for argument in &args[1..] {
                    let _ = self.check_expr(argument, scope, None);
                }
                return self.error_expr(span);
            };
            if matches!(kind, SymbolKind::MemoryFill) {
                let (offset, count) = self.check_memory_range(&args[1], &args[2], scope);
                let value = self.check_expr(&args[3], scope, Some(destination_ty));
                let value =
                    self.coerce(value, destination_ty, TypeContext::Argument, args[3].span());
                if self.types.is_error(offset.ty)
                    || self.types.is_error(count.ty)
                    || self.types.is_error(value.ty)
                {
                    return self.error_expr(span);
                }
                if !self.memory_copy_element_supported(destination_ty) {
                    self.report(
                        SemanticMessage::InvalidMemoryOperation {
                            problem: MemoryProblem::UnsupportedElement,
                        },
                        span,
                    );
                    return self.error_expr(span);
                }
                return HirExpr {
                    kind: HirExprKind::MemoryFill {
                        element_ty: destination_ty,
                        destination: Box::new(destination.expect("destination pointer")),
                        offset: Box::new(offset),
                        count: Box::new(count),
                        value: Box::new(value),
                    },
                    ty: self.types.primitive(Primitive::Void),
                    span,
                };
            }
            let destination_offset = self.check_memory_range_expression(&args[1], scope);
            let source = self.check_memory_pointer(&args[2], scope);
            let source_offset = self.check_memory_range_expression(&args[3], scope);
            let count = self.check_memory_range_expression(&args[4], scope);
            let Some(source_ty) = source
                .as_ref()
                .and_then(|pointer| self.types.pointer_target(pointer.ty))
            else {
                return self.error_expr(span);
            };
            if source_ty != destination_ty {
                self.report(
                    SemanticMessage::InvalidMemoryOperation {
                        problem: MemoryProblem::PointerMismatch,
                    },
                    span,
                );
                return self.error_expr(span);
            }
            if !self.memory_copy_element_supported(destination_ty) {
                self.report(
                    SemanticMessage::InvalidMemoryOperation {
                        problem: MemoryProblem::UnsupportedElement,
                    },
                    span,
                );
                return self.error_expr(span);
            }
            if self.types.is_error(destination_offset.ty)
                || self.types.is_error(source_offset.ty)
                || self.types.is_error(count.ty)
            {
                return self.error_expr(span);
            }
            let kind = if matches!(kind, SymbolKind::MemoryCopy) {
                HirExprKind::MemoryCopy {
                    element_ty: destination_ty,
                    destination: Box::new(destination.expect("destination pointer")),
                    destination_offset: Box::new(destination_offset),
                    source: Box::new(source.expect("source pointer")),
                    source_offset: Box::new(source_offset),
                    count: Box::new(count),
                }
            } else {
                HirExprKind::MemoryMove {
                    element_ty: destination_ty,
                    destination: Box::new(destination.expect("destination pointer")),
                    destination_offset: Box::new(destination_offset),
                    source: Box::new(source.expect("source pointer")),
                    source_offset: Box::new(source_offset),
                    count: Box::new(count),
                }
            };
            return HirExpr {
                kind,
                ty: self.types.primitive(Primitive::Void),
                span,
            };
        }

        let Some(element_ty) = self.check_allocation_type(&type_arguments[0]) else {
            for argument in args {
                let _ = self.check_expr(argument, scope, None);
            }
            return self.error_expr(span);
        };
        let pointer_ty = self.types.pointer(element_ty);
        if matches!(kind, SymbolKind::MemoryAllocate) {
            let count = self.check_allocation_count(&args[0], scope);
            self.weaken_all_pointer_nullness();
            return HirExpr {
                kind: HirExprKind::MemoryAllocate {
                    element_ty,
                    count: Box::new(count),
                },
                ty: pointer_ty,
                span,
            };
        }

        let pointer = self.check_release_pointer(&args[0], Some(pointer_ty), scope);
        let count = self.check_allocation_count(&args[1], scope);
        self.weaken_all_pointer_nullness();
        HirExpr {
            kind: HirExprKind::MemoryReallocate {
                element_ty,
                pointer: Box::new(pointer),
                count: Box::new(count),
            },
            ty: pointer_ty,
            span,
        }
    }

    fn memory_allocation_element_supported(&self, ty: TypeId) -> bool {
        !self.types.is_void(ty)
            && !self.types.is_pointer(ty)
            && !self.types.is_array(ty)
            && !self.types.contains_dynamic_array(ty)
            && !self.types.contains_file_reference(ty)
            && !self.types.contains_dynamic_string_reference(ty)
            && self
                .types
                .native_layout(ty)
                .map(|layout| layout.size > 0)
                .unwrap_or(false)
    }

    fn memory_copy_element_supported(&self, ty: TypeId) -> bool {
        self.memory_allocation_element_supported(ty) && !self.types.contains_pointer(ty)
    }

    fn check_memory_pointer(&mut self, argument: &ast::Expr, scope: ScopeId) -> Option<HirExpr> {
        let pointer = self.check_expr(argument, scope, None);
        if self.types.is_error(pointer.ty) {
            return None;
        }
        if !self.types.is_pointer(pointer.ty) {
            self.report(
                SemanticMessage::InvalidMemoryOperation {
                    problem: MemoryProblem::PointerRequired,
                },
                argument.span(),
            );
            return None;
        }
        Some(pointer)
    }

    fn check_memory_range_expression(&mut self, argument: &ast::Expr, scope: ScopeId) -> HirExpr {
        let long = self.types.primitive(Primitive::Long);
        let checked = self.check_expr(argument, scope, Some(long));
        let checked = self.coerce(checked, long, TypeContext::Argument, argument.span());
        if let Some(ConstValue::Int(value)) = self.const_value(&checked) {
            if value < 0 {
                self.report(
                    SemanticMessage::InvalidMemoryOperation {
                        problem: MemoryProblem::NegativeRange,
                    },
                    argument.span(),
                );
            }
        }
        checked
    }

    fn check_memory_range(
        &mut self,
        offset: &ast::Expr,
        count: &ast::Expr,
        scope: ScopeId,
    ) -> (HirExpr, HirExpr) {
        let offset = self.check_memory_range_expression(offset, scope);
        let count = self.check_memory_range_expression(count, scope);
        (offset, count)
    }

    fn check_allocation_type(&mut self, ty: &ast::TypeRef) -> Option<TypeId> {
        let lowered = self.lower_type(ty);
        if self.types.is_error(lowered) {
            return None;
        }
        if self.types.contains_dynamic_array(lowered) {
            self.report(SemanticMessage::DynamicArrayDescriptorPosition, ty.span);
            return None;
        }
        if self.types.is_void(lowered)
            || self.types.is_pointer(lowered)
            || self.types.is_array(lowered)
        {
            self.report(
                SemanticMessage::UnsupportedAllocationType {
                    found: self.type_name(lowered),
                },
                ty.span,
            );
            return None;
        }
        let supported = self
            .types
            .native_layout(lowered)
            .map(|layout| layout.size > 0)
            .unwrap_or(false);
        if !supported {
            self.report(
                SemanticMessage::UnsupportedAllocationType {
                    found: self.type_name(lowered),
                },
                ty.span,
            );
            return None;
        }
        Some(lowered)
    }

    fn check_allocation_count(&mut self, argument: &ast::Expr, scope: ScopeId) -> HirExpr {
        let count = self.check_expr(argument, scope, None);
        if !self.types.is_error(count.ty) && !self.types.is_integer(count.ty) {
            self.report(
                SemanticMessage::InvalidAllocationCount {
                    found: self.type_name(count.ty),
                },
                count.span,
            );
            return self.error_expr(count.span);
        }
        if let Some(ConstValue::Int(value)) = self.const_value(&count) {
            if value < 0 {
                self.report(
                    SemanticMessage::InvalidAllocationCount {
                        found: value.to_string(),
                    },
                    count.span,
                );
                return self.error_expr(count.span);
            }
        }
        count
    }

    fn check_release_pointer(
        &mut self,
        argument: &ast::Expr,
        expected: Option<TypeId>,
        scope: ScopeId,
    ) -> HirExpr {
        if matches!(argument, ast::Expr::NullLiteral { .. }) {
            let ty = expected.unwrap_or_else(|| {
                let byte = self.types.primitive(Primitive::Byte);
                self.types.pointer(byte)
            });
            return HirExpr {
                kind: HirExprKind::Null,
                ty,
                span: argument.span(),
            };
        }
        let pointer = self.check_expr(argument, scope, expected);
        let pointer = if let Some(expected) = expected {
            self.coerce(pointer, expected, TypeContext::Argument, argument.span())
        } else {
            pointer
        };
        if self.types.is_error(pointer.ty) {
            return self.error_expr(pointer.span);
        }
        if !self.types.is_pointer(pointer.ty) {
            self.report(SemanticMessage::InvalidMemoryRelease, pointer.span);
            return self.error_expr(pointer.span);
        }
        if matches!(
            self.pointer_origin_of(&pointer),
            PointerOrigin::Local(_) | PointerOrigin::MayLocal
        ) {
            self.report(SemanticMessage::InvalidMemoryRelease, pointer.span);
            return self.error_expr(pointer.span);
        }
        pointer
    }

    fn check_conversion(
        &mut self,
        ty: &ast::TypeRef,
        value: &ast::Expr,
        span: Span,
        scope: ScopeId,
    ) -> HirExpr {
        let target = self.lower_type(ty);
        if self.types.is_void(target) {
            let value = self.check_expr(value, scope, None);
            let found = self.type_name(value.ty);
            let expected = self.type_name(target);
            self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            return self.error_expr(span);
        }
        if let Some(inner) = self.types.pointer_target(target) {
            if self.types.is_void(inner) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerToVoid,
                    },
                    ty.span,
                );
                return self.error_expr(span);
            }
        }
        let literal_source = is_context_literal(value);
        let before = self.diagnostics.len();
        let value = self.check_expr(
            value,
            scope,
            if literal_source && self.types.is_numeric(target) {
                Some(target)
            } else {
                None
            },
        );
        if self.types.is_error(value.ty) {
            if literal_source && self.types.is_numeric(target) {
                // Literal typing is performed in the conversion target context
                // so that boundaries such as `convert<long>(-2^63)` work. If the
                // literal cannot be represented, report the stable conversion
                // diagnostic rather than a duplicate/incorrect literal error.
                self.diagnostics.truncate(before);
                let found = self.type_name(self.types.primitive(Primitive::Integer));
                let expected = self.type_name(target);
                self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            }
            return self.error_expr(span);
        }
        let from = value.ty;
        if !self.explicit_conversion_allowed(from, target) {
            if self.types.is_pointer(from) || self.types.is_pointer(target) {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::PointerConversion,
                    },
                    span,
                );
            } else {
                let found = self.type_name(from);
                let expected = self.type_name(target);
                self.report(SemanticMessage::InvalidConversion { found, expected }, span);
            }
            return self.error_expr(span);
        }
        if let Some(constant) = self.const_value(&value) {
            if self.convert_const(constant, target).is_none() {
                if self.types.kind(target) == Some(TypeKind::Character) {
                    self.report(SemanticMessage::InvalidCharacter, span);
                } else {
                    let found = self.type_name(from);
                    let expected = self.type_name(target);
                    self.report(SemanticMessage::InvalidConversion { found, expected }, span);
                }
                return self.error_expr(span);
            }
        }
        HirExpr {
            kind: HirExprKind::Convert {
                value: Box::new(value),
                explicit: true,
                from,
            },
            ty: target,
            span,
        }
    }

    fn check_address(
        &mut self,
        operand: &ast::Expr,
        span: Span,
        scope: ScopeId,
        expected: Option<TypeId>,
    ) -> HirExpr {
        if !ast_is_lvalue(operand) {
            let _ = self.check_expr(operand, scope, None);
            self.report(
                SemanticMessage::InvalidPointerOperation {
                    problem: PointerProblem::AddressOfTemporary,
                },
                operand.span(),
            );
            return self.error_expr(span);
        }
        let operand = self.check_expr(operand, scope, None);
        if self.types.is_error(operand.ty) {
            return self.error_expr(span);
        }
        if matches!(
            operand.kind,
            HirExprKind::FileModeConstant { .. } | HirExprKind::FileStatusConstant { .. }
        ) {
            self.report(
                SemanticMessage::FileConstantReadOnly {
                    name: "file constant".to_string(),
                },
                span,
            );
            return self.error_expr(span);
        }
        if let Some(symbol) = self.lvalue_root_symbol(&operand) {
            if self.types.is_pointer(operand.ty)
                && self
                    .symbols
                    .symbol(symbol)
                    .map(|symbol| symbol.kind == SymbolKind::Parameter)
                    .unwrap_or(false)
            {
                self.current_parameter_addresses.insert(symbol);
            }
            if self
                .symbols
                .symbol(symbol)
                .map(|symbol| symbol.kind == SymbolKind::LoopCounter)
                .unwrap_or(false)
            {
                let name = self
                    .symbols
                    .symbol(symbol)
                    .map(|symbol| symbol.name.clone())
                    .unwrap_or_default();
                self.report(SemanticMessage::LoopCounterAddress { name }, span);
                return self.error_expr(span);
            }
        }
        if expression_contains_dynamic_array_index(&operand) {
            self.report(SemanticMessage::DynamicArrayPointerMisuse, span);
            return self.error_expr(span);
        }
        if self.types.contains_dynamic_array(operand.ty) {
            let pointer = self.types.pointer(operand.ty);
            if expected == Some(pointer) {
                return HirExpr {
                    kind: HirExprKind::PointerAddress {
                        operand: Box::new(operand),
                    },
                    ty: pointer,
                    span,
                };
            }
            self.report(SemanticMessage::DynamicArrayPointerMisuse, span);
            return self.error_expr(span);
        }
        let pointer = self.types.pointer(operand.ty);
        HirExpr {
            kind: HirExprKind::PointerAddress {
                operand: Box::new(operand),
            },
            ty: pointer,
            span,
        }
    }

    fn check_deref(&mut self, operand: &ast::Expr, span: Span, scope: ScopeId) -> HirExpr {
        let operand = self.check_expr(operand, scope, None);
        if self.types.is_error(operand.ty) {
            return self.error_expr(span);
        }
        match self.types.pointer_target(operand.ty) {
            Some(ty) => {
                if self.suppress_nullness == 0 && self.nullness_of_hir(&operand) == Nullness::Null {
                    self.report(SemanticMessage::NullDereference, operand.span);
                    return self.error_expr(span);
                }
                HirExpr {
                    kind: HirExprKind::PointerValue {
                        operand: Box::new(operand),
                    },
                    ty,
                    span,
                }
            }
            None => {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::DereferenceNonPointer,
                    },
                    span,
                );
                self.error_expr(span)
            }
        }
    }

    // --- Type helpers ------------------------------------------------------

    fn check_null_literal(&mut self, span: Span, expected: Option<TypeId>) -> HirExpr {
        if let Some(expected) = expected {
            if self.types.is_pointer(expected) {
                return HirExpr {
                    kind: HirExprKind::Null,
                    ty: expected,
                    span,
                };
            }
            if self.types.is_error(expected) {
                return self.error_expr(span);
            }
            self.report(
                SemanticMessage::NullRequiresPointerContext {
                    found: Some(self.type_name(expected)),
                },
                span,
            );
            return self.error_expr(span);
        }
        self.report(
            SemanticMessage::NullRequiresPointerContext { found: None },
            span,
        );
        self.error_expr(span)
    }

    fn error_expr(&self, span: Span) -> HirExpr {
        HirExpr {
            kind: HirExprKind::Error,
            ty: self.types.error(),
            span,
        }
    }

    fn lvalue_root_symbol(&self, expression: &HirExpr) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => Some(*symbol),
            HirExprKind::Index { base, .. }
            | HirExprKind::HeapIndex { base, .. }
            | HirExprKind::Member { base, .. } => self.lvalue_root_symbol(base),
            HirExprKind::PointerValue { operand } => self.pointer_pointee_symbol(operand),
            HirExprKind::Parenthesized { inner } => self.lvalue_root_symbol(inner),
            _ => None,
        }
    }

    fn lvalue_root_symbol_in(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => Some(*symbol),
            HirExprKind::Index { base, .. }
            | HirExprKind::HeapIndex { base, .. }
            | HirExprKind::Member { base, .. } => self.lvalue_root_symbol_in(base, state),
            HirExprKind::PointerValue { operand } => self.pointer_pointee_in(operand, state),
            HirExprKind::Parenthesized { inner } => self.lvalue_root_symbol_in(inner, state),
            _ => None,
        }
    }

    fn nullness_of_hir(&self, expression: &HirExpr) -> Nullness {
        match &expression.kind {
            HirExprKind::Null => Nullness::Null,
            HirExprKind::PointerAddress { .. } => Nullness::NonNull,
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self.types.is_pointer(expression.ty) => self
                .pointer_nullness
                .get(symbol)
                .copied()
                .unwrap_or(Nullness::Uncertain),
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.nullness_of_hir(value)
            }
            _ => Nullness::Uncertain,
        }
    }

    /// Whether an assignment target is automatic storage in the current
    /// function. Storing a local address into automatic local storage is safe
    /// until the aggregate is returned; caller/heap storage may outlive it.
    fn assignment_target_is_local(&self, target: &HirAssignTarget) -> bool {
        match target {
            HirAssignTarget::Variable { .. } => true,
            HirAssignTarget::PointerValue { operand, .. } => {
                match self.pointer_origin_of(operand) {
                    PointerOrigin::Local(symbol) => self
                        .symbols
                        .symbol(symbol)
                        .map(|symbol| {
                            matches!(symbol.kind, SymbolKind::Variable | SymbolKind::Parameter)
                        })
                        .unwrap_or(false),
                    _ => false,
                }
            }
            HirAssignTarget::Expression { expression, .. } => self.lvalue_is_automatic(expression),
        }
    }

    fn lvalue_is_automatic(&self, expression: &HirExpr) -> bool {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => self
                .symbols
                .symbol(*symbol)
                .map(|symbol| {
                    matches!(
                        symbol.kind,
                        SymbolKind::Variable | SymbolKind::Parameter | SymbolKind::LoopCounter
                    )
                })
                .unwrap_or(false),
            HirExprKind::Member { base, .. } | HirExprKind::Index { base, .. } => {
                self.lvalue_is_automatic(base)
            }
            HirExprKind::PointerValue { operand } => match self.pointer_origin_of(operand) {
                PointerOrigin::Local(symbol) => self
                    .symbols
                    .symbol(symbol)
                    .map(|symbol| {
                        matches!(symbol.kind, SymbolKind::Variable | SymbolKind::Parameter)
                    })
                    .unwrap_or(false),
                _ => false,
            },
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.lvalue_is_automatic(value)
            }
            _ => false,
        }
    }

    fn lvalue_is_automatic_in(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> bool {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => self
                .symbols
                .symbol(*symbol)
                .map(|symbol| {
                    matches!(
                        symbol.kind,
                        SymbolKind::Variable | SymbolKind::Parameter | SymbolKind::LoopCounter
                    )
                })
                .unwrap_or(false),
            HirExprKind::Member { base, .. } | HirExprKind::Index { base, .. } => {
                self.lvalue_is_automatic_in(base, state)
            }
            HirExprKind::PointerValue { operand } => match self.pointer_origin_in(operand, state) {
                PointerOrigin::Local(symbol) => self
                    .symbols
                    .symbol(symbol)
                    .map(|symbol| {
                        matches!(symbol.kind, SymbolKind::Variable | SymbolKind::Parameter)
                    })
                    .unwrap_or(false),
                _ => false,
            },
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.lvalue_is_automatic_in(value, state)
            }
            _ => false,
        }
    }

    /// Root variable/pointer symbol for an lvalue path, including heap-backed
    /// aggregates reached through `PointerValue`.
    fn pointer_root_symbol(&self, expression: &HirExpr) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => match self.pointer_origin_of(expression) {
                PointerOrigin::Local(target) => Some(target),
                _ => Some(*symbol),
            },
            HirExprKind::Member { base, .. }
            | HirExprKind::Index { base, .. }
            | HirExprKind::HeapIndex { base, .. } => self.pointer_root_symbol(base),
            HirExprKind::PointerValue { operand } => match self.pointer_origin_of(operand) {
                PointerOrigin::Local(symbol) => Some(symbol),
                _ => self
                    .pointer_symbol_of(operand)
                    .or_else(|| self.lvalue_root_symbol(operand)),
            },
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_root_symbol(value)
            }
            _ => None,
        }
    }

    fn pointer_symbol_of(&self, expression: &HirExpr) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self.types.is_pointer(expression.ty) => Some(*symbol),
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_symbol_of(value)
            }
            _ => None,
        }
    }

    /// Apply the nullness facts established when `expression` evaluates to
    /// `truth`. The analysis is deliberately local: it recognizes pointer/null
    /// comparisons and short-circuit combinations, and never guesses beyond
    /// facts that are actually guaranteed on that path.
    fn apply_condition_refinements(&mut self, expression: &HirExpr, truth: bool) {
        match &expression.kind {
            HirExprKind::Binary { op, left, right }
                if matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual) =>
            {
                let symbol = match (&left.kind, &right.kind) {
                    (HirExprKind::Null, _) => self.pointer_symbol_of(right),
                    (_, HirExprKind::Null) => self.pointer_symbol_of(left),
                    _ => None,
                };
                let Some(symbol) = symbol else {
                    return;
                };
                let is_null = if truth {
                    *op == ast::BinaryOp::Equal
                } else {
                    *op == ast::BinaryOp::NotEqual
                };
                self.pointer_nullness.insert(
                    symbol,
                    if is_null {
                        Nullness::Null
                    } else {
                        Nullness::NonNull
                    },
                );
            }
            HirExprKind::Binary {
                op: ast::BinaryOp::LogicalAnd,
                left,
                right,
            } if truth => {
                self.apply_condition_refinements(left, true);
                self.apply_condition_refinements(right, true);
            }
            HirExprKind::Binary {
                op: ast::BinaryOp::LogicalOr,
                left,
                right,
            } if !truth => {
                self.apply_condition_refinements(left, false);
                self.apply_condition_refinements(right, false);
            }
            HirExprKind::Unary {
                op: ast::UnaryOp::Not,
                operand,
            } => self.apply_condition_refinements(operand, !truth),
            HirExprKind::Parenthesized { inner } => {
                self.apply_condition_refinements(inner, truth);
            }
            _ => {}
        }
    }

    fn condition_contradicts(&self, expression: &HirExpr, truth: bool) -> bool {
        match &expression.kind {
            HirExprKind::Binary { op, left, right }
                if matches!(op, ast::BinaryOp::Equal | ast::BinaryOp::NotEqual) =>
            {
                let symbol = match (&left.kind, &right.kind) {
                    (HirExprKind::Null, _) => self.pointer_symbol_of(right),
                    (_, HirExprKind::Null) => self.pointer_symbol_of(left),
                    _ => None,
                };
                let Some(symbol) = symbol else {
                    return false;
                };
                let is_null = if truth {
                    *op == ast::BinaryOp::Equal
                } else {
                    *op == ast::BinaryOp::NotEqual
                };
                match self.pointer_nullness.get(&symbol).copied() {
                    Some(Nullness::Null) => !is_null,
                    Some(Nullness::NonNull) => is_null,
                    _ => false,
                }
            }
            HirExprKind::Binary {
                op: ast::BinaryOp::LogicalAnd,
                left,
                right,
            } if truth => {
                self.condition_contradicts(left, true) || self.condition_contradicts(right, true)
            }
            HirExprKind::Binary {
                op: ast::BinaryOp::LogicalOr,
                left,
                right,
            } if !truth => {
                self.condition_contradicts(left, false) || self.condition_contradicts(right, false)
            }
            HirExprKind::Unary {
                op: ast::UnaryOp::Not,
                operand,
            } => self.condition_contradicts(operand, !truth),
            HirExprKind::Parenthesized { inner } => self.condition_contradicts(inner, truth),
            _ => false,
        }
    }

    fn weaken_all_pointer_nullness(&mut self) {
        for symbol in self.symbols.symbols() {
            if symbol
                .type_id
                .map(|ty| self.types.is_pointer(ty))
                .unwrap_or(false)
            {
                self.pointer_nullness.insert(symbol.id, Nullness::Uncertain);
            }
        }
    }

    fn merge_nullness(
        left: &HashMap<SymbolId, Nullness>,
        right: &HashMap<SymbolId, Nullness>,
    ) -> HashMap<SymbolId, Nullness> {
        let mut merged = left.clone();
        for (symbol, right_state) in right {
            let state = match left.get(symbol) {
                Some(left_state) if left_state == right_state => *left_state,
                _ => Nullness::Uncertain,
            };
            merged.insert(*symbol, state);
        }
        for symbol in left.keys() {
            if !right.contains_key(symbol) {
                merged.insert(*symbol, Nullness::Uncertain);
            }
        }
        merged
    }

    fn pointer_origin_of(&self, expression: &HirExpr) -> PointerOrigin {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => {
                if self.lvalue_is_automatic(operand) {
                    self.lvalue_root_symbol(operand)
                        .map(PointerOrigin::Local)
                        .unwrap_or(PointerOrigin::Unknown)
                } else {
                    PointerOrigin::Unknown
                }
            }
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self.types.is_pointer(expression.ty) => self
                .pointer_origins
                .get(symbol)
                .copied()
                .unwrap_or(PointerOrigin::Unknown),
            HirExprKind::PointerValue { operand } if self.types.is_pointer(expression.ty) => self
                .pointer_pointee_symbol(operand)
                .and_then(|symbol| self.pointer_origins.get(&symbol).copied())
                .unwrap_or(PointerOrigin::Unknown),
            HirExprKind::MemoryAllocate { .. } | HirExprKind::MemoryReallocate { .. } => {
                PointerOrigin::Heap
            }
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_origin_of(value)
            }
            _ => PointerOrigin::Unknown,
        }
    }

    fn merge_aggregate_origin(left: AggregateOrigin, right: AggregateOrigin) -> AggregateOrigin {
        if left == right {
            return left;
        }
        if matches!(left, AggregateOrigin::MayLocal) || matches!(right, AggregateOrigin::MayLocal) {
            return AggregateOrigin::MayLocal;
        }
        AggregateOrigin::Caller
    }

    fn default_aggregate_origin(&self, symbol: SymbolId, ty: TypeId) -> AggregateOrigin {
        if self.types.is_pointer(ty) {
            return match self.pointer_origins.get(&symbol) {
                Some(PointerOrigin::Local(_))
                | Some(PointerOrigin::MayLocal)
                | Some(PointerOrigin::CallMayLocal) => AggregateOrigin::MayLocal,
                Some(PointerOrigin::Heap) => AggregateOrigin::Clean,
                _ => AggregateOrigin::Caller,
            };
        }
        if self.types.is_aggregate(ty) && self.types.contains_pointer(ty) {
            return AggregateOrigin::Caller;
        }
        AggregateOrigin::Clean
    }

    fn aggregate_origin_of(&self, expression: &HirExpr) -> AggregateOrigin {
        match &expression.kind {
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => self
                .aggregate_origins
                .get(symbol)
                .copied()
                .unwrap_or_else(|| self.default_aggregate_origin(*symbol, expression.ty)),
            HirExprKind::Member { base, .. }
            | HirExprKind::Index { base, .. }
            | HirExprKind::HeapIndex { base, .. } => self.aggregate_origin_of(base),
            HirExprKind::PointerValue { operand } => {
                if let Some(symbol) = self.pointer_symbol_of(operand) {
                    self.aggregate_origins
                        .get(&symbol)
                        .copied()
                        .unwrap_or_else(|| self.default_aggregate_origin(symbol, expression.ty))
                } else {
                    match self.pointer_origin_of(operand) {
                        PointerOrigin::Local(_)
                        | PointerOrigin::MayLocal
                        | PointerOrigin::CallMayLocal => AggregateOrigin::MayLocal,
                        PointerOrigin::Heap => AggregateOrigin::Clean,
                        _ => AggregateOrigin::Caller,
                    }
                }
            }
            HirExprKind::PointerAddress { .. } => {
                if self.escapes_local_address(expression) {
                    AggregateOrigin::MayLocal
                } else {
                    AggregateOrigin::Caller
                }
            }
            HirExprKind::NamedInitializer { fields, .. } => {
                let mut origin = AggregateOrigin::Clean;
                for (_, initializer) in fields {
                    origin = Self::merge_aggregate_origin(
                        origin,
                        self.aggregate_origin_of_initializer(initializer),
                    );
                }
                origin
            }
            HirExprKind::InitializerList { elements } => {
                let mut origin = AggregateOrigin::Clean;
                for element in elements {
                    origin =
                        Self::merge_aggregate_origin(origin, self.aggregate_origin_of(element));
                }
                origin
            }
            HirExprKind::Call { args, .. } => {
                let mut origin = AggregateOrigin::Caller;
                for argument in args {
                    origin =
                        Self::merge_aggregate_origin(origin, self.aggregate_origin_of(argument));
                }
                origin
            }
            HirExprKind::MemoryReallocate { pointer, .. } => self.aggregate_origin_of(pointer),
            HirExprKind::MemoryAllocate { .. } => AggregateOrigin::Clean,
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.aggregate_origin_of(value)
            }
            _ => {
                if self.types.is_pointer(expression.ty) {
                    match self.pointer_origin_of(expression) {
                        PointerOrigin::Local(_)
                        | PointerOrigin::MayLocal
                        | PointerOrigin::CallMayLocal => AggregateOrigin::MayLocal,
                        PointerOrigin::Heap => AggregateOrigin::Clean,
                        _ => AggregateOrigin::Caller,
                    }
                } else {
                    AggregateOrigin::Clean
                }
            }
        }
    }

    fn aggregate_origin_of_initializer(&self, initializer: &HirInitializer) -> AggregateOrigin {
        match initializer {
            HirInitializer::None => AggregateOrigin::Clean,
            HirInitializer::Expr(expression) => self.aggregate_origin_of(expression),
            HirInitializer::List(elements) => {
                let mut origin = AggregateOrigin::Clean;
                for element in elements {
                    origin = Self::merge_aggregate_origin(
                        origin,
                        self.aggregate_origin_of_initializer(element),
                    );
                }
                origin
            }
        }
    }

    fn type_may_contain_pointer_aggregate(&self, ty: TypeId, depth: usize) -> bool {
        if depth > ec_types::MAX_STRUCTURE_NESTING {
            return true;
        }
        if self.types.is_aggregate(ty) {
            return self.types.contains_pointer(ty);
        }
        if let Some(target) = self.types.pointer_target(ty) {
            if self.types.is_aggregate(target) {
                return self.types.contains_pointer(target);
            }
            return self.type_may_contain_pointer_aggregate(target, depth + 1);
        }
        false
    }

    fn update_aggregate_origin(
        &mut self,
        symbol: SymbolId,
        target_ty: TypeId,
        value: &HirExpr,
        overwrite: bool,
    ) {
        let root_ty = self
            .symbols
            .symbol(symbol)
            .and_then(|symbol| symbol.type_id)
            .unwrap_or(target_ty);
        if !self.type_may_contain_pointer_aggregate(root_ty, 0) {
            return;
        }
        let incoming = self.aggregate_origin_of(value);
        let next = if overwrite {
            incoming
        } else {
            self.aggregate_origins
                .get(&symbol)
                .copied()
                .map(|existing| Self::merge_aggregate_origin(existing, incoming))
                .unwrap_or(incoming)
        };
        self.aggregate_origins.insert(symbol, next);
        if next == AggregateOrigin::MayLocal && self.types.is_pointer(root_ty) {
            // Aliases of the same pointer-to-aggregate type may share storage.
            // Without a full alias graph, mark matching pointer symbols too.
            let aliases: Vec<SymbolId> = self
                .symbols
                .symbols()
                .iter()
                .filter(|candidate| candidate.type_id == Some(root_ty))
                .map(|candidate| candidate.id)
                .collect();
            for alias in aliases {
                self.aggregate_origins
                    .insert(alias, AggregateOrigin::MayLocal);
            }
        }
    }

    /// Statically known local variable whose value is produced by dereferencing
    /// `expression`, when the pointer provenance is an address-of local.
    fn pointer_pointee_symbol(&self, expression: &HirExpr) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => self.lvalue_root_symbol(operand),
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => match self.pointer_origins.get(symbol) {
                Some(PointerOrigin::Local(target)) => Some(*target),
                _ => None,
            },
            HirExprKind::Parenthesized { inner } => self.pointer_pointee_symbol(inner),
            _ => None,
        }
    }

    fn pointer_origin_in(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> PointerOrigin {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => {
                if self.lvalue_is_automatic_in(operand, state) {
                    self.lvalue_root_symbol_in(operand, state)
                        .map(PointerOrigin::Local)
                        .unwrap_or(PointerOrigin::Unknown)
                } else {
                    PointerOrigin::Unknown
                }
            }
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } if self.types.is_pointer(expression.ty) => {
                state.get(symbol).copied().unwrap_or(PointerOrigin::Unknown)
            }
            HirExprKind::PointerValue { operand } if self.types.is_pointer(expression.ty) => self
                .pointer_pointee_in(operand, state)
                .and_then(|symbol| state.get(&symbol).copied())
                .unwrap_or(PointerOrigin::Unknown),
            HirExprKind::MemoryAllocate { .. } | HirExprKind::MemoryReallocate { .. } => {
                PointerOrigin::Heap
            }
            HirExprKind::Convert { value, .. } | HirExprKind::Parenthesized { inner: value } => {
                self.pointer_origin_in(value, state)
            }
            _ => PointerOrigin::Unknown,
        }
    }

    fn pointer_pointee_in(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> Option<SymbolId> {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => self.lvalue_root_symbol_in(operand, state),
            HirExprKind::Identifier {
                symbol: Some(symbol),
                ..
            } => match state.get(symbol) {
                Some(PointerOrigin::Local(target)) => Some(*target),
                _ => None,
            },
            HirExprKind::Parenthesized { inner } => self.pointer_pointee_in(inner, state),
            _ => None,
        }
    }

    /// Apply the conservative pointer-target effects of every call in an
    /// expression. Used when replaying HIR outside the main statement analysis
    /// (branches, loop exits, conservative merges).
    fn apply_expression_call_effects(
        &self,
        expression: &HirExpr,
        state: &mut HashMap<SymbolId, PointerOrigin>,
    ) {
        match &expression.kind {
            HirExprKind::Call {
                symbol: Some(symbol),
                args,
            } => {
                for argument in args {
                    self.apply_expression_call_effects(argument, state);
                }
                let Some(signature) = self.signatures.get(symbol) else {
                    return;
                };
                for (argument, expected) in args.iter().zip(signature.params.iter().copied()) {
                    let Some(target) = self.types.pointer_target(expected) else {
                        continue;
                    };
                    if !self.types.is_pointer(target) {
                        continue;
                    }
                    if let Some(target_symbol) = self.pointer_slot_target(argument, state) {
                        state.insert(target_symbol, PointerOrigin::CallMayLocal);
                    } else {
                        for origin in state.values_mut() {
                            if !matches!(origin, PointerOrigin::Local(_) | PointerOrigin::MayLocal)
                            {
                                *origin = PointerOrigin::CallMayLocal;
                            }
                        }
                    }
                }
            }
            HirExprKind::Call { args, .. }
            | HirExprKind::ExternalCall { args, .. }
            | HirExprKind::MathCall { args, .. }
            | HirExprKind::MathTryCall { args, .. } => {
                for argument in args {
                    self.apply_expression_call_effects(argument, state);
                }
            }
            HirExprKind::Binary { left, right, .. } => {
                self.apply_expression_call_effects(left, state);
                self.apply_expression_call_effects(right, state);
            }
            HirExprKind::Unary { operand, .. }
            | HirExprKind::Convert { value: operand, .. }
            | HirExprKind::PointerAddress { operand }
            | HirExprKind::PointerValue { operand }
            | HirExprKind::Member { base: operand, .. }
            | HirExprKind::Parenthesized { inner: operand } => {
                self.apply_expression_call_effects(operand, state);
            }
            HirExprKind::Index { base, index } | HirExprKind::HeapIndex { base, index, .. } => {
                self.apply_expression_call_effects(base, state);
                self.apply_expression_call_effects(index, state);
            }
            HirExprKind::InitializerList { elements } => {
                for element in elements {
                    self.apply_expression_call_effects(element, state);
                }
            }
            HirExprKind::NamedInitializer { fields, .. } => {
                for (_, initializer) in fields {
                    self.apply_initializer_call_effects(initializer, state);
                }
            }
            HirExprKind::MemoryAllocate { count, .. } => {
                self.apply_expression_call_effects(count, state);
            }
            HirExprKind::MemoryReallocate { pointer, count, .. } => {
                self.apply_expression_call_effects(pointer, state);
                self.apply_expression_call_effects(count, state);
            }
            HirExprKind::MemoryFree { pointer } => {
                self.apply_expression_call_effects(pointer, state);
            }
            _ => {}
        }
    }

    fn apply_initializer_call_effects(
        &self,
        initializer: &HirInitializer,
        state: &mut HashMap<SymbolId, PointerOrigin>,
    ) {
        match initializer {
            HirInitializer::None => {}
            HirInitializer::Expr(expression) => {
                self.apply_expression_call_effects(expression, state);
            }
            HirInitializer::List(elements) => {
                for element in elements {
                    self.apply_initializer_call_effects(element, state);
                }
            }
        }
    }

    fn apply_assign_call_effects(
        &self,
        assign: &HirAssign,
        state: &mut HashMap<SymbolId, PointerOrigin>,
    ) {
        match &assign.target {
            HirAssignTarget::PointerValue { operand, .. } => {
                self.apply_expression_call_effects(operand, state);
            }
            HirAssignTarget::Expression { expression, .. } => {
                self.apply_expression_call_effects(expression, state);
            }
            HirAssignTarget::Variable { .. } => {}
        }
        self.apply_expression_call_effects(&assign.value, state);
    }

    fn apply_pointer_statement(
        &self,
        statement: &HirStmt,
        state: &mut HashMap<SymbolId, PointerOrigin>,
        depth: usize,
        conservative: bool,
    ) {
        if depth > 32 {
            for origin in state.values_mut() {
                *origin = PointerOrigin::MayLocal;
            }
            return;
        }
        match statement {
            HirStmt::Define(define) => {
                self.apply_initializer_call_effects(&define.initializer, state);
                if self.types.is_pointer(define.ty) {
                    let origin = match &define.initializer {
                        HirInitializer::Expr(value) => self.pointer_origin_in(value, state),
                        _ => PointerOrigin::Unknown,
                    };
                    state.insert(define.symbol, origin);
                }
            }
            HirStmt::Assign(assign) => {
                self.apply_assign_call_effects(assign, state);
                let origin = self.pointer_origin_in(&assign.value, state);
                match &assign.target {
                    HirAssignTarget::Variable {
                        symbol: Some(symbol),
                        ty,
                        ..
                    } if self.types.is_pointer(*ty) => {
                        state.insert(*symbol, origin);
                    }
                    HirAssignTarget::PointerValue { operand, ty, .. }
                        if self.types.is_pointer(*ty) =>
                    {
                        if let Some(symbol) = self.pointer_pointee_in(operand, state) {
                            if self
                                .symbols
                                .symbol(symbol)
                                .and_then(|symbol| symbol.type_id)
                                .map(|ty| self.types.is_pointer(ty))
                                .unwrap_or(false)
                            {
                                state.insert(symbol, origin);
                            }
                        }
                    }
                    _ => {}
                }
            }
            HirStmt::Block(block) => self.apply_pointer_block(block, state, conservative),
            HirStmt::If(statement) => {
                self.apply_expression_call_effects(&statement.condition, state);
                let mut then_state = state.clone();
                self.apply_pointer_block(&statement.then_block, &mut then_state, conservative);
                let then_completes = block_can_complete(&statement.then_block);
                let (else_state, else_completes) = match &statement.else_branch {
                    None => (state.clone(), true),
                    Some(HirElseBranch::Block(block)) => {
                        let mut else_state = state.clone();
                        self.apply_pointer_block(block, &mut else_state, conservative);
                        (else_state, block_can_complete(block))
                    }
                    Some(HirElseBranch::If(nested)) => {
                        let mut else_state = state.clone();
                        self.apply_pointer_statement(
                            &HirStmt::If((**nested).clone()),
                            &mut else_state,
                            depth + 1,
                            conservative,
                        );
                        let nested_block = HirBlock {
                            scope: statement.then_block.scope,
                            statements: vec![HirStmt::If((**nested).clone())],
                            span: nested.span,
                        };
                        (else_state, block_can_complete(&nested_block))
                    }
                };
                *state = if conservative {
                    merge_pointer_origins(&then_state, &else_state)
                } else {
                    merge_reachable_states(
                        state,
                        then_completes,
                        &then_state,
                        else_completes,
                        &else_state,
                    )
                };
            }
            HirStmt::While(statement) => {
                self.apply_expression_call_effects(&statement.condition, state);
                *state = self.loop_pointer_exit(&statement.body, None, state);
            }
            HirStmt::For(statement) => {
                if let Some(initializer) = &statement.initializer {
                    match initializer {
                        HirForInitializer::Define(define) => {
                            self.apply_pointer_statement(
                                &HirStmt::Define(define.clone()),
                                state,
                                depth + 1,
                                conservative,
                            );
                        }
                        HirForInitializer::Assign(assign) => {
                            self.apply_pointer_statement(
                                &HirStmt::Assign(assign.clone()),
                                state,
                                depth + 1,
                                conservative,
                            );
                        }
                    }
                }
                if let Some(condition) = &statement.condition {
                    self.apply_expression_call_effects(condition, state);
                }
                *state = self.loop_pointer_exit(&statement.body, statement.update.as_ref(), state);
            }
            HirStmt::DoWhile(statement) => {
                *state = self.loop_pointer_exit(&statement.body, None, state);
                self.apply_expression_call_effects(&statement.condition, state);
            }
            HirStmt::SimplifiedLoop(statement) => {
                self.apply_expression_call_effects(&statement.start, state);
                self.apply_expression_call_effects(&statement.end, state);
                if let Some(step) = &statement.step {
                    self.apply_expression_call_effects(step, state);
                }
                if let Some(exit) = self.pointer_loop_exit(&statement.body, None, state, true) {
                    *state = exit;
                }
            }
            HirStmt::Display(expression) => {
                self.apply_expression_call_effects(expression, state);
            }
            HirStmt::Expression(expression) => {
                self.apply_expression_call_effects(expression, state);
            }
            HirStmt::Return(statement) => {
                if let Some(value) = &statement.value {
                    self.apply_expression_call_effects(value, state);
                }
            }
            HirStmt::Break(_) | HirStmt::Continue(_) => {}
        }
    }

    fn apply_pointer_block(
        &self,
        block: &HirBlock,
        state: &mut HashMap<SymbolId, PointerOrigin>,
        conservative: bool,
    ) {
        for statement in &block.statements {
            let can_continue = state_statement_can_continue(statement);
            self.apply_pointer_statement(statement, state, 0, conservative);
            if !conservative && !can_continue {
                break;
            }
        }
    }

    fn loop_pointer_exit(
        &self,
        body: &HirBlock,
        update: Option<&HirAssign>,
        entry: &HashMap<SymbolId, PointerOrigin>,
    ) -> HashMap<SymbolId, PointerOrigin> {
        self.pointer_loop_exit(body, update, entry, false)
            .unwrap_or_else(|| entry.clone())
    }

    fn pointer_loop_exit(
        &self,
        body: &HirBlock,
        update: Option<&HirAssign>,
        entry: &HashMap<SymbolId, PointerOrigin>,
        do_while: bool,
    ) -> Option<HashMap<SymbolId, PointerOrigin>> {
        let mut head = entry.clone();
        let mut exit_states: Vec<HashMap<SymbolId, PointerOrigin>> = Vec::new();
        let mut break_states: Vec<HashMap<SymbolId, PointerOrigin>> = Vec::new();
        let mut converged = false;

        for _ in 0..32 {
            let body_out = self.pointer_block_outcomes(body, &head, 0);
            if do_while {
                if let Some(normal) = &body_out.normal {
                    exit_states.push(normal.clone());
                }
                exit_states.extend(body_out.continues.iter().cloned());
            }
            break_states.extend(body_out.breaks.iter().cloned());

            let mut next_states = Vec::new();
            if !do_while {
                // Zero iterations or a false condition exits with the entry state.
                next_states.push(head.clone());
            }
            if let Some(normal) = body_out.normal {
                next_states.push(self.apply_pointer_update(normal, update));
            }
            for continued in body_out.continues {
                next_states.push(self.apply_pointer_update(continued, update));
            }
            if next_states.is_empty() {
                converged = true;
                break;
            }
            let next = merge_pointer_states(&next_states);
            if next == head {
                converged = true;
                break;
            }
            head = next;
        }

        if !converged {
            for origin in head.values_mut() {
                *origin = PointerOrigin::MayLocal;
            }
        }

        let mut exits = exit_states;
        if !do_while {
            exits.push(head);
        }
        exits.extend(break_states);
        if exits.is_empty() {
            None
        } else {
            Some(merge_pointer_states(&exits))
        }
    }

    fn apply_pointer_update(
        &self,
        mut state: HashMap<SymbolId, PointerOrigin>,
        update: Option<&HirAssign>,
    ) -> HashMap<SymbolId, PointerOrigin> {
        if let Some(update) = update {
            self.apply_pointer_statement(&HirStmt::Assign(update.clone()), &mut state, 0, false);
        }
        state
    }

    fn pointer_block_outcomes(
        &self,
        block: &HirBlock,
        state: &HashMap<SymbolId, PointerOrigin>,
        depth: usize,
    ) -> PointerOutcomes {
        if depth > 32 {
            let mut conservative = state.clone();
            for origin in conservative.values_mut() {
                *origin = PointerOrigin::MayLocal;
            }
            return PointerOutcomes {
                normal: Some(conservative),
                breaks: Vec::new(),
                continues: Vec::new(),
            };
        }
        let mut current = Some(state.clone());
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        for statement in &block.statements {
            let Some(current_state) = current else {
                break;
            };
            let outcomes = self.pointer_statement_outcomes(statement, &current_state, depth + 1);
            current = outcomes.normal;
            breaks.extend(outcomes.breaks);
            continues.extend(outcomes.continues);
        }
        PointerOutcomes {
            normal: current,
            breaks,
            continues,
        }
    }

    fn pointer_statement_outcomes(
        &self,
        statement: &HirStmt,
        state: &HashMap<SymbolId, PointerOrigin>,
        depth: usize,
    ) -> PointerOutcomes {
        match statement {
            HirStmt::Return(_) => PointerOutcomes::default(),
            HirStmt::Break(_) => PointerOutcomes {
                breaks: vec![state.clone()],
                ..PointerOutcomes::default()
            },
            HirStmt::Continue(_) => PointerOutcomes {
                continues: vec![state.clone()],
                ..PointerOutcomes::default()
            },
            HirStmt::Block(block) => self.pointer_block_outcomes(block, state, depth),
            HirStmt::If(statement) => {
                let then_out = self.pointer_block_outcomes(&statement.then_block, state, depth);
                let else_out = match &statement.else_branch {
                    None => PointerOutcomes {
                        normal: Some(state.clone()),
                        ..PointerOutcomes::default()
                    },
                    Some(HirElseBranch::Block(block)) => {
                        self.pointer_block_outcomes(block, state, depth)
                    }
                    Some(HirElseBranch::If(nested)) => self.pointer_statement_outcomes(
                        &HirStmt::If((**nested).clone()),
                        state,
                        depth,
                    ),
                };
                let normal = merge_optional_pointer_states(then_out.normal, else_out.normal);
                let mut breaks = then_out.breaks;
                breaks.extend(else_out.breaks);
                let mut continues = then_out.continues;
                continues.extend(else_out.continues);
                PointerOutcomes {
                    normal,
                    breaks,
                    continues,
                }
            }
            HirStmt::While(statement) => PointerOutcomes {
                normal: self.pointer_loop_exit(&statement.body, None, state, false),
                ..PointerOutcomes::default()
            },
            HirStmt::For(statement) => {
                let mut initial = state.clone();
                if let Some(initializer) = &statement.initializer {
                    match initializer {
                        HirForInitializer::Define(define) => {
                            self.apply_pointer_statement(
                                &HirStmt::Define(define.clone()),
                                &mut initial,
                                0,
                                false,
                            );
                        }
                        HirForInitializer::Assign(assign) => {
                            self.apply_pointer_statement(
                                &HirStmt::Assign(assign.clone()),
                                &mut initial,
                                0,
                                false,
                            );
                        }
                    }
                }
                PointerOutcomes {
                    normal: self.pointer_loop_exit(
                        &statement.body,
                        statement.update.as_ref(),
                        &initial,
                        false,
                    ),
                    ..PointerOutcomes::default()
                }
            }
            HirStmt::DoWhile(statement) => PointerOutcomes {
                normal: self.pointer_loop_exit(&statement.body, None, state, true),
                ..PointerOutcomes::default()
            },
            HirStmt::SimplifiedLoop(statement) => PointerOutcomes {
                normal: self.pointer_loop_exit(&statement.body, None, state, true),
                ..PointerOutcomes::default()
            },
            HirStmt::Define(_)
            | HirStmt::Assign(_)
            | HirStmt::Display(_)
            | HirStmt::Expression(_) => {
                let mut updated = state.clone();
                self.apply_pointer_statement(statement, &mut updated, 0, false);
                PointerOutcomes {
                    normal: Some(updated),
                    ..PointerOutcomes::default()
                }
            }
        }
    }

    fn check_pointer_target_lifetime(
        &mut self,
        target: SymbolId,
        origin: PointerOrigin,
        span: Span,
    ) {
        let origin_symbol = match origin {
            PointerOrigin::Local(symbol) => symbol,
            PointerOrigin::MayLocal | PointerOrigin::CallMayLocal => {
                self.report(
                    SemanticMessage::InvalidPointerOperation {
                        problem: PointerProblem::AddressOutlivesPointer,
                    },
                    span,
                );
                return;
            }
            _ => return,
        };
        let Some(target_symbol) = self.symbols.symbol(target) else {
            return;
        };
        let Some(origin_symbol) = self.symbols.symbol(origin_symbol) else {
            return;
        };
        if target_symbol.scope != origin_symbol.scope
            && self.scope_is_ancestor(target_symbol.scope, origin_symbol.scope)
        {
            self.report(
                SemanticMessage::InvalidPointerOperation {
                    problem: PointerProblem::AddressOutlivesPointer,
                },
                span,
            );
        }
    }

    fn scope_is_ancestor(&self, ancestor: ScopeId, mut current: ScopeId) -> bool {
        loop {
            if current == ancestor {
                return true;
            }
            let Some(parent) = self.symbols.scope(current).and_then(|scope| scope.parent()) else {
                return false;
            };
            current = parent;
        }
    }

    /// Whether an expression contains a direct address-of a local variable or
    /// parameter in a returned pointer expression. This conservative walk also
    /// catches local addresses passed through intermediate pointer-returning
    /// calls. Indirect escapes through assignments are handled by provenance.
    fn escapes_local_address(&self, expression: &HirExpr) -> bool {
        self.escapes_local_address_in(expression, &self.pointer_origins)
    }

    fn escapes_local_address_in(
        &self,
        expression: &HirExpr,
        state: &HashMap<SymbolId, PointerOrigin>,
    ) -> bool {
        match &expression.kind {
            HirExprKind::PointerAddress { operand } => {
                if let Some(symbol) = self.lvalue_root_symbol_in(operand, state) {
                    self.symbols
                        .symbol(symbol)
                        .map(|symbol| {
                            matches!(symbol.kind, SymbolKind::Variable | SymbolKind::Parameter)
                        })
                        .unwrap_or(false)
                } else {
                    self.escapes_local_address_in(operand, state)
                }
            }
            HirExprKind::Index { base, .. }
            | HirExprKind::HeapIndex { base, .. }
            | HirExprKind::Member { base, .. } => self.escapes_local_address_in(base, state),
            HirExprKind::Unary { operand, .. } => self.escapes_local_address_in(operand, state),
            HirExprKind::Binary { left, right, .. } => {
                self.escapes_local_address_in(left, state)
                    || self.escapes_local_address_in(right, state)
            }
            HirExprKind::Convert { value, .. } => self.escapes_local_address_in(value, state),
            HirExprKind::Parenthesized { inner } => self.escapes_local_address_in(inner, state),
            HirExprKind::PointerValue { operand } => self.escapes_local_address_in(operand, state),
            HirExprKind::Call { args, .. } => args
                .iter()
                .any(|argument| self.escapes_local_address_in(argument, state)),
            _ => false,
        }
    }

    fn resolve(&mut self, scope: ScopeId, name: &str, span: Span) -> Option<SymbolId> {
        match self.symbols.lookup(scope, name) {
            Some(id) => Some(id),
            None => {
                self.report(
                    SemanticMessage::UndefinedIdentifier {
                        name: name.to_string(),
                        suggestion: keywords::case_variant(self.language(), name)
                            .map(str::to_string),
                    },
                    span,
                );
                None
            }
        }
    }

    fn declare_symbol(
        &mut self,
        scope: ScopeId,
        name: &str,
        kind: SymbolKind,
        span: Span,
        type_id: Option<TypeId>,
    ) -> SymbolId {
        match self.symbols.declare(scope, name, kind, span, type_id) {
            Ok(id) => id,
            Err(existing) => {
                self.report(
                    SemanticMessage::DuplicateDeclaration {
                        name: name.to_string(),
                        category: kind,
                    },
                    span,
                );
                existing
            }
        }
    }

    fn maybe_warn_shadow(&mut self, scope: ScopeId, name: &str, span: Span) {
        if !self.options.shadowing_warning {
            return;
        }
        let Some(outer) = self.symbols.lookup_outer(scope, name) else {
            return;
        };
        let outer_kind = self
            .symbols
            .symbol(outer)
            .map(|symbol| symbol.scope)
            .and_then(|scope| self.symbols.scope(scope))
            .map(|scope| scope.kind());
        if matches!(outer_kind, Some(ScopeKind::Prelude)) {
            return;
        }
        self.report(
            SemanticMessage::ShadowedDeclaration {
                name: name.to_string(),
            },
            span,
        );
    }

    fn coerce(
        &mut self,
        expression: HirExpr,
        expected: TypeId,
        context: TypeContext,
        span: Span,
    ) -> HirExpr {
        if expression.ty == expected
            || self.types.is_error(expression.ty)
            || self.types.is_error(expected)
        {
            return expression;
        }
        if self.implicitly_convertible(expression.ty, expected) {
            let from = expression.ty;
            let expression_span = expression.span;
            return HirExpr {
                kind: HirExprKind::Convert {
                    value: Box::new(expression),
                    explicit: false,
                    from,
                },
                ty: expected,
                span: expression_span,
            };
        }
        let found = self.type_name(expression.ty);
        let expected_name = self.type_name(expected);
        self.report(
            SemanticMessage::IncompatibleTypes {
                found,
                expected: expected_name,
                context,
            },
            span,
        );
        expression
    }

    fn apply_implicit(&self, expression: HirExpr, target: TypeId) -> HirExpr {
        if expression.ty == target
            || self.types.is_error(expression.ty)
            || self.types.is_error(target)
        {
            return expression;
        }
        if self.implicitly_convertible(expression.ty, target) {
            let from = expression.ty;
            let span = expression.span;
            HirExpr {
                kind: HirExprKind::Convert {
                    value: Box::new(expression),
                    explicit: false,
                    from,
                },
                ty: target,
                span,
            }
        } else {
            expression
        }
    }

    fn implicitly_convertible(&self, from: TypeId, target: TypeId) -> bool {
        if from == target {
            return true;
        }
        let Some(from_kind) = self.types.kind(from) else {
            return false;
        };
        let Some(target_kind) = self.types.kind(target) else {
            return false;
        };
        if let (Some(from_rank), Some(target_rank)) =
            (integer_rank(from_kind), integer_rank(target_kind))
        {
            return target_rank >= from_rank;
        }
        matches!(
            (from_kind, target_kind),
            (
                TypeKind::Byte | TypeKind::Short | TypeKind::Integer,
                TypeKind::Double
            ) | (TypeKind::Decimal, TypeKind::Double)
        )
    }

    fn explicit_conversion_allowed(&self, from: TypeId, target: TypeId) -> bool {
        if from == target {
            return true;
        }
        let Some(from_kind) = self.types.kind(from) else {
            return false;
        };
        let Some(target_kind) = self.types.kind(target) else {
            return false;
        };
        if self.types.is_numeric(from) && self.types.is_numeric(target) {
            return true;
        }
        matches!(
            (from_kind, target_kind),
            (TypeKind::Character, TypeKind::Byte)
                | (TypeKind::Character, TypeKind::Short)
                | (TypeKind::Character, TypeKind::Integer)
                | (TypeKind::Character, TypeKind::Long)
                | (TypeKind::Byte, TypeKind::Character)
                | (TypeKind::Short, TypeKind::Character)
                | (TypeKind::Integer, TypeKind::Character)
                | (TypeKind::Long, TypeKind::Character)
        )
    }

    fn convert_const(&self, value: ConstValue, target: TypeId) -> Option<ConstValue> {
        let target_kind = self.types.kind(target)?;
        match (value, target_kind) {
            (ConstValue::Int(value), TypeKind::Byte)
            | (ConstValue::Int(value), TypeKind::Short)
            | (ConstValue::Int(value), TypeKind::Integer)
            | (ConstValue::Int(value), TypeKind::Long) => {
                if self.integer_fits(value, target) {
                    Some(ConstValue::Int(value))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Decimal) => {
                let converted = value as f32;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted as f64))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Double) => {
                let converted = value as f64;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted))
                } else {
                    None
                }
            }
            (ConstValue::Float(value), TypeKind::Byte)
            | (ConstValue::Float(value), TypeKind::Short)
            | (ConstValue::Float(value), TypeKind::Integer)
            | (ConstValue::Float(value), TypeKind::Long) => {
                if !value.is_finite() {
                    return None;
                }
                let (min, max) = self.types.integer_bounds(target)?;
                let truncated = value.trunc();
                // Compare against an exclusive upper bound. Using `max as f64` is
                // wrong for i64: i64::MAX rounds to 2^63, so 2^63.0 would pass.
                let lower = min as f64;
                let upper_exclusive = (max + 1) as f64;
                if truncated < lower || truncated >= upper_exclusive {
                    return None;
                }
                let result = truncated as i128;
                if !self.integer_fits(result, target) {
                    return None;
                }
                Some(ConstValue::Int(result))
            }
            (ConstValue::Float(value), TypeKind::Decimal) => {
                let converted = value as f32;
                if converted.is_finite() {
                    Some(ConstValue::Float(converted as f64))
                } else {
                    None
                }
            }
            (ConstValue::Float(value), TypeKind::Double) => Some(ConstValue::Float(value)),
            (ConstValue::Char(value), TypeKind::Byte)
            | (ConstValue::Char(value), TypeKind::Short)
            | (ConstValue::Char(value), TypeKind::Integer)
            | (ConstValue::Char(value), TypeKind::Long) => {
                let code = value as i128;
                if self.integer_fits(code, target) {
                    Some(ConstValue::Int(code))
                } else {
                    None
                }
            }
            (ConstValue::Int(value), TypeKind::Character) => {
                if !(0..=0x10FFFF).contains(&value) {
                    return None;
                }
                char::from_u32(value as u32).map(ConstValue::Char)
            }
            (ConstValue::Char(value), TypeKind::Character) => Some(ConstValue::Char(value)),
            _ => None,
        }
    }

    fn const_value(&self, expression: &HirExpr) -> Option<ConstValue> {
        match &expression.kind {
            HirExprKind::IntegerLiteral { value, .. } => Some(ConstValue::Int(*value)),
            HirExprKind::FloatLiteral { value, .. } => Some(ConstValue::Float(*value)),
            HirExprKind::CharacterLiteral { value, .. } => Some(ConstValue::Char(*value)),
            HirExprKind::Parenthesized { inner } => self.const_value(inner),
            HirExprKind::Unary { op, operand } => {
                let value = self.const_value(operand)?;
                match (op, value) {
                    (ast::UnaryOp::Plus, ConstValue::Int(value)) => Some(ConstValue::Int(value)),
                    (ast::UnaryOp::Negate, ConstValue::Int(value)) => {
                        value.checked_neg().map(ConstValue::Int)
                    }
                    (ast::UnaryOp::Plus, ConstValue::Float(value)) => {
                        Some(ConstValue::Float(self.round_float(value, expression.ty)))
                    }
                    (ast::UnaryOp::Negate, ConstValue::Float(value)) => {
                        Some(ConstValue::Float(self.round_float(-value, expression.ty)))
                    }
                    _ => None,
                }
            }
            HirExprKind::Binary { op, left, right } => {
                let left = self.const_value(left)?;
                let right = self.const_value(right)?;
                match (left, right) {
                    (ConstValue::Int(a), ConstValue::Int(b)) => match op {
                        ast::BinaryOp::Add => a.checked_add(b).map(ConstValue::Int),
                        ast::BinaryOp::Subtract => a.checked_sub(b).map(ConstValue::Int),
                        ast::BinaryOp::Multiply => a.checked_mul(b).map(ConstValue::Int),
                        ast::BinaryOp::Divide => a.checked_div(b).map(ConstValue::Int),
                        ast::BinaryOp::Remainder => a.checked_rem(b).map(ConstValue::Int),
                        _ => None,
                    },
                    (ConstValue::Float(a), ConstValue::Float(b)) => {
                        if self.types.kind(expression.ty) == Some(TypeKind::Decimal) {
                            // Evaluate binary32 at binary32 precision after each
                            // operation. Converting an f64 result to f32 would
                            // introduce a double-rounding step for division.
                            let a = a as f32;
                            let b = b as f32;
                            let value = match op {
                                ast::BinaryOp::Add => a + b,
                                ast::BinaryOp::Subtract => a - b,
                                ast::BinaryOp::Multiply => a * b,
                                ast::BinaryOp::Divide => a / b,
                                ast::BinaryOp::Remainder => a % b,
                                _ => return None,
                            };
                            Some(ConstValue::Float(value as f64))
                        } else {
                            let value = match op {
                                ast::BinaryOp::Add => a + b,
                                ast::BinaryOp::Subtract => a - b,
                                ast::BinaryOp::Multiply => a * b,
                                ast::BinaryOp::Divide => a / b,
                                ast::BinaryOp::Remainder => a % b,
                                _ => return None,
                            };
                            Some(ConstValue::Float(value))
                        }
                    }
                    _ => None,
                }
            }
            HirExprKind::Convert { value, .. } => {
                let value = self.const_value(value)?;
                self.convert_const(value, expression.ty)
            }
            _ => None,
        }
    }

    fn common_arithmetic_type(&self, left: TypeId, right: TypeId) -> Option<TypeId> {
        if self.types.is_error(left) || self.types.is_error(right) {
            return None;
        }
        if !self.types.is_numeric(left) || !self.types.is_numeric(right) {
            return None;
        }
        if left == right {
            return Some(left);
        }
        let left_kind = self.types.kind(left)?;
        let right_kind = self.types.kind(right)?;
        if let (Some(left_rank), Some(right_rank)) =
            (integer_rank(left_kind), integer_rank(right_kind))
        {
            let primitive = match left_rank.max(right_rank) {
                0 => Primitive::Byte,
                1 => Primitive::Short,
                2 => Primitive::Integer,
                _ => Primitive::Long,
            };
            return Some(self.types.primitive(primitive));
        }
        match (self.types.is_float(left), self.types.is_float(right)) {
            (true, true) => {
                if matches!(left_kind, TypeKind::Double) || matches!(right_kind, TypeKind::Double) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    Some(self.types.primitive(Primitive::Decimal))
                }
            }
            (true, false) if matches!(left_kind, TypeKind::Double) => {
                if matches!(
                    right_kind,
                    TypeKind::Byte | TypeKind::Short | TypeKind::Integer
                ) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    None
                }
            }
            (false, true) if matches!(right_kind, TypeKind::Double) => {
                if matches!(
                    left_kind,
                    TypeKind::Byte | TypeKind::Short | TypeKind::Integer
                ) {
                    Some(self.types.primitive(Primitive::Double))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn integer_fits(&self, value: i128, ty: TypeId) -> bool {
        match self.types.integer_bounds(ty) {
            Some((min, max)) => value >= min && value <= max,
            None => false,
        }
    }

    fn round_float(&self, value: f64, ty: TypeId) -> f64 {
        if self.types.kind(ty) == Some(TypeKind::Decimal) {
            (value as f32) as f64
        } else {
            value
        }
    }

    fn displayable(&self, ty: TypeId) -> bool {
        matches!(
            self.types.kind(ty),
            Some(
                TypeKind::Byte
                    | TypeKind::Short
                    | TypeKind::Integer
                    | TypeKind::Long
                    | TypeKind::Decimal
                    | TypeKind::Double
                    | TypeKind::Boolean
                    | TypeKind::Character
                    | TypeKind::String
                    | TypeKind::DynamicString
            )
        )
    }

    fn language(&self) -> LanguageMode {
        self.current_language
    }

    fn type_name(&self, ty: TypeId) -> String {
        match self.types.kind(ty) {
            Some(TypeKind::Byte) => self.choose("octet", "byte").to_string(),
            Some(TypeKind::Short) => self.choose("court", "short").to_string(),
            Some(TypeKind::Integer) => self.choose("entier", "integer").to_string(),
            Some(TypeKind::Long) => "long".to_string(),
            Some(TypeKind::Decimal) => "decimal".to_string(),
            Some(TypeKind::Double) => "double".to_string(),
            Some(TypeKind::Boolean) => self.choose("booleen", "boolean").to_string(),
            Some(TypeKind::Character) => self.choose("caractere", "character").to_string(),
            Some(TypeKind::String) => self.choose("texte", "string").to_string(),
            Some(TypeKind::Void) => self.choose("vide", "void").to_string(),
            Some(TypeKind::File) => file::type_name(self.language()).to_string(),
            Some(TypeKind::FileMode) => file::mode_type_name(self.language()).to_string(),
            Some(TypeKind::FileStatus) => file::status_type_name(self.language()).to_string(),
            Some(TypeKind::MathStatus) => math::status_type_name(self.language()).to_string(),
            Some(TypeKind::DynamicString) => string::type_name(self.language()).to_string(),
            Some(TypeKind::Pointer(target)) => {
                format!(
                    "{}<{}>",
                    self.choose("Pointeur", "Pointer"),
                    self.type_name(target)
                )
            }
            Some(TypeKind::Array(element, length)) => {
                format!("{}[{length}]", self.type_name(element))
            }
            Some(TypeKind::DynamicArray(element)) => {
                format!(
                    "{}<{}>",
                    collection::type_name(self.language()),
                    self.type_name(element)
                )
            }
            Some(TypeKind::Struct(id)) => self
                .types
                .structure_info(id)
                .map(|structure| structure.name.clone())
                .unwrap_or_else(|| {
                    self.choose("structure inconnue", "unknown structure")
                        .to_string()
                }),
            Some(TypeKind::Error) | None => self.choose("type inconnu", "unknown type").to_string(),
        }
    }

    fn choose(&self, french: &'static str, english: &'static str) -> &'static str {
        match self.locale {
            Locale::French => french,
            Locale::English => english,
        }
    }

    // --- Conservative function effects -------------------------------------

    fn compute_and_validate_effects(&mut self) {
        let effects = self.compute_function_effects();
        let functions = std::mem::take(&mut self.functions);
        let mut reports: Vec<(usize, SemanticMessage, Span)> = Vec::new();
        for function in &functions {
            validate_function_effects(
                function,
                &self.types,
                &effects,
                &self.symbols,
                self.prelude_scope,
                &mut reports,
            );
        }
        self.functions = functions;
        for (source, message, span) in reports {
            self.current_source = source;
            self.report(message, span);
        }
    }

    fn compute_function_effects(&self) -> HashMap<SymbolId, FunctionEffects> {
        let function_symbols: HashSet<SymbolId> = self
            .functions
            .iter()
            .map(|function| function.symbol)
            .collect();
        let pure_symbols: HashSet<SymbolId> = self
            .symbols
            .symbols()
            .iter()
            .filter(|symbol| symbol.scope == self.prelude_scope)
            .flat_map(|symbol| [symbol.id, self.symbols.canonical_symbol(symbol.id)])
            .collect();
        let mut effects: HashMap<SymbolId, FunctionEffects> = function_symbols
            .iter()
            .map(|symbol| (*symbol, FunctionEffects::default()))
            .collect();
        let mut callers: HashMap<SymbolId, Vec<SymbolId>> = HashMap::new();
        for function in &self.functions {
            let mut summary = FunctionEffects::default();
            scan_block_direct_effects(
                &function.body,
                &mut summary,
                &mut |callee| {
                    callers.entry(callee).or_default().push(function.symbol);
                },
                &function_symbols,
                &pure_symbols,
            );
            effects.insert(function.symbol, summary);
        }
        let mut queue: Vec<SymbolId> = effects
            .iter()
            .filter(|(_, effect)| {
                effect.releases_heap || effect.mutates_pointer_targets || effect.mutates_collections
            })
            .map(|(symbol, _)| *symbol)
            .collect();
        while let Some(callee) = queue.pop() {
            let callee_effect = effects[&callee];
            let Some(callers_of_callee) = callers.get(&callee) else {
                continue;
            };
            for caller in callers_of_callee {
                let Some(summary) = effects.get_mut(caller) else {
                    continue;
                };
                let next = FunctionEffects {
                    releases_heap: summary.releases_heap || callee_effect.releases_heap,
                    mutates_pointer_targets: summary.mutates_pointer_targets
                        || callee_effect.mutates_pointer_targets,
                    mutates_collections: summary.mutates_collections
                        || callee_effect.mutates_collections,
                };
                if next != *summary {
                    *summary = next;
                    queue.push(*caller);
                }
            }
        }
        effects
    }

    fn report(&mut self, message: SemanticMessage, span: impl Into<Option<Span>>) {
        let mut diagnostic = message.to_diagnostic(self.locale, span);
        diagnostic.source = Some(self.current_source);
        self.diagnostics.push(diagnostic);
    }
}

#[derive(Debug, Default)]
struct PointerOutcomes {
    normal: Option<HashMap<SymbolId, PointerOrigin>>,
    breaks: Vec<HashMap<SymbolId, PointerOrigin>>,
    continues: Vec<HashMap<SymbolId, PointerOrigin>>,
}

fn merge_optional_pointer_states(
    left: Option<HashMap<SymbolId, PointerOrigin>>,
    right: Option<HashMap<SymbolId, PointerOrigin>>,
) -> Option<HashMap<SymbolId, PointerOrigin>> {
    match (left, right) {
        (Some(left), Some(right)) => Some(merge_pointer_origins(&left, &right)),
        (Some(state), None) | (None, Some(state)) => Some(state),
        (None, None) => None,
    }
}

fn merge_pointer_states(
    states: &[HashMap<SymbolId, PointerOrigin>],
) -> HashMap<SymbolId, PointerOrigin> {
    let mut iter = states.iter();
    let Some(first) = iter.next() else {
        return HashMap::new();
    };
    let mut merged = first.clone();
    for state in iter {
        merged = merge_pointer_origins(&merged, state);
    }
    merged
}

fn state_statement_can_continue(statement: &HirStmt) -> bool {
    statement_can_complete(statement)
}

fn merge_reachable_states(
    incoming: &HashMap<SymbolId, PointerOrigin>,
    then_reachable: bool,
    then_state: &HashMap<SymbolId, PointerOrigin>,
    else_reachable: bool,
    else_state: &HashMap<SymbolId, PointerOrigin>,
) -> HashMap<SymbolId, PointerOrigin> {
    match (then_reachable, else_reachable) {
        (true, true) => merge_pointer_origins(then_state, else_state),
        (true, false) => then_state.clone(),
        (false, true) => else_state.clone(),
        (false, false) => incoming.clone(),
    }
}

fn merge_aggregate_origins(
    left: &HashMap<SymbolId, AggregateOrigin>,
    right: &HashMap<SymbolId, AggregateOrigin>,
) -> HashMap<SymbolId, AggregateOrigin> {
    let mut merged = HashMap::new();
    for symbol in left.keys().chain(right.keys()) {
        let a = left.get(symbol).copied().unwrap_or(AggregateOrigin::Clean);
        let b = right.get(symbol).copied().unwrap_or(AggregateOrigin::Clean);
        merged.insert(*symbol, Analyzer::merge_aggregate_origin(a, b));
    }
    merged
}

fn merge_pointer_origins(
    left: &HashMap<SymbolId, PointerOrigin>,
    right: &HashMap<SymbolId, PointerOrigin>,
) -> HashMap<SymbolId, PointerOrigin> {
    let mut merged = HashMap::new();
    for symbol in left.keys().chain(right.keys()) {
        let a = left.get(symbol).copied().unwrap_or(PointerOrigin::Unknown);
        let b = right.get(symbol).copied().unwrap_or(PointerOrigin::Unknown);
        merged.insert(*symbol, merge_pointer_origin(a, b));
    }
    merged
}

fn merge_pointer_origin(left: PointerOrigin, right: PointerOrigin) -> PointerOrigin {
    if left == right {
        return left;
    }
    if matches!(left, PointerOrigin::MayLocal) || matches!(right, PointerOrigin::MayLocal) {
        return PointerOrigin::MayLocal;
    }
    if matches!(left, PointerOrigin::Local(_)) || matches!(right, PointerOrigin::Local(_)) {
        return PointerOrigin::MayLocal;
    }
    if matches!(left, PointerOrigin::CallMayLocal) || matches!(right, PointerOrigin::CallMayLocal) {
        return PointerOrigin::CallMayLocal;
    }
    if matches!(left, PointerOrigin::Heap) || matches!(right, PointerOrigin::Heap) {
        return PointerOrigin::Unknown;
    }
    PointerOrigin::Unknown
}

fn comparison_operator_text(op: ast::BinaryOp) -> &'static str {
    match op {
        ast::BinaryOp::Equal => "==",
        ast::BinaryOp::NotEqual => "!=",
        ast::BinaryOp::Less => "<",
        ast::BinaryOp::LessEqual => "<=",
        ast::BinaryOp::Greater => ">",
        ast::BinaryOp::GreaterEqual => ">=",
        _ => "?",
    }
}

fn integer_rank(kind: TypeKind) -> Option<u8> {
    match kind {
        TypeKind::Byte => Some(0),
        TypeKind::Short => Some(1),
        TypeKind::Integer => Some(2),
        TypeKind::Long => Some(3),
        _ => None,
    }
}

fn ast_is_lvalue(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::Identifier { .. } | ast::Expr::PointerValue { .. } => true,
        ast::Expr::Index { base, .. } | ast::Expr::Member { base, .. } => ast_is_lvalue(base),
        ast::Expr::Parenthesized { inner, .. } => ast_is_lvalue(inner),
        _ => false,
    }
}

fn evaluate_dimension(expression: &ast::Expr) -> Option<i128> {
    match expression {
        ast::Expr::IntegerLiteral { text, .. } => text.parse::<i128>().ok(),
        ast::Expr::Parenthesized { inner, .. } => evaluate_dimension(inner),
        ast::Expr::Unary { op, operand, .. } => {
            let value = evaluate_dimension(operand)?;
            match op {
                ast::UnaryOp::Plus => Some(value),
                ast::UnaryOp::Negate => value.checked_neg(),
                _ => None,
            }
        }
        ast::Expr::Binary {
            op, left, right, ..
        } => {
            let left = evaluate_dimension(left)?;
            let right = evaluate_dimension(right)?;
            match op {
                ast::BinaryOp::Add => left.checked_add(right),
                ast::BinaryOp::Subtract => left.checked_sub(right),
                ast::BinaryOp::Multiply => left.checked_mul(right),
                ast::BinaryOp::Divide => left.checked_div(right),
                ast::BinaryOp::Remainder => left.checked_rem(right),
                _ => None,
            }
        }
        _ => None,
    }
}

fn condition_constant(expression: &HirExpr) -> Option<bool> {
    match &expression.kind {
        HirExprKind::BooleanLiteral { value } => Some(*value),
        HirExprKind::Parenthesized { inner } => condition_constant(inner),
        HirExprKind::Unary {
            op: ast::UnaryOp::Not,
            operand,
        } => condition_constant(operand).map(|value| !value),
        _ => None,
    }
}

fn ast_expression_contains_call(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::Call { .. } => true,
        ast::Expr::Unary { operand, .. } => ast_expression_contains_call(operand),
        ast::Expr::Binary { left, right, .. } => {
            ast_expression_contains_call(left) || ast_expression_contains_call(right)
        }
        ast::Expr::Convert { value, .. } => ast_expression_contains_call(value),
        ast::Expr::PointerAddress { operand, .. } | ast::Expr::PointerValue { operand, .. } => {
            ast_expression_contains_call(operand)
        }
        ast::Expr::Index { base, index, .. } => {
            ast_expression_contains_call(base) || ast_expression_contains_call(index)
        }
        ast::Expr::Member { base, .. } => ast_expression_contains_call(base),
        ast::Expr::InitializerList { elements, .. } => {
            elements.iter().any(ast_expression_contains_call)
        }
        ast::Expr::NamedInitializer { fields, .. } => fields
            .iter()
            .any(|field| ast_expression_contains_call(&field.value)),
        ast::Expr::Parenthesized { inner, .. } => ast_expression_contains_call(inner),
        _ => false,
    }
}

fn scan_block_direct_effects(
    block: &HirBlock,
    summary: &mut FunctionEffects,
    on_call: &mut dyn FnMut(SymbolId),
    function_symbols: &HashSet<SymbolId>,
    pure_symbols: &HashSet<SymbolId>,
) {
    for statement in &block.statements {
        scan_statement_direct_effects(statement, summary, on_call, function_symbols, pure_symbols);
    }
}

fn scan_statement_direct_effects(
    statement: &HirStmt,
    summary: &mut FunctionEffects,
    on_call: &mut dyn FnMut(SymbolId),
    function_symbols: &HashSet<SymbolId>,
    pure_symbols: &HashSet<SymbolId>,
) {
    match statement {
        HirStmt::Block(block) => {
            scan_block_direct_effects(block, summary, on_call, function_symbols, pure_symbols)
        }
        HirStmt::Define(define) => scan_initializer_direct_effects(
            &define.initializer,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirStmt::Assign(assign) => {
            if assignment_target_writes_through_pointer(&assign.target) {
                summary.mutates_pointer_targets = true;
            }
            scan_assignment_target_direct_effects(
                &assign.target,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                &assign.value,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirStmt::Display(expression) | HirStmt::Expression(expression) => {
            scan_expression_direct_effects(
                expression,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            )
        }
        HirStmt::Return(return_statement) => {
            if let Some(value) = &return_statement.value {
                scan_expression_direct_effects(
                    value,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirStmt::If(if_statement) => {
            scan_expression_direct_effects(
                &if_statement.condition,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_block_direct_effects(
                &if_statement.then_block,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            match &if_statement.else_branch {
                Some(HirElseBranch::Block(block)) => scan_block_direct_effects(
                    block,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                ),
                Some(HirElseBranch::If(inner)) => {
                    scan_statement_direct_effects(
                        &HirStmt::If((**inner).clone()),
                        summary,
                        on_call,
                        function_symbols,
                        pure_symbols,
                    );
                }
                None => {}
            }
        }
        HirStmt::While(while_statement) => {
            scan_expression_direct_effects(
                &while_statement.condition,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_block_direct_effects(
                &while_statement.body,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirStmt::For(for_statement) => {
            match &for_statement.initializer {
                Some(HirForInitializer::Define(define)) => scan_initializer_direct_effects(
                    &define.initializer,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                ),
                Some(HirForInitializer::Assign(assign)) => {
                    scan_assignment_target_direct_effects(
                        &assign.target,
                        summary,
                        on_call,
                        function_symbols,
                        pure_symbols,
                    );
                    scan_expression_direct_effects(
                        &assign.value,
                        summary,
                        on_call,
                        function_symbols,
                        pure_symbols,
                    );
                }
                None => {}
            }
            if let Some(condition) = &for_statement.condition {
                scan_expression_direct_effects(
                    condition,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
            if let Some(update) = &for_statement.update {
                scan_assignment_target_direct_effects(
                    &update.target,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
                scan_expression_direct_effects(
                    &update.value,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
            scan_block_direct_effects(
                &for_statement.body,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirStmt::DoWhile(do_while) => {
            scan_block_direct_effects(
                &do_while.body,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                &do_while.condition,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirStmt::SimplifiedLoop(loop_statement) => {
            scan_expression_direct_effects(
                &loop_statement.start,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                &loop_statement.end,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            if let Some(step) = &loop_statement.step {
                scan_expression_direct_effects(
                    step,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
            scan_block_direct_effects(
                &loop_statement.body,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirStmt::Break(_) | HirStmt::Continue(_) => {}
    }
}

fn scan_assignment_target_direct_effects(
    target: &HirAssignTarget,
    summary: &mut FunctionEffects,
    on_call: &mut dyn FnMut(SymbolId),
    function_symbols: &HashSet<SymbolId>,
    pure_symbols: &HashSet<SymbolId>,
) {
    match target {
        HirAssignTarget::Variable { .. } => {
            if assignment_target_writes_through_pointer(target) {
                summary.mutates_pointer_targets = true;
            }
        }
        HirAssignTarget::PointerValue { operand, .. } => {
            summary.mutates_pointer_targets = true;
            scan_expression_direct_effects(
                operand,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirAssignTarget::Expression { expression, .. } => {
            if assignment_target_writes_through_pointer(target) {
                summary.mutates_pointer_targets = true;
            }
            scan_expression_direct_effects(
                expression,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
    }
}

fn scan_initializer_direct_effects(
    initializer: &HirInitializer,
    summary: &mut FunctionEffects,
    on_call: &mut dyn FnMut(SymbolId),
    function_symbols: &HashSet<SymbolId>,
    pure_symbols: &HashSet<SymbolId>,
) {
    match initializer {
        HirInitializer::None => {}
        HirInitializer::Expr(expression) => scan_expression_direct_effects(
            expression,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirInitializer::List(elements) => {
            for element in elements {
                scan_initializer_direct_effects(
                    element,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
    }
}

fn scan_expression_direct_effects(
    expression: &HirExpr,
    summary: &mut FunctionEffects,
    on_call: &mut dyn FnMut(SymbolId),
    function_symbols: &HashSet<SymbolId>,
    pure_symbols: &HashSet<SymbolId>,
) {
    match &expression.kind {
        HirExprKind::Call { symbol, args } => {
            if let Some(symbol) = symbol {
                if function_symbols.contains(symbol) {
                    on_call(*symbol);
                } else if !pure_symbols.contains(symbol) {
                    // Unknown external/declaration-only calls are conservative.
                    summary.releases_heap = true;
                    summary.mutates_pointer_targets = true;
                    summary.mutates_collections = true;
                }
            }
            for argument in args {
                scan_expression_direct_effects(
                    argument,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::FileWritePath { path, content } => {
            scan_expression_direct_effects(path, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(
                content,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::FileInit
        | HirExprKind::FileModeConstant { .. }
        | HirExprKind::FileStatusConstant { .. }
        | HirExprKind::DynamicStringCreate => {}
        HirExprKind::DynamicStringAppend { string, text } => {
            scan_expression_direct_effects(
                string,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(text, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::DynamicStringView { string } => {
            scan_expression_direct_effects(
                string,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::DynamicStringLength { string }
        | HirExprKind::DynamicStringCapacity { string }
        | HirExprKind::DynamicStringClear { string }
        | HirExprKind::DynamicStringFree { string } => {
            scan_expression_direct_effects(string, summary, on_call, function_symbols, pure_symbols)
        }
        HirExprKind::DynamicStringReserve { string, requested } => {
            scan_expression_direct_effects(
                string,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                requested,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::DynamicStringCompare { left, right } => {
            scan_expression_direct_effects(left, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(right, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::FileOpen { resource, path, .. } => {
            scan_expression_direct_effects(
                resource,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(path, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::FileClose { resource } => scan_expression_direct_effects(
            resource,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirExprKind::FileWrite {
            resource,
            content,
            progress,
        } => {
            scan_expression_direct_effects(
                resource,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                content,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                progress,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::FileExists { path, exists } => {
            scan_expression_direct_effects(path, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(
                exists,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::FileSize { resource, size } => {
            scan_expression_direct_effects(
                resource,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(size, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::FileRead {
            resource,
            destination,
            requested,
            completed,
        } => {
            scan_expression_direct_effects(
                resource,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                destination,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                requested,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(
                completed,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::FileEnd { resource, end } => {
            scan_expression_direct_effects(
                resource,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(end, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::FileReadPath { path, destination } => {
            scan_expression_direct_effects(path, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(
                destination,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::InputLine { destination } => {
            scan_expression_direct_effects(
                destination,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::MathConstant { .. } | HirExprKind::MathStatusConstant { .. } => {}
        HirExprKind::MathCall { args, .. } | HirExprKind::MathTryCall { args, .. } => {
            for argument in args {
                scan_expression_direct_effects(
                    argument,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::ExternalCall { args, .. } => {
            summary.releases_heap = true;
            summary.mutates_pointer_targets = true;
            summary.mutates_collections = true;
            for argument in args {
                scan_expression_direct_effects(
                    argument,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::DynamicArrayCreate { capacity, .. } => scan_expression_direct_effects(
            capacity,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirExprKind::DynamicArrayAppend { array, value, .. } => {
            summary.mutates_collections = true;
            scan_expression_direct_effects(array, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(value, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::DynamicArrayResize {
            array,
            length,
            fill,
            ..
        } => {
            summary.mutates_collections = true;
            scan_expression_direct_effects(array, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(
                length,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(fill, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::DynamicArrayLength { array } | HirExprKind::DynamicArrayCapacity { array } => {
            scan_expression_direct_effects(array, summary, on_call, function_symbols, pure_symbols)
        }
        HirExprKind::DynamicArrayFree { array, .. } => {
            summary.releases_heap = true;
            summary.mutates_collections = true;
            scan_expression_direct_effects(array, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::DynamicArrayIndex { array, index, .. } => {
            scan_expression_direct_effects(array, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(index, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::MemorySize { pointer, .. } => scan_expression_direct_effects(
            pointer,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirExprKind::MemoryCopy {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        }
        | HirExprKind::MemoryMove {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        } => {
            summary.mutates_pointer_targets = true;
            for part in [
                destination.as_ref(),
                destination_offset.as_ref(),
                source.as_ref(),
                source_offset.as_ref(),
                count.as_ref(),
            ] {
                scan_expression_direct_effects(
                    part,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::MemoryFill {
            destination,
            offset,
            count,
            value,
            ..
        } => {
            summary.mutates_pointer_targets = true;
            for part in [
                destination.as_ref(),
                offset.as_ref(),
                count.as_ref(),
                value.as_ref(),
            ] {
                scan_expression_direct_effects(
                    part,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::MemoryFree { pointer } => {
            summary.releases_heap = true;
            scan_expression_direct_effects(
                pointer,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
        }
        HirExprKind::MemoryReallocate { pointer, count, .. } => {
            summary.releases_heap = true;
            scan_expression_direct_effects(
                pointer,
                summary,
                on_call,
                function_symbols,
                pure_symbols,
            );
            scan_expression_direct_effects(count, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::Unary { operand, .. }
        | HirExprKind::Convert { value: operand, .. }
        | HirExprKind::PointerAddress { operand }
        | HirExprKind::PointerValue { operand }
        | HirExprKind::Member { base: operand, .. }
        | HirExprKind::Parenthesized { inner: operand } => scan_expression_direct_effects(
            operand,
            summary,
            on_call,
            function_symbols,
            pure_symbols,
        ),
        HirExprKind::Binary { left, right, .. } => {
            scan_expression_direct_effects(left, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(right, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::Index { base, index } | HirExprKind::HeapIndex { base, index, .. } => {
            scan_expression_direct_effects(base, summary, on_call, function_symbols, pure_symbols);
            scan_expression_direct_effects(index, summary, on_call, function_symbols, pure_symbols);
        }
        HirExprKind::InitializerList { elements } => {
            for element in elements {
                scan_expression_direct_effects(
                    element,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::NamedInitializer { fields, .. } => {
            for (_, initializer) in fields {
                scan_initializer_direct_effects(
                    initializer,
                    summary,
                    on_call,
                    function_symbols,
                    pure_symbols,
                );
            }
        }
        HirExprKind::MemoryAllocate { count, .. } => {
            scan_expression_direct_effects(count, summary, on_call, function_symbols, pure_symbols)
        }
        HirExprKind::Error
        | HirExprKind::IntegerLiteral { .. }
        | HirExprKind::FloatLiteral { .. }
        | HirExprKind::BooleanLiteral { .. }
        | HirExprKind::CharacterLiteral { .. }
        | HirExprKind::StringLiteral { .. }
        | HirExprKind::Null
        | HirExprKind::Identifier { .. } => {}
    }
}

fn assignment_target_writes_through_pointer(target: &HirAssignTarget) -> bool {
    match target {
        HirAssignTarget::Variable { .. } => false,
        HirAssignTarget::PointerValue { .. } => true,
        HirAssignTarget::Expression { expression, .. } => {
            expression_writes_through_pointer(expression)
        }
    }
}

fn expression_writes_through_pointer(expression: &HirExpr) -> bool {
    match &expression.kind {
        HirExprKind::HeapIndex { .. } | HirExprKind::PointerValue { .. } => true,
        HirExprKind::Member { base, .. } => expression_writes_through_pointer(base),
        HirExprKind::Parenthesized { inner } => expression_writes_through_pointer(inner),
        _ => false,
    }
}

fn target_contains_dynamic_array_index(target: &HirAssignTarget) -> bool {
    fn contains(expression: &HirExpr) -> bool {
        match &expression.kind {
            HirExprKind::DynamicArrayIndex { .. } => true,
            HirExprKind::Member { base, .. }
            | HirExprKind::Index { base, .. }
            | HirExprKind::PointerValue { operand: base }
            | HirExprKind::Convert { value: base, .. }
            | HirExprKind::Parenthesized { inner: base } => contains(base),
            _ => false,
        }
    }
    match target {
        HirAssignTarget::Variable { .. } => false,
        HirAssignTarget::PointerValue { operand, .. } => contains(operand),
        HirAssignTarget::Expression { expression, .. } => contains(expression),
    }
}

fn target_contains_heap_index(target: &HirAssignTarget) -> bool {
    fn expression_contains_heap_index(expression: &HirExpr) -> bool {
        match &expression.kind {
            HirExprKind::HeapIndex { .. } => true,
            HirExprKind::Index { base, index } => {
                expression_contains_heap_index(base) || expression_contains_heap_index(index)
            }
            HirExprKind::Member { base, .. }
            | HirExprKind::PointerValue { operand: base }
            | HirExprKind::Convert { value: base, .. }
            | HirExprKind::Parenthesized { inner: base } => expression_contains_heap_index(base),
            _ => false,
        }
    }
    match target {
        HirAssignTarget::Variable { .. } => false,
        HirAssignTarget::PointerValue { operand, .. } => expression_contains_heap_index(operand),
        HirAssignTarget::Expression { expression, .. } => {
            expression_contains_heap_index(expression)
        }
    }
}

fn call_effect(
    symbol: SymbolId,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
) -> Option<FunctionEffects> {
    let canonical = symbols.canonical_symbol(symbol);
    if let Some(effect) = effects.get(&canonical) {
        return Some(*effect);
    }
    let symbol = symbols.symbol(canonical)?;
    if symbol.scope == prelude_scope {
        Some(FunctionEffects::default())
    } else {
        None
    }
}

fn expression_may_release(
    expression: &HirExpr,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
) -> bool {
    match &expression.kind {
        HirExprKind::MathConstant { .. } | HirExprKind::MathStatusConstant { .. } => false,
        HirExprKind::MathCall { args, .. } | HirExprKind::MathTryCall { args, .. } => {
            args.iter().any(|argument| {
                expression_may_release(argument, types, effects, symbols, prelude_scope)
            })
        }
        HirExprKind::ExternalCall { .. } => true,
        HirExprKind::Call { symbol, args } => {
            let callee_effect =
                symbol.and_then(|symbol| call_effect(symbol, effects, symbols, prelude_scope));
            let releases = callee_effect
                .map(|effect| effect.releases_heap)
                .unwrap_or(true);
            releases
                || callee_effect
                    .map(|effect| effect.mutates_pointer_targets)
                    .unwrap_or(false)
                    && args
                        .iter()
                        .any(|argument| types.contains_pointer(argument.ty))
                || args
                    .iter()
                    .any(|argument| types.contains_pointer(argument.ty))
                || args.iter().any(|argument| {
                    expression_may_release(argument, types, effects, symbols, prelude_scope)
                })
        }
        HirExprKind::MemoryFree { .. } | HirExprKind::MemoryReallocate { .. } => true,
        HirExprKind::MemorySize { pointer, .. } => {
            expression_may_release(pointer, types, effects, symbols, prelude_scope)
        }
        HirExprKind::MemoryCopy {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        }
        | HirExprKind::MemoryMove {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        } => [
            destination.as_ref(),
            destination_offset.as_ref(),
            source.as_ref(),
            source_offset.as_ref(),
            count.as_ref(),
        ]
        .iter()
        .any(|part| expression_may_release(part, types, effects, symbols, prelude_scope)),
        HirExprKind::MemoryFill {
            destination,
            offset,
            count,
            value,
            ..
        } => [
            destination.as_ref(),
            offset.as_ref(),
            count.as_ref(),
            value.as_ref(),
        ]
        .iter()
        .any(|part| expression_may_release(part, types, effects, symbols, prelude_scope)),
        HirExprKind::DynamicArrayFree { .. } => true,
        HirExprKind::DynamicArrayCreate { capacity, .. } => {
            expression_may_release(capacity, types, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicArrayAppend { array, value, .. } => {
            expression_may_release(array, types, effects, symbols, prelude_scope)
                || expression_may_release(value, types, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicArrayLength { array } | HirExprKind::DynamicArrayCapacity { array } => {
            expression_may_release(array, types, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicArrayResize {
            array,
            length,
            fill,
            ..
        } => {
            expression_may_release(array, types, effects, symbols, prelude_scope)
                || expression_may_release(length, types, effects, symbols, prelude_scope)
                || expression_may_release(fill, types, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicArrayIndex { array, index, .. } => {
            expression_may_release(array, types, effects, symbols, prelude_scope)
                || expression_may_release(index, types, effects, symbols, prelude_scope)
        }
        HirExprKind::Unary { operand, .. }
        | HirExprKind::Convert { value: operand, .. }
        | HirExprKind::PointerAddress { operand }
        | HirExprKind::PointerValue { operand }
        | HirExprKind::Member { base: operand, .. }
        | HirExprKind::Parenthesized { inner: operand } => {
            expression_may_release(operand, types, effects, symbols, prelude_scope)
        }
        HirExprKind::Binary { left, right, .. } => {
            expression_may_release(left, types, effects, symbols, prelude_scope)
                || expression_may_release(right, types, effects, symbols, prelude_scope)
        }
        HirExprKind::Index { base, index } | HirExprKind::HeapIndex { base, index, .. } => {
            expression_may_release(base, types, effects, symbols, prelude_scope)
                || expression_may_release(index, types, effects, symbols, prelude_scope)
        }
        HirExprKind::InitializerList { elements } => elements
            .iter()
            .any(|element| expression_may_release(element, types, effects, symbols, prelude_scope)),
        HirExprKind::NamedInitializer { fields, .. } => fields.iter().any(|(_, initializer)| {
            initializer_may_release(initializer, types, effects, symbols, prelude_scope)
        }),
        HirExprKind::MemoryAllocate { count, .. } => {
            expression_may_release(count, types, effects, symbols, prelude_scope)
        }
        _ => false,
    }
}

fn initializer_may_release(
    initializer: &HirInitializer,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
) -> bool {
    match initializer {
        HirInitializer::None => false,
        HirInitializer::Expr(expression) => {
            expression_may_release(expression, types, effects, symbols, prelude_scope)
        }
        HirInitializer::List(elements) => elements.iter().any(|element| {
            initializer_may_release(element, types, effects, symbols, prelude_scope)
        }),
    }
}

fn hir_identifier(expression: &HirExpr) -> Option<&HirExpr> {
    match &expression.kind {
        HirExprKind::Parenthesized { inner } => hir_identifier(inner),
        HirExprKind::Identifier { .. } => Some(expression),
        _ => None,
    }
}

fn is_string_create_expr(expression: &ast::Expr, language: LanguageMode) -> bool {
    match expression {
        ast::Expr::Call { callee, .. } => {
            string::operation(callee, language) == Some(string::StringOperation::Create)
        }
        ast::Expr::Parenthesized { inner, .. } => is_string_create_expr(inner, language),
        _ => false,
    }
}

fn forwarded_parameter_symbol(expression: &HirExpr) -> Option<SymbolId> {
    match &expression.kind {
        HirExprKind::Identifier {
            symbol: Some(symbol),
            ..
        } => Some(*symbol),
        HirExprKind::Parenthesized { inner } => forwarded_parameter_symbol(inner),
        _ => None,
    }
}

fn valid_native_symbol(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first == '_' || first.is_ascii_alphabetic()) {
        return false;
    }
    if !chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric()) {
        return false;
    }
    if C17_KEYWORDS.contains(&name) || name == "main" || name.starts_with("ec_") {
        return false;
    }
    // C17 reserves identifiers beginning with `__` or `_[A-Z]` in all
    // contexts, and identifiers beginning with `_` at file scope. Native
    // declarations are emitted at file scope, so all leading-underscore names
    // are rejected to avoid implementation-reserved identifiers.
    !name.starts_with('_')
}

const C17_KEYWORDS: &[&str] = &[
    "_Alignas",
    "_Alignof",
    "_Atomic",
    "_Bool",
    "_Complex",
    "_Generic",
    "_Imaginary",
    "_Noreturn",
    "_Static_assert",
    "_Thread_local",
    "auto",
    "break",
    "case",
    "char",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "register",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
];

fn external_type_label(kind: &ast::TypeKind) -> String {
    match kind {
        ast::TypeKind::Integer => "integer",
        ast::TypeKind::Long => "long",
        ast::TypeKind::Decimal => "decimal",
        ast::TypeKind::Boolean => "boolean",
        ast::TypeKind::Void => "void",
        ast::TypeKind::Pointer(_) => "pointer",
        ast::TypeKind::Generic { .. } => "generic",
        ast::TypeKind::Named(name) => return name.clone(),
        _ => "unsupported native type",
    }
    .to_string()
}

fn is_float_literal_expr(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::FloatLiteral { .. } => true,
        ast::Expr::Unary {
            op: ast::UnaryOp::Negate,
            operand,
            ..
        }
        | ast::Expr::Parenthesized { inner: operand, .. } => is_float_literal_expr(operand),
        _ => false,
    }
}

fn is_read_path_name(name: &str, language: LanguageMode) -> bool {
    match language {
        LanguageMode::French => name == "lire",
        LanguageMode::English => name == "read",
    }
}

fn is_file_init_expr(expression: &ast::Expr, language: LanguageMode) -> bool {
    match expression {
        ast::Expr::Call { callee, .. } => {
            file::operation(callee, language) == Some(file::FileOperation::Init)
        }
        ast::Expr::Parenthesized { inner, .. } => is_file_init_expr(inner, language),
        _ => false,
    }
}

fn is_file_write_name(name: &str, language: LanguageMode) -> bool {
    match language {
        LanguageMode::French => name == "ecrire",
        LanguageMode::English => name == "write",
    }
}

fn expression_may_mutate_collection(
    expression: &HirExpr,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
) -> bool {
    match &expression.kind {
        HirExprKind::DynamicArrayAppend { .. }
        | HirExprKind::DynamicArrayResize { .. }
        | HirExprKind::DynamicArrayFree { .. } => true,
        HirExprKind::Call { symbol, args } => {
            let callee =
                symbol.and_then(|symbol| call_effect(symbol, effects, symbols, prelude_scope));
            callee
                .map(|effect| effect.mutates_collections)
                .unwrap_or(true)
                || args.iter().any(|argument| {
                    expression_may_mutate_collection(argument, effects, symbols, prelude_scope)
                })
        }
        HirExprKind::MathConstant { .. } | HirExprKind::MathStatusConstant { .. } => false,
        HirExprKind::MathCall { args, .. } | HirExprKind::MathTryCall { args, .. } => {
            args.iter().any(|argument| {
                expression_may_mutate_collection(argument, effects, symbols, prelude_scope)
            })
        }
        HirExprKind::ExternalCall { .. } => true,
        HirExprKind::Unary { operand, .. }
        | HirExprKind::Convert { value: operand, .. }
        | HirExprKind::PointerAddress { operand }
        | HirExprKind::PointerValue { operand }
        | HirExprKind::Member { base: operand, .. }
        | HirExprKind::Parenthesized { inner: operand } => {
            expression_may_mutate_collection(operand, effects, symbols, prelude_scope)
        }
        HirExprKind::Binary { left, right, .. } => {
            expression_may_mutate_collection(left, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(right, effects, symbols, prelude_scope)
        }
        HirExprKind::Index { base, index }
        | HirExprKind::HeapIndex { base, index, .. }
        | HirExprKind::DynamicArrayIndex {
            array: base, index, ..
        } => {
            expression_may_mutate_collection(base, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(index, effects, symbols, prelude_scope)
        }
        HirExprKind::InitializerList { elements } => elements.iter().any(|element| {
            expression_may_mutate_collection(element, effects, symbols, prelude_scope)
        }),
        HirExprKind::NamedInitializer { fields, .. } => fields.iter().any(|(_, initializer)| {
            initializer_may_mutate_collection(initializer, effects, symbols, prelude_scope)
        }),
        HirExprKind::MemoryAllocate { count, .. } => {
            expression_may_mutate_collection(count, effects, symbols, prelude_scope)
        }
        HirExprKind::MemorySize { pointer, .. } => {
            expression_may_mutate_collection(pointer, effects, symbols, prelude_scope)
        }
        HirExprKind::MemoryCopy {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        }
        | HirExprKind::MemoryMove {
            destination,
            destination_offset,
            source,
            source_offset,
            count,
            ..
        } => [
            destination.as_ref(),
            destination_offset.as_ref(),
            source.as_ref(),
            source_offset.as_ref(),
            count.as_ref(),
        ]
        .iter()
        .any(|part| expression_may_mutate_collection(part, effects, symbols, prelude_scope)),
        HirExprKind::MemoryFill {
            destination,
            offset,
            count,
            value,
            ..
        } => [
            destination.as_ref(),
            offset.as_ref(),
            count.as_ref(),
            value.as_ref(),
        ]
        .iter()
        .any(|part| expression_may_mutate_collection(part, effects, symbols, prelude_scope)),
        HirExprKind::MemoryReallocate { pointer, count, .. } => {
            expression_may_mutate_collection(pointer, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(count, effects, symbols, prelude_scope)
        }
        HirExprKind::MemoryFree { pointer } => {
            expression_may_mutate_collection(pointer, effects, symbols, prelude_scope)
        }
        HirExprKind::FileWritePath { path, content } => {
            expression_may_mutate_collection(path, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(content, effects, symbols, prelude_scope)
        }
        HirExprKind::FileInit
        | HirExprKind::FileModeConstant { .. }
        | HirExprKind::FileStatusConstant { .. }
        | HirExprKind::DynamicStringCreate => false,
        HirExprKind::DynamicStringAppend { string, text } => {
            expression_may_mutate_collection(string, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(text, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicStringView { string } => {
            expression_may_mutate_collection(string, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicStringLength { string }
        | HirExprKind::DynamicStringCapacity { string }
        | HirExprKind::DynamicStringClear { string }
        | HirExprKind::DynamicStringFree { string } => {
            expression_may_mutate_collection(string, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicStringReserve { string, requested } => {
            expression_may_mutate_collection(string, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(requested, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicStringCompare { left, right } => {
            expression_may_mutate_collection(left, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(right, effects, symbols, prelude_scope)
        }
        HirExprKind::FileOpen { resource, path, .. } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(path, effects, symbols, prelude_scope)
        }
        HirExprKind::FileClose { resource } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
        }
        HirExprKind::FileWrite {
            resource,
            content,
            progress,
        } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(content, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(progress, effects, symbols, prelude_scope)
        }
        HirExprKind::FileExists { path, exists } => {
            expression_may_mutate_collection(path, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(exists, effects, symbols, prelude_scope)
        }
        HirExprKind::FileSize { resource, size } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(size, effects, symbols, prelude_scope)
        }
        HirExprKind::FileRead {
            resource,
            destination,
            requested,
            completed,
        } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(destination, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(requested, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(completed, effects, symbols, prelude_scope)
        }
        HirExprKind::FileEnd { resource, end } => {
            expression_may_mutate_collection(resource, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(end, effects, symbols, prelude_scope)
        }
        HirExprKind::FileReadPath { path, destination } => {
            expression_may_mutate_collection(path, effects, symbols, prelude_scope)
                || expression_may_mutate_collection(destination, effects, symbols, prelude_scope)
        }
        HirExprKind::InputLine { destination } => {
            expression_may_mutate_collection(destination, effects, symbols, prelude_scope)
        }
        HirExprKind::DynamicArrayCreate { capacity, .. }
        | HirExprKind::DynamicArrayLength { array: capacity }
        | HirExprKind::DynamicArrayCapacity { array: capacity } => {
            expression_may_mutate_collection(capacity, effects, symbols, prelude_scope)
        }
        HirExprKind::Error
        | HirExprKind::IntegerLiteral { .. }
        | HirExprKind::FloatLiteral { .. }
        | HirExprKind::BooleanLiteral { .. }
        | HirExprKind::CharacterLiteral { .. }
        | HirExprKind::StringLiteral { .. }
        | HirExprKind::Null
        | HirExprKind::Identifier { .. } => false,
    }
}

fn initializer_may_mutate_collection(
    initializer: &HirInitializer,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
) -> bool {
    match initializer {
        HirInitializer::None => false,
        HirInitializer::Expr(expression) => {
            expression_may_mutate_collection(expression, effects, symbols, prelude_scope)
        }
        HirInitializer::List(elements) => elements.iter().any(|element| {
            initializer_may_mutate_collection(element, effects, symbols, prelude_scope)
        }),
    }
}

fn expression_contains_dynamic_array_index(expression: &HirExpr) -> bool {
    match &expression.kind {
        HirExprKind::DynamicArrayIndex { .. } => true,
        HirExprKind::Member { base, .. }
        | HirExprKind::Index { base, .. }
        | HirExprKind::PointerValue { operand: base }
        | HirExprKind::Convert { value: base, .. }
        | HirExprKind::Parenthesized { inner: base } => {
            expression_contains_dynamic_array_index(base)
        }
        _ => false,
    }
}

fn expression_contains_pointer_value(expression: &HirExpr, types: &TypeTable) -> bool {
    types.contains_pointer(expression.ty) && !matches!(expression.kind, HirExprKind::Null)
}

fn validate_function_effects(
    function: &HirFunction,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    validate_block_effects(
        &function.body,
        function.source_index,
        types,
        effects,
        symbols,
        prelude_scope,
        reports,
    );
}

fn validate_block_effects(
    block: &HirBlock,
    source: usize,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    for statement in &block.statements {
        validate_statement_effects(
            statement,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        );
    }
}

fn validate_statement_effects(
    statement: &HirStmt,
    source: usize,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    match statement {
        HirStmt::Block(block) => validate_block_effects(
            block,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirStmt::Define(define) => validate_initializer_effects(
            &define.initializer,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirStmt::Assign(assign) => {
            validate_assignment_target_effects(
                &assign.target,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            if target_contains_heap_index(&assign.target)
                && expression_may_release(&assign.value, types, effects, symbols, prelude_scope)
            {
                reports.push((
                    source,
                    SemanticMessage::HeapIndexAssignmentMayInvalidate,
                    assign.value.span,
                ));
            }
            if target_contains_dynamic_array_index(&assign.target)
                && expression_may_mutate_collection(&assign.value, effects, symbols, prelude_scope)
            {
                reports.push((
                    source,
                    SemanticMessage::CollectionRangeMayInvalidate,
                    assign.value.span,
                ));
            }
            validate_expression_effects(
                &assign.value,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirStmt::Display(expression) | HirStmt::Expression(expression) => {
            validate_expression_effects(
                expression,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            )
        }
        HirStmt::Return(return_statement) => {
            if let Some(value) = &return_statement.value {
                validate_expression_effects(
                    value,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirStmt::If(if_statement) => {
            validate_expression_effects(
                &if_statement.condition,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_block_effects(
                &if_statement.then_block,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            match &if_statement.else_branch {
                Some(HirElseBranch::Block(block)) => validate_block_effects(
                    block,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                ),
                Some(HirElseBranch::If(inner)) => validate_statement_effects(
                    &HirStmt::If((**inner).clone()),
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                ),
                None => {}
            }
        }
        HirStmt::While(while_statement) => {
            validate_expression_effects(
                &while_statement.condition,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_block_effects(
                &while_statement.body,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirStmt::For(for_statement) => {
            match &for_statement.initializer {
                Some(HirForInitializer::Define(define)) => validate_initializer_effects(
                    &define.initializer,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                ),
                Some(HirForInitializer::Assign(assign)) => {
                    validate_assignment_target_effects(
                        &assign.target,
                        source,
                        types,
                        effects,
                        symbols,
                        prelude_scope,
                        reports,
                    );
                    validate_expression_effects(
                        &assign.value,
                        source,
                        types,
                        effects,
                        symbols,
                        prelude_scope,
                        reports,
                    );
                }
                None => {}
            }
            if let Some(condition) = &for_statement.condition {
                validate_expression_effects(
                    condition,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
            if let Some(update) = &for_statement.update {
                validate_assignment_target_effects(
                    &update.target,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
                if target_contains_heap_index(&update.target)
                    && expression_may_release(&update.value, types, effects, symbols, prelude_scope)
                {
                    reports.push((
                        source,
                        SemanticMessage::HeapIndexAssignmentMayInvalidate,
                        update.value.span,
                    ));
                }
                if target_contains_dynamic_array_index(&update.target)
                    && expression_may_mutate_collection(
                        &update.value,
                        effects,
                        symbols,
                        prelude_scope,
                    )
                {
                    reports.push((
                        source,
                        SemanticMessage::CollectionRangeMayInvalidate,
                        update.value.span,
                    ));
                }
                validate_expression_effects(
                    &update.value,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
            validate_block_effects(
                &for_statement.body,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirStmt::DoWhile(do_while) => {
            validate_block_effects(
                &do_while.body,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                &do_while.condition,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirStmt::SimplifiedLoop(loop_statement) => {
            validate_expression_effects(
                &loop_statement.start,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                &loop_statement.end,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            if let Some(step) = &loop_statement.step {
                validate_expression_effects(
                    step,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
            validate_block_effects(
                &loop_statement.body,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirStmt::Break(_) | HirStmt::Continue(_) => {}
    }
}

fn validate_assignment_target_effects(
    target: &HirAssignTarget,
    source: usize,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    match target {
        HirAssignTarget::Variable { .. } => {}
        HirAssignTarget::PointerValue { operand, .. } => validate_expression_effects(
            operand,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirAssignTarget::Expression { expression, .. } => validate_expression_effects(
            expression,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
    }
}

fn validate_initializer_effects(
    initializer: &HirInitializer,
    source: usize,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    match initializer {
        HirInitializer::None => {}
        HirInitializer::Expr(expression) => validate_expression_effects(
            expression,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirInitializer::List(elements) => {
            for element in elements {
                validate_initializer_effects(
                    element,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
    }
}

fn validate_expression_effects(
    expression: &HirExpr,
    source: usize,
    types: &TypeTable,
    effects: &HashMap<SymbolId, FunctionEffects>,
    symbols: &SymbolTable,
    prelude_scope: ScopeId,
    reports: &mut Vec<(usize, SemanticMessage, Span)>,
) {
    match &expression.kind {
        HirExprKind::Call { args, .. } => {
            for index in 0..args.len() {
                if !expression_contains_pointer_value(&args[index], types) {
                    continue;
                }
                let later_release = args[index + 1..].iter().any(|later| {
                    expression_may_release(later, types, effects, symbols, prelude_scope)
                });
                if later_release {
                    reports.push((
                        source,
                        SemanticMessage::EvaluationOrderMayInvalidate,
                        args[index + 1].span,
                    ));
                    break;
                }
            }
            for argument in args {
                validate_expression_effects(
                    argument,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::HeapIndex { base, index, .. } => {
            if expression_may_release(index, types, effects, symbols, prelude_scope) {
                reports.push((
                    source,
                    SemanticMessage::HeapIndexExpressionMayInvalidate,
                    index.span,
                ));
            }
            validate_expression_effects(
                base,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                index,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::MemoryReallocate { pointer, count, .. } => {
            if expression_may_release(count, types, effects, symbols, prelude_scope) {
                reports.push((
                    source,
                    SemanticMessage::ReallocationCountMayInvalidate,
                    count.span,
                ));
            }
            validate_expression_effects(
                pointer,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                count,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::Unary { operand, .. }
        | HirExprKind::Convert { value: operand, .. }
        | HirExprKind::PointerAddress { operand }
        | HirExprKind::PointerValue { operand }
        | HirExprKind::Member { base: operand, .. }
        | HirExprKind::Parenthesized { inner: operand } => validate_expression_effects(
            operand,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::Binary { left, right, .. } => {
            validate_expression_effects(
                left,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                right,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::Index { base, index } => {
            validate_expression_effects(
                base,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                index,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::InitializerList { elements } => {
            for element in elements {
                validate_expression_effects(
                    element,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::NamedInitializer { fields, .. } => {
            for (_, initializer) in fields {
                validate_initializer_effects(
                    initializer,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::MemoryAllocate { count, .. } => validate_expression_effects(
            count,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::FileWritePath { path, content } => {
            validate_expression_effects(
                path,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                content,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileInit
        | HirExprKind::FileModeConstant { .. }
        | HirExprKind::FileStatusConstant { .. }
        | HirExprKind::DynamicStringCreate => {}
        HirExprKind::DynamicStringAppend { string, text } => {
            validate_expression_effects(
                string,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                text,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::DynamicStringView { string } => {
            validate_expression_effects(
                string,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::DynamicStringLength { string }
        | HirExprKind::DynamicStringCapacity { string }
        | HirExprKind::DynamicStringClear { string }
        | HirExprKind::DynamicStringFree { string } => validate_expression_effects(
            string,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::DynamicStringReserve { string, requested } => {
            validate_expression_effects(
                string,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                requested,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::DynamicStringCompare { left, right } => {
            validate_expression_effects(
                left,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                right,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileOpen { resource, path, .. } => {
            validate_expression_effects(
                resource,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                path,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileClose { resource } => validate_expression_effects(
            resource,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::FileWrite {
            resource,
            content,
            progress,
        } => {
            validate_expression_effects(
                resource,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                content,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                progress,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileExists { path, exists } => {
            validate_expression_effects(
                path,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                exists,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileSize { resource, size } => {
            validate_expression_effects(
                resource,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                size,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileRead {
            resource,
            destination,
            requested,
            completed,
        } => {
            validate_expression_effects(
                resource,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                destination,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                requested,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                completed,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileEnd { resource, end } => {
            validate_expression_effects(
                resource,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                end,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::FileReadPath { path, destination } => {
            validate_expression_effects(
                path,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                destination,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::InputLine { destination } => {
            validate_expression_effects(
                destination,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::MathConstant { .. } | HirExprKind::MathStatusConstant { .. } => {}
        HirExprKind::MathCall { args, .. } | HirExprKind::MathTryCall { args, .. } => {
            for argument in args {
                validate_expression_effects(
                    argument,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::ExternalCall { args, .. } => {
            for argument in args {
                validate_expression_effects(
                    argument,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::DynamicArrayCreate { capacity, .. } => validate_expression_effects(
            capacity,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::DynamicArrayAppend { array, value, .. } => {
            validate_expression_effects(
                array,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                value,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::DynamicArrayLength { array } | HirExprKind::DynamicArrayCapacity { array } => {
            validate_expression_effects(
                array,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            )
        }
        HirExprKind::DynamicArrayResize {
            array,
            length,
            fill,
            ..
        } => {
            validate_expression_effects(
                array,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                length,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                fill,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::DynamicArrayFree { array, .. } => validate_expression_effects(
            array,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::DynamicArrayIndex { array, index, .. } => {
            validate_expression_effects(
                array,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
            validate_expression_effects(
                index,
                source,
                types,
                effects,
                symbols,
                prelude_scope,
                reports,
            );
        }
        HirExprKind::MemorySize { pointer, .. } => validate_expression_effects(
            pointer,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::MemoryCopy {
            destination,
            destination_offset,
            source: copy_source,
            source_offset,
            count,
            ..
        }
        | HirExprKind::MemoryMove {
            destination,
            destination_offset,
            source: copy_source,
            source_offset,
            count,
            ..
        } => {
            for part in [
                destination.as_ref(),
                destination_offset.as_ref(),
                copy_source.as_ref(),
                source_offset.as_ref(),
                count.as_ref(),
            ] {
                validate_expression_effects(
                    part,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::MemoryFill {
            destination,
            offset,
            count,
            value,
            ..
        } => {
            for part in [
                destination.as_ref(),
                offset.as_ref(),
                count.as_ref(),
                value.as_ref(),
            ] {
                validate_expression_effects(
                    part,
                    source,
                    types,
                    effects,
                    symbols,
                    prelude_scope,
                    reports,
                );
            }
        }
        HirExprKind::MemoryFree { pointer } => validate_expression_effects(
            pointer,
            source,
            types,
            effects,
            symbols,
            prelude_scope,
            reports,
        ),
        HirExprKind::Error
        | HirExprKind::IntegerLiteral { .. }
        | HirExprKind::FloatLiteral { .. }
        | HirExprKind::BooleanLiteral { .. }
        | HirExprKind::CharacterLiteral { .. }
        | HirExprKind::StringLiteral { .. }
        | HirExprKind::Null
        | HirExprKind::Identifier { .. } => {}
    }
}

fn expression_contains_call(expression: &HirExpr) -> bool {
    match &expression.kind {
        HirExprKind::Call { .. } | HirExprKind::ExternalCall { .. } => true,
        HirExprKind::MathCall { args, .. } | HirExprKind::MathTryCall { args, .. } => {
            args.iter().any(expression_contains_call)
        }
        HirExprKind::Unary { operand, .. } => expression_contains_call(operand),
        HirExprKind::Binary { left, right, .. } => {
            expression_contains_call(left) || expression_contains_call(right)
        }
        HirExprKind::Convert { value, .. } => expression_contains_call(value),
        HirExprKind::PointerAddress { operand } | HirExprKind::PointerValue { operand } => {
            expression_contains_call(operand)
        }
        HirExprKind::Index { base, index } | HirExprKind::HeapIndex { base, index, .. } => {
            expression_contains_call(base) || expression_contains_call(index)
        }
        HirExprKind::Member { base, .. } => expression_contains_call(base),
        HirExprKind::InitializerList { elements } => elements.iter().any(expression_contains_call),
        HirExprKind::NamedInitializer { fields, .. } => fields
            .iter()
            .any(|(_, initializer)| initializer_contains_call(initializer)),
        HirExprKind::MemoryAllocate { count, .. } => expression_contains_call(count),
        HirExprKind::MemoryReallocate { pointer, count, .. } => {
            expression_contains_call(pointer) || expression_contains_call(count)
        }
        HirExprKind::MemoryFree { pointer } => expression_contains_call(pointer),
        HirExprKind::Parenthesized { inner } => expression_contains_call(inner),
        _ => false,
    }
}

fn initializer_contains_call(initializer: &HirInitializer) -> bool {
    match initializer {
        HirInitializer::None => false,
        HirInitializer::Expr(expression) => expression_contains_call(expression),
        HirInitializer::List(elements) => elements.iter().any(initializer_contains_call),
    }
}

fn entity_span(item: &ast::Item) -> Span {
    match item {
        ast::Item::Include(include) => include.span,
        ast::Item::Struct(structure) => structure.span,
        ast::Item::Function(function) => function.span,
        ast::Item::Prototype(prototype) => prototype.span,
        ast::Item::ExternalBlock(block) => block.span,
    }
}

fn ast_statement_span(statement: &ast::Stmt) -> Span {
    match statement {
        ast::Stmt::Block(block) => block.span,
        ast::Stmt::Define(define) => define.span,
        ast::Stmt::Assign(assign) => assign.span,
        ast::Stmt::Display(display) => display.span,
        ast::Stmt::Return(ret) => ret.span,
        ast::Stmt::If(statement) => statement.span,
        ast::Stmt::While(statement) => statement.span,
        ast::Stmt::For(statement) => statement.span,
        ast::Stmt::DoWhile(statement) => statement.span,
        ast::Stmt::SimplifiedLoop(statement) => statement.span,
        ast::Stmt::Break(statement) => statement.span,
        ast::Stmt::Continue(statement) => statement.span,
        ast::Stmt::Expression(expression) => expression.span(),
    }
}

fn is_context_literal(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::IntegerLiteral { .. } | ast::Expr::FloatLiteral { .. } => true,
        ast::Expr::Unary { operand, .. } => is_context_literal(operand),
        ast::Expr::Parenthesized { inner, .. } => is_context_literal(inner),
        _ => false,
    }
}

fn is_null_literal(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::NullLiteral { .. } => true,
        ast::Expr::Parenthesized { inner, .. } => is_null_literal(inner),
        _ => false,
    }
}
