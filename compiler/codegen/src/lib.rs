//! Deterministic C17 backend for E Language (M05).
//!
//! The backend consumes typed HIR produced by `ec-semantic`. It never
//! re-parses source text and never reconstructs types from identifiers.
//!
//! Supported lowering: primitive, pointer, array and structure types; functions
//! and calls; arithmetic, comparisons and short-circuit logic with checked
//! runtime helpers; control flow; explicit conversions; the ELib Prelude;
//! display; strings; Unicode characters; contextual null pointers with mandatory
//! null guards; the compiler-assisted `elib.memory` allocation/release runtime;
//! and the approved entry-point forms without arguments.
//!
//! Deferred (reported as backend errors rather than silently miscompiled):
//! general unresolved includes, pointer fields, pointer arrays, pointer
//! arithmetic/indexing, dynamic arrays, dynamic strings, general generics and
//! file I/O.

mod hash;
mod runtime;

pub use hash::sha256_hex;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ec_diagnostics::{Locale, SourceFile};
use ec_lexer::{lex_str, LanguageMode};
use ec_parser::parse;
use ec_semantic::{
    analyze_without_prelude, validate_prelude, HirBlock, HirDefine, HirElseBranch, HirExpr,
    HirExprKind, HirExternalFunction, HirFor, HirForInitializer, HirFunction, HirIf, HirProgram,
    HirStmt, HirWhile, SemanticOutput, SymbolId, SymbolKind, SymbolTable,
};
use ec_types::{Primitive, TypeId, TypeKind, TypeTable, NATIVE_SIZE_BYTES};

use runtime::{
    collection_runtime, extended_memory_runtime, file_runtime, input_runtime, math_core_runtime,
    math_decimal_runtime, memory_runtime, runtime_preamble, string_runtime,
};

/// Conservative cumulative local/temporary storage per generated function.
/// Windows' default 1 MiB stack remains the tightest supported target.
const MAX_FUNCTION_STORAGE_BYTES: usize = 256 * 1024;

/// Upper bound on generated C text per translation unit.
pub(crate) const MAX_GENERATED_C_BYTES: usize = 64 * 1024 * 1024;

/// Test-configurable resource limits. Production uses [`CodegenLimits::default`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct CodegenLimits {
    pub(crate) generated_c_bytes: usize,
    pub(crate) function_storage_bytes: usize,
}

impl Default for CodegenLimits {
    fn default() -> Self {
        Self {
            generated_c_bytes: MAX_GENERATED_C_BYTES,
            function_storage_bytes: MAX_FUNCTION_STORAGE_BYTES,
        }
    }
}

/// A UTF-8 text buffer with a hard byte limit and sticky overflow state.
///
/// Formatting is written directly into this buffer, so no large intermediate
/// string is constructed before the budget is checked. Exceeding the limit is
/// a controlled failure; a truncated buffer is never returned as success.
#[derive(Debug)]
struct BoundedText {
    text: String,
    limit: usize,
    overflow: bool,
}

impl BoundedText {
    fn new(limit: usize) -> Self {
        Self {
            text: String::new(),
            limit,
            overflow: false,
        }
    }

    fn push_str(&mut self, text: &str) -> Result<(), BackendError> {
        if self.overflow {
            return Err(Self::limit_error(self.limit));
        }
        let next = self.text.len().checked_add(text.len());
        if next.map_or(true, |bytes| bytes > self.limit) {
            self.overflow = true;
            return Err(Self::limit_error(self.limit));
        }
        self.text.push_str(text);
        Ok(())
    }

    fn push_fmt(&mut self, args: std::fmt::Arguments<'_>) -> Result<(), BackendError> {
        use std::fmt::Write;
        if self.overflow {
            return Err(Self::limit_error(self.limit));
        }
        self.write_fmt(args)
            .map_err(|_| Self::limit_error(self.limit))
    }

    fn finish(self) -> Result<String, BackendError> {
        if self.overflow {
            Err(Self::limit_error(self.limit))
        } else {
            Ok(self.text)
        }
    }

    fn limit_error(limit: usize) -> BackendError {
        BackendError::new(
            "E-C0010",
            format!("generated C exceeds the compiler limit of {limit} bytes"),
        )
    }
}

impl std::fmt::Write for BoundedText {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        if self.overflow {
            return Err(std::fmt::Error);
        }
        let next = self.text.len().checked_add(text.len());
        if next.map_or(true, |bytes| bytes > self.limit) {
            self.overflow = true;
            return Err(std::fmt::Error);
        }
        self.text.push_str(text);
        Ok(())
    }
}

/// A deterministic backend failure. Codes are stable and distinct from
/// lexical, syntax, semantic and runtime codes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendError {
    pub code: &'static str,
    pub message: String,
}

impl BackendError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for BackendError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "error[{}]: {}", self.code, self.message)
    }
}

impl std::error::Error for BackendError {}

/// The analyzed ELib Prelude, compiled from actual E source.
#[derive(Debug)]
pub struct PreludeProgram {
    /// Typed HIR, symbol table and types for `elib/prelude/arithmetic.e`.
    pub output: SemanticOutput,
    /// Source file for `#line` directives and runtime locations.
    pub source: SourceFile,
}

impl PreludeProgram {
    /// Validate metadata and analyze the bundled Prelude source without
    /// recursively injecting the Prelude into itself.
    pub fn load() -> Result<Self, BackendError> {
        validate_prelude().map_err(|message| {
            BackendError::new(
                "E-C0007",
                format!("ELib Prelude metadata validation failed: {message}"),
            )
        })?;
        let text = include_str!("../../../elib/prelude/arithmetic.e");
        let lexed = lex_str(text);
        if lexed.diagnostics.has_errors() {
            return Err(BackendError::new(
                "E-C0007",
                "ELib Prelude source has lexical errors",
            ));
        }
        let locale = lexed.diagnostic_locale;
        let parsed = parse(text, lexed.tokens, lexed.mode, locale);
        if parsed.diagnostics.has_errors() {
            return Err(BackendError::new(
                "E-C0007",
                "ELib Prelude source has syntax errors",
            ));
        }
        let output = analyze_without_prelude(&parsed.program, locale);
        if output.diagnostics.has_errors() {
            return Err(BackendError::new(
                "E-C0007",
                "ELib Prelude source has semantic errors",
            ));
        }
        Ok(Self {
            output,
            source: SourceFile::new("elib/prelude/arithmetic.e", text),
        })
    }
}

/// Inputs for C generation.
#[derive(Debug)]
pub struct CodegenInput<'a> {
    /// Checked typed HIR for the user program.
    pub program: &'a HirProgram,
    /// Symbol table matching `program`.
    pub symbols: &'a SymbolTable,
    /// Type table matching `program`.
    pub types: &'a TypeTable,
    /// Analyzed Prelude implementation.
    pub prelude: &'a PreludeProgram,
    /// Root source file used for `#line` directives and fallback locations.
    pub source: &'a SourceFile,
    /// Project source map indexed by `HirFunction::source_index`.
    pub sources: Option<&'a [SourceFile]>,
    /// Trusted native headers emitted as `#include "..."` before external declarations.
    pub native_headers: &'a [String],
}

/// Generated C translation unit and its native dependency manifest.
#[derive(Debug, Clone)]
pub struct GeneratedC {
    pub c_source: String,
    /// Native headers required by the generated translation unit.
    pub dependencies: Vec<&'static str>,
    /// Native libraries required by the generated translation unit.
    pub link_libraries: Vec<&'static str>,
    /// Whether the source defines the EC entry point.
    pub has_entry_point: bool,
    /// Whether the entry point declares command-line arguments.
    pub entry_point_has_parameters: bool,
}

/// One module-specific C17 unit for the experimental separate backend.
#[derive(Debug, Clone)]
pub struct SeparateModuleC {
    pub identity: String,
    pub header_name: String,
    pub header_source: String,
    pub c_source: String,
}

/// Multi-unit C17 output for the experimental separate backend.
#[derive(Debug, Clone)]
pub struct SeparateC {
    pub types_header_source: String,
    pub runtime_header_source: String,
    pub runtime_source: String,
    pub entry_source: String,
    pub modules: Vec<SeparateModuleC>,
    pub link_libraries: Vec<&'static str>,
    pub has_entry_point: bool,
    pub entry_point_has_parameters: bool,
}

/// Generate deterministic C17 for a checked program.
pub fn generate(input: CodegenInput<'_>) -> Result<GeneratedC, BackendError> {
    generate_with_limits(input, CodegenLimits::default())
}

/// Generate multi-unit C17 for the approved internal separate backend.
pub fn generate_separate(input: CodegenInput<'_>) -> Result<SeparateC, BackendError> {
    generate_separate_with_limits(input, CodegenLimits::default())
}

fn generate_separate_with_limits(
    input: CodegenInput<'_>,
    limits: CodegenLimits,
) -> Result<SeparateC, BackendError> {
    if let Some(include) = input.program.includes.first() {
        return Err(BackendError::new(
            "E-C0001",
            format!(
                "unresolved include `{}`; native compilation requires include resolution",
                include.path
            ),
        ));
    }
    let entry_points: Vec<&HirFunction> = input
        .program
        .functions
        .iter()
        .filter(|function| function.is_entry_point)
        .collect();
    if entry_points.len() > 1 {
        return Err(BackendError::new(
            "E-C0008",
            "more than one entry point cannot be lowered to a native executable",
        ));
    }
    let mut generator = Generator::new(input, limits, true);
    generator.build_name_maps()?;
    generator.render_separate(entry_points.first().copied())
}

/// Generate with explicit resource limits. Used by regression tests to
/// exercise the same production code paths with small budgets.
pub(crate) fn generate_with_limits(
    input: CodegenInput<'_>,
    limits: CodegenLimits,
) -> Result<GeneratedC, BackendError> {
    if let Some(include) = input.program.includes.first() {
        return Err(BackendError::new(
            "E-C0001",
            format!(
                "unresolved include `{}`; native compilation requires include resolution",
                include.path
            ),
        ));
    }
    let entry_points: Vec<&HirFunction> = input
        .program
        .functions
        .iter()
        .filter(|function| function.is_entry_point)
        .collect();
    if entry_points.len() > 1 {
        return Err(BackendError::new(
            "E-C0008",
            "more than one entry point cannot be lowered to a native executable",
        ));
    }
    let mut generator = Generator::new(input, limits, false);
    generator.build_name_maps()?;
    let generated = generator.render(entry_points.first().copied())?;
    if generated.c_source.len() > limits.generated_c_bytes {
        return Err(BackendError::new(
            "E-C0010",
            format!(
                "generated C is {} bytes; the compiler limit is {} bytes",
                generated.c_source.len(),
                limits.generated_c_bytes
            ),
        ));
    }
    Ok(generated)
}

struct Generator<'a> {
    input: CodegenInput<'a>,
    limits: CodegenLimits,
    user_functions: HashMap<SymbolId, String>,
    prelude_functions: HashMap<SymbolId, String>,
    prelude_exports: HashMap<String, String>,
    dependencies: BTreeSet<&'static str>,
    uses_memory: bool,
    uses_collection: bool,
    uses_file: bool,
    uses_string: bool,
    uses_input: bool,
    uses_math_core: bool,
    uses_math_decimal: bool,
    external_functions: HashMap<SymbolId, &'a HirExternalFunction>,
    separate_mode: bool,
}

impl<'a> Generator<'a> {
    fn new(input: CodegenInput<'a>, limits: CodegenLimits, separate_mode: bool) -> Self {
        let uses_collection =
            input.program.modules.iter().any(|module| {
                module.canonical == ec_semantic::collection::COLLECTION_MODULE_CANONICAL
            });
        let uses_file = input
            .program
            .modules
            .iter()
            .any(|module| module.canonical == ec_semantic::FILE_MODULE_CANONICAL);
        let uses_input = input
            .program
            .modules
            .iter()
            .any(|module| module.canonical == ec_semantic::input::INPUT_MODULE_CANONICAL);
        let uses_math_core = input.program.math_core;
        let uses_math_decimal = input.program.math_decimal;
        let uses_string = input
            .program
            .modules
            .iter()
            .any(|module| module.canonical == ec_semantic::STRING_MODULE_CANONICAL)
            || input
                .program
                .modules
                .iter()
                .any(|module| module.canonical == ec_semantic::FILE_MODULE_CANONICAL)
            || uses_input;
        let uses_memory = uses_collection
            || uses_string
            || input
                .program
                .modules
                .iter()
                .any(|module| module.canonical == ec_semantic::MEMORY_MODULE_CANONICAL);
        let mut dependencies = BTreeSet::new();
        for dependency in [
            "stdint.h",
            "stddef.h",
            "stdio.h",
            "stdlib.h",
            "stdbool.h",
            "inttypes.h",
            "limits.h",
            "float.h",
        ] {
            dependencies.insert(dependency);
        }
        if uses_memory || uses_collection || uses_file || uses_string {
            dependencies.insert("string.h");
        }
        let external_functions = input
            .program
            .external_functions
            .iter()
            .map(|function| (function.symbol, function))
            .collect();
        Self {
            input,
            limits,
            user_functions: HashMap::new(),
            prelude_functions: HashMap::new(),
            prelude_exports: HashMap::new(),
            dependencies,
            uses_memory,
            uses_collection,
            uses_file,
            uses_string,
            uses_input,
            uses_math_core,
            uses_math_decimal,
            external_functions,
            separate_mode,
        }
    }

    fn build_name_maps(&mut self) -> Result<(), BackendError> {
        let mut module_hashes: HashMap<String, String> = HashMap::new();
        let mut generated_names: HashMap<String, SymbolId> = HashMap::new();
        for function in &self.input.program.functions {
            let name = if function.is_entry_point {
                "main".to_string()
            } else if !self.separate_mode {
                format!(
                    "ec_fn_{}_{}",
                    sanitize_identifier(&function.name),
                    function.symbol.index()
                )
            } else {
                let identity = normalize_module_identity(&function.module)?;
                let digest = sha256_hex(identity.as_bytes());
                let short = digest[..12].to_string();
                if let Some(existing) = module_hashes.get(&short) {
                    if existing != &identity {
                        return Err(BackendError::new(
                            "E-C0012",
                            format!(
                                "module identity hash collision between `{existing}` and `{identity}`"
                            ),
                        ));
                    }
                } else {
                    module_hashes.insert(short.clone(), identity);
                }
                let kind = if function.is_public { "f" } else { "p" };
                format!(
                    "ec_m_{short}_{}_{kind}",
                    sanitize_identifier(&function.name)
                )
            };
            if self.separate_mode && !function.is_entry_point {
                if let Some(existing) = generated_names.get(&name) {
                    if existing != &function.symbol {
                        return Err(BackendError::new(
                            "E-C0013",
                            format!("generated symbol collision for `{name}`"),
                        ));
                    }
                } else {
                    generated_names.insert(name.clone(), function.symbol);
                }
            }
            self.user_functions.insert(function.symbol, name);
        }

        for function in &self.input.prelude.output.program.functions {
            let canonical = ec_semantic::PRELUDE_EXPORTS
                .iter()
                .find(|export| export.french == function.name)
                .map(|export| export.canonical.to_string());
            let name = match &canonical {
                Some(canonical) => format!("ec_prelude_{}", canonical_suffix(canonical)),
                None => format!(
                    "ec_prelude_internal_{}_{}",
                    sanitize_identifier(&function.name),
                    function.symbol.index()
                ),
            };
            self.prelude_functions.insert(function.symbol, name.clone());
            if let Some(canonical) = canonical {
                self.prelude_exports.insert(canonical, name);
            }
        }

        for export in ec_semantic::PRELUDE_EXPORTS {
            if !self.prelude_exports.contains_key(export.canonical) {
                return Err(BackendError::new(
                    "E-C0007",
                    format!(
                        "ELib Prelude export `{}` has no compiled implementation",
                        export.canonical
                    ),
                ));
            }
        }
        Ok(())
    }

    fn render_separate(
        &mut self,
        entry_point: Option<&HirFunction>,
    ) -> Result<SeparateC, BackendError> {
        if let Some(entry) = entry_point {
            if !entry.params.is_empty() {
                return Err(BackendError::new(
                    "E-C0003",
                    "entry-point command-line arguments are not lowered yet; use `principal()`/`main()` without parameters",
                ));
            }
        }

        let mut blocks: Vec<String> = vec![runtime_preamble(self.input.program.language)];
        if self.uses_memory {
            blocks.push(memory_runtime(self.input.program.language).to_string());
            blocks.push(extended_memory_runtime().to_string());
        }
        if self.uses_string {
            blocks.push(string_runtime().to_string());
        }
        if self.uses_input {
            blocks.push(input_runtime().to_string());
        }
        if self.uses_math_core {
            blocks.push(math_core_runtime().to_string());
        }
        if self.uses_math_decimal {
            blocks.push(math_decimal_runtime().to_string());
        }
        if self.uses_collection {
            blocks.push(collection_runtime().to_string());
        }
        if self.uses_file {
            blocks.push(file_runtime().to_string());
        }
        let mut type_parts = String::new();
        let mut function_text = String::new();
        for block in blocks {
            let (types, functions) = split_runtime_block(&block);
            type_parts.push_str(&types);
            if !types.ends_with('\n') {
                type_parts.push('\n');
            }
            function_text.push_str(&functions);
        }

        let mut types_header = BoundedText::new(self.limits.generated_c_bytes);
        types_header.push_str("/* Generated by the E Language compiler (ec). Do not edit. */\n")?;
        types_header.push_str("/* Internal shared representation header. */\n")?;
        types_header.push_str("#ifndef EC_TYPES_H\n#define EC_TYPES_H\n\n")?;
        for dependency in &self.dependencies {
            types_header.push_fmt(format_args!("#include <{dependency}>\n"))?;
        }
        for native in self.input.native_headers {
            if native.contains('"') || native.contains('\n') || native.contains('\r') {
                return Err(BackendError::new(
                    "E-C0011",
                    "native header path cannot be represented in a C include directive",
                ));
            }
            types_header.push_fmt(format_args!("#include \"{native}\"\n"))?;
        }
        types_header.push_str("\n")?;
        self.render_structures(&mut types_header)?;
        types_header.push_str("\n/* Native external declarations. */\n")?;
        let mut emitted_external = HashSet::new();
        for function in &self.input.program.external_functions {
            if !emitted_external.insert(function.native_symbol.clone()) {
                continue;
            }
            let return_type = self.c_type(self.input.types, function.return_type)?;
            types_header.push_fmt(format_args!(
                "extern {return_type} {}(",
                function.native_symbol
            ))?;
            if function.params.is_empty() {
                types_header.push_str("void")?;
            } else {
                for (index, param) in function.params.iter().enumerate() {
                    if index > 0 {
                        types_header.push_str(", ")?;
                    }
                    types_header.push_str(&self.c_type(self.input.types, param.ty)?)?;
                }
            }
            types_header.push_str(");\n")?;
        }
        types_header.push_str("\n#endif\n")?;

        let mut runtime_header = BoundedText::new(self.limits.generated_c_bytes);
        runtime_header
            .push_str("/* Generated by the E Language compiler (ec). Do not edit. */\n")?;
        runtime_header.push_str("/* Internal runtime interface. */\n")?;
        runtime_header.push_str("#ifndef EC_RUNTIME_H\n#define EC_RUNTIME_H\n\n")?;
        runtime_header.push_str("#include \"ec_types.h\"\n\n")?;
        runtime_header.push_str(&type_parts)?;
        runtime_header.push_str(&runtime_prototypes(&function_text))?;
        runtime_header.push_str(&macro_runtime_prototypes(&function_text))?;
        for function in &self.input.prelude.output.program.functions {
            let name = self
                .prelude_functions
                .get(&function.symbol)
                .ok_or_else(|| BackendError::new("E-C0006", "missing Prelude symbol"))?;
            self.prototype(
                &mut runtime_header,
                function,
                name,
                &self.input.prelude.output.symbols,
                &self.input.prelude.output.types,
            )?;
        }
        runtime_header.push_str("\n#endif\n")?;

        let mut module_headers: BTreeMap<String, String> = BTreeMap::new();
        for function in &self.input.program.functions {
            if function.is_entry_point {
                continue;
            }
            let identity = normalize_module_identity(&function.module)?;
            let digest = sha256_hex(identity.as_bytes());
            module_headers
                .entry(identity)
                .or_insert_with(|| format!("EC_MODULE_{}_H", digest[..12].to_uppercase()));
        }

        let mut runtime = BoundedText::new(self.limits.generated_c_bytes);
        runtime.push_str("#include \"ec_runtime.h\"\n\n")?;
        runtime.push_str("#undef EC_RUNTIME_FN\n#define EC_RUNTIME_FN\n")?;
        runtime.push_str(&function_text)?;
        runtime.push_str("\n/* Prelude definitions. */\n")?;
        for function in &self.input.prelude.output.program.functions {
            let name = self.prelude_functions[&function.symbol].clone();
            self.definition(
                &mut runtime,
                function,
                &name,
                &self.input.prelude.output.symbols,
                &self.input.prelude.output.types,
                &self.input.prelude.source,
                true,
            )?;
            runtime.push_str("\n")?;
        }

        let mut grouped: BTreeMap<String, Vec<&HirFunction>> = BTreeMap::new();
        for function in &self.input.program.functions {
            if function.is_entry_point {
                continue;
            }
            grouped
                .entry(normalize_module_identity(&function.module)?)
                .or_default()
                .push(function);
        }
        let mut modules = Vec::with_capacity(grouped.len());
        let mut module_header_names: Vec<String> = grouped
            .keys()
            .map(|identity| {
                let digest = sha256_hex(identity.as_bytes());
                format!("ec_module_{}.h", &digest[..12])
            })
            .collect();
        module_header_names.sort();
        for (identity, functions) in grouped {
            let digest = sha256_hex(identity.as_bytes());
            let short = &digest[..12];
            let header_name = format!("ec_module_{short}.h");
            let guard = module_headers
                .get(&identity)
                .cloned()
                .unwrap_or_else(|| format!("EC_MODULE_{}_H", short.to_uppercase()));
            module_header_names.push(header_name.clone());
            let mut header = BoundedText::new(self.limits.generated_c_bytes);
            header.push_str("/* Generated by the E Language compiler (ec). Do not edit. */\n")?;
            header.push_str("/* Internal module interface. */\n")?;
            header.push_fmt(format_args!("#ifndef {guard}\n#define {guard}\n\n"))?;
            header.push_str("#include \"ec_types.h\"\n#include \"ec_runtime.h\"\n\n")?;
            for function in &functions {
                if !function.is_public {
                    continue;
                }
                let name = self.user_functions[&function.symbol].clone();
                self.prototype(
                    &mut header,
                    function,
                    &name,
                    self.input.symbols,
                    self.input.types,
                )?;
            }
            header.push_str("\n#endif\n")?;

            let mut module = BoundedText::new(self.limits.generated_c_bytes);
            for interface in &module_header_names {
                module.push_fmt(format_args!("#include \"{interface}\"\n"))?;
            }
            module.push_str("\n")?;
            for function in &functions {
                if function.is_public {
                    continue;
                }
                let name = self.user_functions[&function.symbol].clone();
                self.prototype(
                    &mut module,
                    function,
                    &name,
                    self.input.symbols,
                    self.input.types,
                )?;
            }
            for function in functions {
                let name = self.user_functions[&function.symbol].clone();
                self.definition(
                    &mut module,
                    function,
                    &name,
                    self.input.symbols,
                    self.input.types,
                    self.function_source(function),
                    false,
                )?;
                module.push_str("\n")?;
            }
            modules.push(SeparateModuleC {
                identity,
                header_name: header_name.clone(),
                header_source: header.finish()?,
                c_source: module.finish()?,
            });
        }

        let mut entry = BoundedText::new(self.limits.generated_c_bytes);
        entry.push_str("/* Generated by the E Language compiler (ec). Do not edit. */\n")?;
        entry.push_str("/* Dedicated executable entry unit. */\n")?;
        entry.push_str("#include \"ec_types.h\"\n#include \"ec_runtime.h\"\n")?;
        for header_name in &module_header_names {
            entry.push_fmt(format_args!("#include \"{header_name}\"\n"))?;
        }
        entry.push_str("\n")?;
        if let Some(function) = entry_point {
            let entry_identity = normalize_module_identity(&function.module)?;
            for candidate in &self.input.program.functions {
                if candidate.is_entry_point
                    || candidate.is_public
                    || normalize_module_identity(&candidate.module)? != entry_identity
                {
                    continue;
                }
                let name = self.user_functions[&candidate.symbol].clone();
                self.prototype(
                    &mut entry,
                    candidate,
                    &name,
                    self.input.symbols,
                    self.input.types,
                )?;
            }
            let name = self.user_functions[&function.symbol].clone();
            self.definition(
                &mut entry,
                function,
                &name,
                self.input.symbols,
                self.input.types,
                self.function_source(function),
                false,
            )?;
        }

        let types_header_source = types_header.finish()?;
        let runtime_header_source = runtime_header.finish()?;
        let runtime_source = runtime.finish()?;
        let entry_source = entry.finish()?;
        if types_header_source.len() > self.limits.generated_c_bytes
            || runtime_header_source.len() > self.limits.generated_c_bytes
            || runtime_source.len() > self.limits.generated_c_bytes
            || entry_source.len() > self.limits.generated_c_bytes
        {
            return Err(BackendError::new(
                "E-C0010",
                "generated separate-compilation unit exceeds the compiler limit",
            ));
        }
        Ok(SeparateC {
            types_header_source,
            runtime_header_source,
            runtime_source,
            entry_source,
            modules,
            link_libraries: if self.uses_math_decimal {
                vec!["m"]
            } else {
                Vec::new()
            },
            has_entry_point: entry_point.is_some(),
            entry_point_has_parameters: entry_point
                .map(|function| !function.params.is_empty())
                .unwrap_or(false),
        })
    }

    fn render(&mut self, entry_point: Option<&HirFunction>) -> Result<GeneratedC, BackendError> {
        if let Some(entry) = entry_point {
            if !entry.params.is_empty() {
                return Err(BackendError::new(
                    "E-C0003",
                    "entry-point command-line arguments are not lowered yet; use `principal()`/`main()` without parameters",
                ));
            }
        }

        let mut out = BoundedText::new(self.limits.generated_c_bytes);
        out.push_str("/* Generated by the E Language compiler (ec). Do not edit. */\n")?;
        out.push_str("/* Source locations are mapped with #line directives. */\n")?;
        out.push_fmt(format_args!(
            "/* EC language: {} */\n",
            self.input.program.language.tag()
        ))?;
        for dependency in &self.dependencies {
            out.push_fmt(format_args!("#include <{dependency}>\n"))?;
        }
        for header in self.input.native_headers {
            if header.contains('"') || header.contains('\n') || header.contains('\r') {
                return Err(BackendError::new(
                    "E-C0011",
                    "native header path cannot be represented in a C include directive",
                ));
            }
            out.push_fmt(format_args!("#include \"{header}\"\n"))?;
        }
        out.push_str("\n")?;
        out.push_str(&runtime_preamble(self.input.program.language))?;
        if self.uses_memory {
            out.push_str(&memory_runtime(self.input.program.language))?;
            out.push_str(extended_memory_runtime())?;
        }
        if self.uses_string {
            out.push_str(string_runtime())?;
        }
        if self.uses_input {
            out.push_str(input_runtime())?;
        }
        if self.uses_math_core {
            out.push_str(math_core_runtime())?;
        }
        if self.uses_math_decimal {
            out.push_str(math_decimal_runtime())?;
        }
        if self.uses_collection {
            out.push_str(collection_runtime())?;
        }
        if self.uses_file {
            out.push_str(file_runtime())?;
        }
        out.push_str("\n")?;
        self.render_structures(&mut out)?;

        let mut emitted_external = HashSet::new();
        for function in &self.input.program.external_functions {
            if !emitted_external.insert(function.native_symbol.clone()) {
                continue;
            }
            let return_type = self.c_type(self.input.types, function.return_type)?;
            out.push_fmt(format_args!(
                "extern {return_type} {}(",
                function.native_symbol
            ))?;
            if function.params.is_empty() {
                out.push_str("void")?;
            } else {
                for (index, param) in function.params.iter().enumerate() {
                    if index > 0 {
                        out.push_str(", ")?;
                    }
                    out.push_str(&self.c_type(self.input.types, param.ty)?)?;
                }
            }
            out.push_str(");\n")?;
        }
        if !emitted_external.is_empty() {
            out.push_str("\n")?;
        }

        // Prototypes: prelude first, then user functions (including main).
        for function in &self.input.prelude.output.program.functions {
            let name = self
                .prelude_functions
                .get(&function.symbol)
                .ok_or_else(|| BackendError::new("E-C0006", "missing Prelude symbol"))?;
            self.prototype(
                &mut out,
                function,
                name,
                &self.input.prelude.output.symbols,
                &self.input.prelude.output.types,
            )?;
        }
        for function in &self.input.program.functions {
            let name = self
                .user_functions
                .get(&function.symbol)
                .ok_or_else(|| BackendError::new("E-C0006", "missing function symbol"))?;
            if function.is_entry_point {
                out.push_str("int main(void);\n")?;
            } else {
                self.prototype(
                    &mut out,
                    function,
                    name,
                    self.input.symbols,
                    self.input.types,
                )?;
            }
        }
        out.push_str("\n")?;

        for function in &self.input.prelude.output.program.functions {
            let name = self.prelude_functions[&function.symbol].clone();
            self.definition(
                &mut out,
                function,
                &name,
                &self.input.prelude.output.symbols,
                &self.input.prelude.output.types,
                &self.input.prelude.source,
                true,
            )?;
            out.push_str("\n")?;
        }
        for function in &self.input.program.functions {
            let name = self.user_functions[&function.symbol].clone();
            self.definition(
                &mut out,
                function,
                &name,
                self.input.symbols,
                self.input.types,
                self.function_source(function),
                false,
            )?;
            out.push_str("\n")?;
        }

        Ok(GeneratedC {
            c_source: out.finish()?,
            dependencies: self.dependencies.iter().copied().collect(),
            link_libraries: if self.uses_math_decimal {
                vec!["m"]
            } else {
                Vec::new()
            },
            has_entry_point: entry_point.is_some(),
            entry_point_has_parameters: entry_point
                .map(|function| !function.params.is_empty())
                .unwrap_or(false),
        })
    }

    fn function_source(&self, function: &HirFunction) -> &SourceFile {
        self.input
            .sources
            .and_then(|sources| sources.get(function.source_index))
            .unwrap_or(self.input.source)
    }

    fn write_signature(
        out: &mut BoundedText,
        return_type: &str,
        c_name: &str,
        params: &[String],
    ) -> Result<(), BackendError> {
        out.push_str(return_type)?;
        out.push_str(" ")?;
        out.push_str(c_name)?;
        out.push_str("(")?;
        if params.is_empty() {
            out.push_str("void")?;
        } else {
            for (index, param) in params.iter().enumerate() {
                if index != 0 {
                    out.push_str(", ")?;
                }
                out.push_str(param)?;
            }
        }
        out.push_str(")")
    }

    fn prototype(
        &self,
        out: &mut BoundedText,
        function: &HirFunction,
        c_name: &str,
        symbols: &SymbolTable,
        types: &TypeTable,
    ) -> Result<(), BackendError> {
        let return_type = if function.is_entry_point {
            "int".to_string()
        } else {
            self.c_type(types, function.return_type)?
        };
        let params = self.parameters(function, symbols, types)?;
        Self::write_signature(out, &return_type, c_name, &params)?;
        out.push_str(";\n")
    }

    #[allow(clippy::too_many_arguments)]
    fn definition(
        &self,
        out: &mut BoundedText,
        function: &HirFunction,
        c_name: &str,
        symbols: &SymbolTable,
        types: &TypeTable,
        source: &SourceFile,
        prelude: bool,
    ) -> Result<(), BackendError> {
        let return_type = if function.is_entry_point {
            "int".to_string()
        } else {
            self.c_type(types, function.return_type)?
        };
        let params = self.parameters(function, symbols, types)?;

        out.push_fmt(format_args!(
            "#line {} \"{}\"\n",
            source.line_col(function.span.start).0,
            c_string_contents(source.name())
        ))?;
        out.push_fmt(format_args!(
            "/* EC function: {} */\n",
            comment_text(&function.name)
        ))?;
        Self::write_signature(out, &return_type, c_name, &params)?;
        out.push_str(" {\n")?;

        let mut writer = FunctionWriter::new(
            self,
            symbols,
            types,
            source,
            function.is_entry_point,
            prelude,
            out,
        );
        writer.reserve_parameters(function)?;
        if function.is_entry_point {
            writer.push_line("ec_init_runtime();");
        }
        for param in &function.params {
            writer.push_fmt_line(format_args!("(void){};", writer.variable(param.symbol)));
        }
        writer.lower_function_body(&function.body)?;
        writer.push_line("}");
        if writer.overflow || writer.out.overflow {
            return Err(BackendError::new(
                "E-C0010",
                format!(
                    "generated C for function `{}` exceeds the compiler limit of {} bytes",
                    function.name, self.limits.generated_c_bytes
                ),
            ));
        }
        Ok(())
    }

    fn parameters(
        &self,
        function: &HirFunction,
        symbols: &SymbolTable,
        types: &TypeTable,
    ) -> Result<Vec<String>, BackendError> {
        let mut params = Vec::new();
        for param in &function.params {
            if !symbols
                .symbol(param.symbol)
                .map(|symbol| symbol.kind == SymbolKind::Parameter)
                .unwrap_or(false)
            {
                return Err(BackendError::new(
                    "E-C0006",
                    "parameter symbol is missing from the symbol table",
                ));
            }
            params.push(format!(
                "{} ec_v_{}",
                self.c_type(types, param.ty)?,
                param.symbol.index()
            ));
        }
        Ok(params)
    }

    fn render_structures(&self, out: &mut BoundedText) -> Result<(), BackendError> {
        // Forward typedefs make self-references and mutually recursive pointer
        // fields visible before complete definitions are emitted.
        let mut structure_names: HashMap<String, u32> = HashMap::new();
        for structure in self.input.types.structures() {
            let name = if self.separate_mode {
                structure_c_name(&structure.name)
            } else {
                format!(
                    "ec_struct_{}_{}",
                    structure.id.index(),
                    sanitize_identifier(&structure.name)
                )
            };
            if let Some(existing) =
                structure_names.insert(name.clone(), structure.id.index() as u32)
            {
                if existing != structure.id.index() as u32 {
                    return Err(BackendError::new(
                        "E-C0014",
                        format!("generated structure name collision for `{name}`"),
                    ));
                }
            }
            out.push_fmt(format_args!("typedef struct {name} {name};\n"))?;
        }
        out.push_str("\n")?;

        let mut emitted = HashSet::new();
        let mut visiting = HashSet::new();
        for structure in self.input.types.structures() {
            let ty = self
                .input
                .types
                .structure_type_id(structure.id)
                .ok_or_else(|| {
                    BackendError::new(
                        "E-C0009",
                        format!("missing type id for structure `{}`", structure.name),
                    )
                })?;
            self.emit_aggregate_type(out, ty, &mut emitted, &mut visiting)?;
        }
        for (ty, _, _) in self.input.types.array_types() {
            self.emit_aggregate_type(out, ty, &mut emitted, &mut visiting)?;
        }
        Ok(())
    }

    fn emit_aggregate_type(
        &self,
        out: &mut BoundedText,
        ty: TypeId,
        emitted: &mut HashSet<TypeId>,
        visiting: &mut HashSet<TypeId>,
    ) -> Result<(), BackendError> {
        if emitted.contains(&ty) {
            return Ok(());
        }
        let Some(kind) = self.input.types.kind(ty) else {
            return Ok(());
        };
        if !matches!(kind, TypeKind::Array(_, _) | TypeKind::Struct(_)) {
            return Ok(());
        }
        if !visiting.insert(ty) {
            return Err(BackendError::new(
                "E-C0009",
                "recursive aggregate layout reached code generation",
            ));
        }
        match kind {
            TypeKind::Array(element, length) => {
                self.emit_aggregate_type(out, element, emitted, visiting)?;
                let layout = self.input.types.native_layout(ty).ok_or_else(|| {
                    BackendError::new(
                        "E-C0009",
                        format!(
                            "cannot compute a native layout for array type {}",
                            ty.index()
                        ),
                    )
                })?;
                let array_name = if self.separate_mode {
                    array_c_name(self.input.types, ty)?
                } else {
                    format!("ec_array_{}", ty.index())
                };
                out.push_fmt(format_args!(
                    "typedef struct {{\n    {} data[{}];\n}} {array_name};\n\n",
                    self.c_type(self.input.types, element)?,
                    length
                ))?;
                out.push_fmt(format_args!(
                    "_Static_assert(sizeof({array_name}) == {}, \"EC array size mismatch\");\n",
                    layout.size
                ))?;
                out.push_fmt(format_args!(
                    "_Static_assert(_Alignof({array_name}) == {}, \"EC array alignment mismatch\");\n",
                    layout.alignment
                ))?;
                out.push_fmt(format_args!(
                    "_Static_assert(offsetof({array_name}, data) == 0, \"EC array data offset mismatch\");\n\n"
                ))?;
            }
            TypeKind::Struct(struct_id) => {
                let structure = self.input.types.structure_info(struct_id).ok_or_else(|| {
                    BackendError::new("E-C0005", "structure definition is missing")
                })?;
                for field in &structure.fields {
                    self.emit_aggregate_type(out, field.ty, emitted, visiting)?;
                }
                let c_name = if self.separate_mode {
                    structure_c_name(&structure.name)
                } else {
                    format!(
                        "ec_struct_{}_{}",
                        structure.id.index(),
                        sanitize_identifier(&structure.name)
                    )
                };
                out.push_fmt(format_args!("struct {c_name} {{\n"))?;
                for (index, field) in structure.fields.iter().enumerate() {
                    out.push_str("    ")?;
                    out.push_str(&self.declarator(
                        self.input.types,
                        field.ty,
                        &c_field_name(index, &field.name),
                    )?)?;
                    out.push_str(";\n")?;
                }
                out.push_str("};\n")?;
                let layout = self
                    .input
                    .types
                    .structure_layout(structure.id)
                    .ok_or_else(|| {
                        BackendError::new(
                            "E-C0009",
                            format!(
                                "cannot compute a native layout for structure `{}`",
                                structure.name
                            ),
                        )
                    })?;
                out.push_fmt(format_args!(
                    "_Static_assert(sizeof({c_name}) == {}, \"EC aggregate layout size mismatch\");\n",
                    layout.size
                ))?;
                out.push_fmt(format_args!(
                    "_Static_assert(_Alignof({c_name}) == {}, \"EC aggregate layout alignment mismatch\");\n",
                    layout.alignment
                ))?;
                let offsets = self
                    .input
                    .types
                    .struct_field_offsets(structure.id)
                    .ok_or_else(|| {
                        BackendError::new(
                            "E-C0009",
                            format!(
                                "cannot compute field offsets for structure `{}`",
                                structure.name
                            ),
                        )
                    })?;
                for (index, field) in structure.fields.iter().enumerate() {
                    out.push_fmt(format_args!(
                        "_Static_assert(offsetof({c_name}, {}) == {}, \"EC aggregate field offset mismatch\");\n",
                        c_field_name(index, &field.name),
                        offsets[index]
                    ))?;
                }
                out.push_str("\n")?;
            }
            _ => {}
        }
        visiting.remove(&ty);
        emitted.insert(ty);
        Ok(())
    }

    fn declarator(
        &self,
        types: &TypeTable,
        ty: TypeId,
        name: &str,
    ) -> Result<String, BackendError> {
        Ok(format!("{} {}", self.c_type(types, ty)?, name))
    }

    fn c_type(&self, types: &TypeTable, ty: TypeId) -> Result<String, BackendError> {
        let rendered = match types.kind(ty) {
            Some(TypeKind::Byte) => "uint8_t".to_string(),
            Some(TypeKind::Short) => "int16_t".to_string(),
            Some(TypeKind::Integer) => "int32_t".to_string(),
            Some(TypeKind::Long) => "int64_t".to_string(),
            Some(TypeKind::Decimal) => "float".to_string(),
            Some(TypeKind::Double) => "double".to_string(),
            Some(TypeKind::Boolean) => "bool".to_string(),
            Some(TypeKind::Character) => "uint32_t".to_string(),
            Some(TypeKind::String) => "ec_string".to_string(),
            Some(TypeKind::File) => "ec_file".to_string(),
            Some(TypeKind::FileMode) => "ec_file_mode".to_string(),
            Some(TypeKind::FileStatus) => "ec_file_status".to_string(),
            Some(TypeKind::MathStatus) => "ec_math_status".to_string(),
            Some(TypeKind::DynamicString) => "ec_dynamic_string".to_string(),
            Some(TypeKind::Void) => "void".to_string(),
            Some(TypeKind::Pointer(target)) => format!("{}*", self.c_type(types, target)?),
            Some(TypeKind::Array(_, _)) => {
                if self.separate_mode {
                    array_c_name(types, ty)?
                } else {
                    format!("ec_array_{}", ty.index())
                }
            }
            Some(TypeKind::DynamicArray(_)) => "ec_dynarray".to_string(),
            Some(TypeKind::Struct(id)) => {
                let structure = types.structure_info(id).ok_or_else(|| {
                    BackendError::new("E-C0005", "structure definition is missing")
                })?;
                if self.separate_mode {
                    structure_c_name(&structure.name)
                } else {
                    format!(
                        "ec_struct_{}_{}",
                        id.index(),
                        sanitize_identifier(&structure.name)
                    )
                }
            }
            Some(TypeKind::Error) | None => {
                return Err(BackendError::new(
                    "E-C0005",
                    "error-recovery type reached code generation",
                ))
            }
        };
        Ok(rendered)
    }
}

struct FunctionWriter<'g, 'a, 'o> {
    generator: &'g Generator<'a>,
    symbols: &'a SymbolTable,
    types: &'a TypeTable,
    source: &'a SourceFile,
    is_entry: bool,
    prelude: bool,
    out: &'o mut BoundedText,
    temp: usize,
    index_temp: usize,
    loop_label: usize,
    local_bytes: usize,
    overflow: bool,
    loops: Vec<ContinueTarget>,
}

enum ContinueTarget {
    Native,
    Label(String),
}

impl<'g, 'a, 'o> FunctionWriter<'g, 'a, 'o> {
    fn new(
        generator: &'g Generator<'a>,
        symbols: &'a SymbolTable,
        types: &'a TypeTable,
        source: &'a SourceFile,
        is_entry: bool,
        prelude: bool,
        out: &'o mut BoundedText,
    ) -> Self {
        Self {
            generator,
            symbols,
            types,
            source,
            is_entry,
            prelude,
            out,
            temp: 0,
            index_temp: 0,
            loop_label: 0,
            local_bytes: 0,
            overflow: false,
            loops: Vec::new(),
        }
    }

    fn push_line(&mut self, line: impl std::fmt::Display) {
        if self.overflow {
            return;
        }
        use std::fmt::Write;
        if writeln!(self.out, "{line}").is_err() {
            self.overflow = true;
        }
    }

    fn push_fmt_line(&mut self, args: std::fmt::Arguments<'_>) {
        if self.overflow {
            return;
        }
        use std::fmt::Write;
        if self
            .out
            .write_fmt(args)
            .and_then(|_| self.out.write_char('\n'))
            .is_err()
        {
            self.overflow = true;
        }
    }

    fn variable(&self, symbol: SymbolId) -> String {
        format!("ec_v_{}", symbol.index())
    }

    fn lower_function_body(&mut self, block: &HirBlock) -> Result<(), BackendError> {
        let (line, _) = self.source.line_col(block.span.start);
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            line,
            c_string_contents(self.source.name())
        ));
        self.lower_reachable_statements(&block.statements)
    }

    fn lower_block(&mut self, block: &HirBlock) -> Result<(), BackendError> {
        let (line, _) = self.source.line_col(block.span.start);
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            line,
            c_string_contents(self.source.name())
        ));
        self.push_line("{");
        self.lower_reachable_statements(&block.statements)?;
        self.push_line("}");
        Ok(())
    }

    fn lower_reachable_statements(&mut self, statements: &[HirStmt]) -> Result<(), BackendError> {
        let mut reachable = true;
        for statement in statements {
            if !reachable {
                break;
            }
            self.lower_statement(statement)?;
            if !ec_semantic::statement_can_complete(statement) {
                reachable = false;
            }
        }
        Ok(())
    }

    fn lower_statement(&mut self, statement: &HirStmt) -> Result<(), BackendError> {
        let span = match statement {
            HirStmt::Block(block) => block.span,
            HirStmt::Define(define) => define.span,
            HirStmt::Assign(assign) => assign.span,
            HirStmt::Display(_) => return self.lower_display_statement(statement),
            HirStmt::Return(ret) => ret.span,
            HirStmt::If(statement) => statement.span,
            HirStmt::While(statement) => statement.span,
            HirStmt::For(statement) => statement.span,
            HirStmt::DoWhile(statement) => statement.span,
            HirStmt::SimplifiedLoop(statement) => statement.span,
            HirStmt::Break(statement) => statement.span,
            HirStmt::Continue(statement) => statement.span,
            HirStmt::Expression(expression) => expression.span,
        };
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            self.source.line_col(span.start).0,
            c_string_contents(self.source.name())
        ));
        match statement {
            HirStmt::Block(block) => self.lower_block(block),
            HirStmt::Define(define) => self.lower_define(define),
            HirStmt::Assign(assign) => self.lower_assign(assign),
            HirStmt::Display(_) => unreachable!("display handled before the span match"),
            HirStmt::Return(ret) => self.lower_return(ret),
            HirStmt::If(statement) => self.lower_if(statement),
            HirStmt::While(statement) => self.lower_while(statement),
            HirStmt::For(statement) => self.lower_for(statement),
            HirStmt::DoWhile(statement) => self.lower_do_while(statement),
            HirStmt::SimplifiedLoop(statement) => self.lower_simplified_loop(statement),
            HirStmt::Break(_) => {
                self.push_line("break;");
                Ok(())
            }
            HirStmt::Expression(expression) => {
                let value = self.lower_expr(expression)?;
                if !self.types.is_void(expression.ty) {
                    return Err(BackendError::new(
                        "E-C0005",
                        "non-void expression statement reached code generation",
                    ));
                }
                self.push_line(format!("(void)({value});"));
                Ok(())
            }
            HirStmt::Continue(_) => {
                match self.loops.last() {
                    Some(ContinueTarget::Label(label)) => {
                        let label = label.clone();
                        self.push_fmt_line(format_args!("goto {label};"));
                    }
                    Some(ContinueTarget::Native) => self.push_line("continue;"),
                    None => {
                        return Err(BackendError::new(
                            "E-C0005",
                            "continue reached code generation outside a loop",
                        ))
                    }
                }
                Ok(())
            }
        }
    }

    fn lower_block_contents(&mut self, block: &HirBlock) -> Result<(), BackendError> {
        let (line, _) = self.source.line_col(block.span.start);
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            line,
            c_string_contents(self.source.name())
        ));
        self.lower_reachable_statements(&block.statements)?;
        Ok(())
    }

    fn push_source_line(&mut self, span: ec_diagnostics::Span) {
        let (line, _) = self.source.line_col(span.start);
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            line,
            c_string_contents(self.source.name())
        ));
    }

    fn lower_if(&mut self, statement: &HirIf) -> Result<(), BackendError> {
        self.push_source_line(statement.condition.span);
        let condition = self.lower_expr(&statement.condition)?;
        let boolean = self.types.primitive(Primitive::Boolean);
        let condition = self.spill(condition, boolean)?;
        self.push_fmt_line(format_args!("if ({condition}) {{"));
        self.lower_block_contents(&statement.then_block)?;
        self.push_line("}");
        if let Some(else_branch) = &statement.else_branch {
            self.push_line("else {");
            match else_branch {
                HirElseBranch::Block(block) => self.lower_block_contents(block)?,
                HirElseBranch::If(nested) => self.lower_if(nested)?,
            }
            self.push_line("}");
        }
        Ok(())
    }

    fn lower_while(&mut self, statement: &HirWhile) -> Result<(), BackendError> {
        self.push_line("for (;;) {");
        self.loops.push(ContinueTarget::Native);
        self.push_source_line(statement.condition.span);
        let condition = self.lower_expr(&statement.condition)?;
        let boolean = self.types.primitive(Primitive::Boolean);
        let condition = self.spill(condition, boolean)?;
        self.push_fmt_line(format_args!("if (!{condition}) break;"));
        self.push_line("{");
        self.lower_block_contents(&statement.body)?;
        self.push_line("}");
        self.loops.pop();
        self.push_line("}");
        Ok(())
    }

    fn lower_do_while(&mut self, statement: &ec_semantic::HirDoWhile) -> Result<(), BackendError> {
        let body_flow = ec_semantic::block_flow(&statement.body);
        if body_flow.returns && !body_flow.normal && !body_flow.breaks && !body_flow.continues {
            self.push_line("{");
            self.lower_block_contents(&statement.body)?;
            self.push_line("}");
            return Ok(());
        }
        let exits_before_condition = !body_flow.normal && !body_flow.continues;
        self.push_line("for (;;) {");
        let label = if body_flow.continues {
            Some(self.next_loop_label())
        } else {
            None
        };
        self.loops.push(match &label {
            Some(label) => ContinueTarget::Label(label.clone()),
            None => ContinueTarget::Native,
        });
        self.push_line("{");
        self.lower_block_contents(&statement.body)?;
        self.push_line("}");
        if exits_before_condition {
            self.loops.pop();
            self.push_line("}");
            return Ok(());
        }
        if let Some(label) = &label {
            self.push_fmt_line(format_args!("{label}: ;"));
        }
        self.push_source_line(statement.condition.span);
        let condition = self.lower_expr(&statement.condition)?;
        let boolean = self.types.primitive(Primitive::Boolean);
        let condition = self.spill(condition, boolean)?;
        self.push_fmt_line(format_args!("if (!{condition}) break;"));
        self.loops.pop();
        self.push_line("}");
        Ok(())
    }

    fn lower_for(&mut self, statement: &HirFor) -> Result<(), BackendError> {
        self.push_line("{");
        if let Some(initializer) = &statement.initializer {
            match initializer {
                HirForInitializer::Define(define) => self.lower_define(define)?,
                HirForInitializer::Assign(assign) => self.lower_assign(assign)?,
            }
        }
        let body_flow = ec_semantic::block_flow(&statement.body);
        self.push_line("for (;;) {");
        let label = if body_flow.continues {
            Some(self.next_loop_label())
        } else {
            None
        };
        self.loops.push(match &label {
            Some(label) => ContinueTarget::Label(label.clone()),
            None => ContinueTarget::Native,
        });
        if let Some(condition) = &statement.condition {
            self.push_source_line(condition.span);
            let condition = self.lower_expr(condition)?;
            let boolean = self.types.primitive(Primitive::Boolean);
            let condition = self.spill(condition, boolean)?;
            self.push_fmt_line(format_args!("if (!{condition}) break;"));
        }
        self.push_line("{");
        self.lower_block_contents(&statement.body)?;
        self.push_line("}");
        let exits_before_update = !body_flow.normal && !body_flow.continues;
        if !exits_before_update {
            if let Some(label) = &label {
                self.push_fmt_line(format_args!("{label}: ;"));
            }
            if let Some(update) = &statement.update {
                self.push_source_line(update.span);
                self.lower_assign(update)?;
            }
        }
        self.loops.pop();
        self.push_line("}");
        self.push_line("}");
        Ok(())
    }

    fn lower_simplified_loop(
        &mut self,
        statement: &ec_semantic::HirSimplifiedLoop,
    ) -> Result<(), BackendError> {
        let suffix = integer_suffix(self.types, statement.counter_ty).ok_or_else(|| {
            BackendError::new("E-C0005", "simplified-loop counter is not an integer type")
        })?;
        let boolean = self.types.primitive(Primitive::Boolean);

        // Capture all range values once, in source order.
        self.push_line("{");
        self.push_source_line(statement.start.span);
        let start = self.lower_expr(&statement.start)?;
        let start = self.spill(start, statement.counter_ty)?;
        self.push_source_line(statement.end.span);
        let end = self.lower_expr(&statement.end)?;
        let end = self.spill(end, statement.counter_ty)?;
        let step = match &statement.step {
            Some(step) => {
                self.push_source_line(step.span);
                let value = self.lower_expr(step)?;
                self.spill(value, statement.counter_ty)?
            }
            None => {
                let name = self.declare_temp(statement.counter_ty)?;
                self.push_fmt_line(format_args!(
                    "{name} = {};",
                    c_integer_literal(1, statement.counter_ty, self.types)?
                ));
                name
            }
        };
        let step_line = statement
            .step
            .as_ref()
            .map(|step| step.span)
            .unwrap_or(statement.loop_span);
        self.push_source_line(step_line);
        self.push_fmt_line(format_args!(
            "{step} = ec_check_step_{suffix}({step}, {}, {});",
            c_source_literal(self.source.name()),
            self.source.line_col(step_line.start).0
        ));

        let ascending = self.declare_temp(boolean)?;
        self.push_fmt_line(format_args!("{ascending} = ({start} <= {end});"));

        let counter = self.variable(statement.counter);
        let counter_c_type = self.generator.c_type(self.types, statement.counter_ty)?;
        let declaration = self
            .generator
            .declarator(self.types, statement.counter_ty, &counter)?;
        self.push_fmt_line(format_args!("{declaration} = {start};"));
        self.push_line("for (;;) {");
        self.push_fmt_line(format_args!(
            "if ({ascending} ? ({counter} > {end}) : ({counter} < {end})) break;"
        ));

        let body_flow = ec_semantic::block_flow(&statement.body);
        let needs_advance = body_flow.normal || body_flow.continues;
        let label = if body_flow.continues {
            Some(self.next_loop_label())
        } else {
            None
        };
        self.loops.push(match &label {
            Some(label) => ContinueTarget::Label(label.clone()),
            None => ContinueTarget::Native,
        });
        self.push_line("{");
        self.lower_block_contents(&statement.body)?;
        self.push_line("}");
        if needs_advance {
            if let Some(label) = &label {
                self.push_fmt_line(format_args!("{label}: ;"));
            }
            self.push_source_line(statement.loop_span);
            self.push_fmt_line(format_args!(
                "if (!ec_step_fits_{suffix}({counter}, {end}, {step}, {ascending})) break;"
            ));
            self.push_fmt_line(format_args!(
                "{counter} = {ascending} ? ({counter_c_type})({counter} + {step}) : ({counter_c_type})({counter} - {step});"
            ));
        }
        self.loops.pop();
        self.push_line("}");
        self.push_line("}");
        Ok(())
    }

    fn next_loop_label(&mut self) -> String {
        let label = format!("ec_loop_continue_{}", self.loop_label);
        self.loop_label += 1;
        label
    }

    fn lower_display_statement(&mut self, statement: &HirStmt) -> Result<(), BackendError> {
        let HirStmt::Display(expression) = statement else {
            unreachable!("only display statements reach this helper");
        };
        self.push_fmt_line(format_args!(
            "#line {} \"{}\"",
            self.source.line_col(expression.span.start).0,
            c_string_contents(self.source.name())
        ));
        self.lower_display(expression)
    }

    fn lower_define(&mut self, define: &HirDefine) -> Result<(), BackendError> {
        if self.generator.c_type(self.types, define.ty)? == "void" {
            return Err(BackendError::new(
                "E-C0005",
                "void variables cannot be lowered",
            ));
        }
        let name = self.variable(define.symbol);
        self.reserve_type(define.ty, &format!("variable `{}`", define.name))?;
        let declaration = self.generator.declarator(self.types, define.ty, &name)?;
        match &define.initializer {
            ec_semantic::HirInitializer::None => {
                self.push_fmt_line(format_args!("{declaration} = {{0}};"));
            }
            ec_semantic::HirInitializer::Expr(value) => {
                self.push_source_line(value.span);
                let value = self.lower_expr(value)?;
                self.push_fmt_line(format_args!("{declaration} = {value};"));
            }
            ec_semantic::HirInitializer::List(elements) => {
                // C17 does not guarantee initializer-list evaluation order.
                // Zero-initialize the storage, then materialize every element
                // left-to-right as an ordinary assignment.
                self.push_fmt_line(format_args!("{declaration} = {{0}};"));
                self.lower_initializer_into(&name, define.ty, elements)?;
            }
        }
        self.push_fmt_line(format_args!("(void){name};"));
        Ok(())
    }

    fn declare_zero_initialized_temp(&mut self, ty: TypeId) -> Result<String, BackendError> {
        self.reserve_type(ty, "named initializer temporary")?;
        let name = format!("ec_t_{}", self.temp);
        self.temp += 1;
        let declaration = self.generator.declarator(self.types, ty, &name)?;
        self.push_fmt_line(format_args!("{declaration} = {{0}};"));
        Ok(name)
    }

    fn lower_named_initializer_into(
        &mut self,
        target: &str,
        struct_id: ec_types::StructId,
        fields: &[(usize, ec_semantic::HirInitializer)],
    ) -> Result<(), BackendError> {
        let structure = self
            .types
            .structure_info(struct_id)
            .ok_or_else(|| BackendError::new("E-C0005", "structure definition is missing"))?;
        let field_info = structure.fields.clone();
        for (index, initializer) in fields {
            let field = field_info.get(*index).ok_or_else(|| {
                BackendError::new("E-C0005", "named initializer field index is invalid")
            })?;
            let field_target = format!("({target}).{}", c_field_name(*index, &field.name));
            self.lower_initializer_element(&field_target, field.ty, initializer)?;
        }
        Ok(())
    }

    fn lower_initializer_into(
        &mut self,
        target: &str,
        ty: TypeId,
        elements: &[ec_semantic::HirInitializer],
    ) -> Result<(), BackendError> {
        match self.types.kind(ty) {
            Some(TypeKind::Array(element, length)) => {
                if elements.len() != length {
                    return Err(BackendError::new(
                        "E-C0005",
                        "array initializer length mismatch reached code generation",
                    ));
                }
                for (index, initializer) in elements.iter().enumerate() {
                    let element_target = format!("({target}).data[{index}]");
                    self.lower_initializer_element(&element_target, element, initializer)?;
                }
            }
            Some(TypeKind::Struct(struct_id)) => {
                let fields = self
                    .types
                    .structure_info(struct_id)
                    .map(|structure| structure.fields.clone())
                    .ok_or_else(|| {
                        BackendError::new("E-C0005", "structure definition is missing")
                    })?;
                if elements.len() != fields.len() {
                    return Err(BackendError::new(
                        "E-C0005",
                        "structure initializer field mismatch reached code generation",
                    ));
                }
                for (index, (field, initializer)) in fields.iter().zip(elements).enumerate() {
                    let field_target = format!("({target}).{}", c_field_name(index, &field.name));
                    self.lower_initializer_element(&field_target, field.ty, initializer)?;
                }
            }
            _ => {
                return Err(BackendError::new(
                    "E-C0005",
                    "initializer list applied to a non-aggregate type",
                ))
            }
        }
        Ok(())
    }

    fn lower_initializer_element(
        &mut self,
        target: &str,
        ty: TypeId,
        initializer: &ec_semantic::HirInitializer,
    ) -> Result<(), BackendError> {
        match initializer {
            ec_semantic::HirInitializer::None => Ok(()),
            ec_semantic::HirInitializer::Expr(value) => {
                self.push_source_line(value.span);
                let value = self.lower_expr(value)?;
                self.push_fmt_line(format_args!("{target} = {value};"));
                Ok(())
            }
            ec_semantic::HirInitializer::List(elements) => {
                self.lower_initializer_into(target, ty, elements)
            }
        }
    }

    fn lower_assign(&mut self, assign: &ec_semantic::HirAssign) -> Result<(), BackendError> {
        match &assign.target {
            ec_semantic::HirAssignTarget::Variable { symbol, .. } => {
                let name = match symbol {
                    Some(symbol) => self.variable(*symbol),
                    None => {
                        return Err(BackendError::new(
                            "E-C0006",
                            "assignment target has no resolved symbol",
                        ))
                    }
                };
                let value = self.lower_expr(&assign.value)?;
                self.push_fmt_line(format_args!("{name} = {value};"));
            }
            ec_semantic::HirAssignTarget::PointerValue { operand, span, .. } => {
                // Resolve and null-check the destination before evaluating the
                // RHS so a failing destination cannot trigger later side effects.
                let target = self.lower_pointer_deref(operand, *span)?;
                let value = self.lower_expr(&assign.value)?;
                self.push_line(format!("{target} = {value};"));
            }
            ec_semantic::HirAssignTarget::Expression { expression, .. } => {
                let target = self.lower_lvalue(expression)?;
                let value = self.lower_expr(&assign.value)?;
                self.push_fmt_line(format_args!("{target} = {value};"));
            }
        }
        Ok(())
    }

    fn lower_display(&mut self, expression: &HirExpr) -> Result<(), BackendError> {
        if self.types.is_dynamic_string(expression.ty) {
            let target = self.lower_lvalue(expression)?;
            self.push_fmt_line(format_args!(
                "ec_display_dynamic_string(&({target}), {}, {});",
                c_source_literal(self.source.name()),
                self.source.line_col(expression.span.start).0
            ));
            return Ok(());
        }
        let value = self.lower_expr(expression)?;
        let helper = match self.types.kind(expression.ty) {
            Some(TypeKind::Byte) => "ec_display_u8",
            Some(TypeKind::Short) => "ec_display_i16",
            Some(TypeKind::Integer) => "ec_display_i32",
            Some(TypeKind::Long) => "ec_display_i64",
            Some(TypeKind::Decimal) => "ec_display_f32",
            Some(TypeKind::Double) => "ec_display_f64",
            Some(TypeKind::Boolean) => "ec_display_bool",
            Some(TypeKind::Character) => "ec_display_char",
            Some(TypeKind::String) => "ec_display_string",
            _ => {
                return Err(BackendError::new(
                    "E-C0005",
                    "non-displayable value reached code generation",
                ))
            }
        };
        self.push_fmt_line(format_args!("{helper}({value});"));
        Ok(())
    }

    fn lower_return(&mut self, ret: &ec_semantic::HirReturn) -> Result<(), BackendError> {
        if let Some(expression) = &ret.value {
            let value = self.lower_expr(expression)?;
            if self.is_entry {
                self.push_fmt_line(format_args!("return (int)({value});"));
            } else {
                self.push_fmt_line(format_args!("return {value};"));
            }
        } else {
            self.push_line("return;");
        }
        Ok(())
    }

    fn lower_expr(&mut self, expression: &HirExpr) -> Result<String, BackendError> {
        match &expression.kind {
            HirExprKind::Error => Err(BackendError::new(
                "E-C0005",
                "error-recovery expression reached code generation",
            )),
            HirExprKind::IntegerLiteral { value, .. } => {
                Ok(c_integer_literal(*value, expression.ty, self.types)?)
            }
            HirExprKind::FloatLiteral { value, .. } => {
                Ok(c_float_literal(*value, expression.ty, self.types)?)
            }
            HirExprKind::BooleanLiteral { value } => Ok(if *value {
                "true".to_string()
            } else {
                "false".to_string()
            }),
            HirExprKind::CharacterLiteral { value } => Ok(format!("((uint32_t){})", *value as u32)),
            HirExprKind::StringLiteral { value } => {
                if value
                    .len()
                    .checked_mul(4)
                    .map_or(true, |escaped| escaped > MAX_GENERATED_C_BYTES)
                {
                    return Err(BackendError::new(
                        "E-C0010",
                        "string literal expansion exceeds the generated-C limit",
                    ));
                }
                Ok(c_string_literal(value))
            }
            HirExprKind::Null => Ok("NULL".to_string()),
            HirExprKind::Identifier { symbol, .. } => symbol
                .map(|symbol| self.variable(symbol))
                .ok_or_else(|| BackendError::new("E-C0006", "unresolved identifier")),
            HirExprKind::Parenthesized { inner } => self.lower_expr(inner),
            HirExprKind::Unary { op, operand } => {
                let value = self.lower_expr(operand)?;
                let value = self.spill(value, operand.ty)?;
                match op {
                    HirUnaryOp::Plus => Ok(value),
                    HirUnaryOp::Not => Ok(format!("(!{value})")),
                    HirUnaryOp::Negate => {
                        if self.types.is_float(expression.ty) {
                            Ok(format!("(-{value})"))
                        } else if let Some(suffix) = integer_suffix(self.types, expression.ty) {
                            Ok(format!(
                                "ec_neg_{suffix}({value}, {}, {})",
                                c_source_literal(self.source.name()),
                                self.source.line_col(expression.span.start).0
                            ))
                        } else {
                            Err(BackendError::new("E-C0005", "invalid unary negation type"))
                        }
                    }
                }
            }
            HirExprKind::Binary { op, left, right } => match op {
                HirBinaryOp::LogicalAnd | HirBinaryOp::LogicalOr => {
                    let left_value = self.lower_expr(left)?;
                    let left_value = self.spill(left_value, left.ty)?;
                    let result = self.declare_temp(expression.ty)?;
                    self.push_fmt_line(format_args!("{result} = {left_value};"));
                    if matches!(op, HirBinaryOp::LogicalAnd) {
                        self.push_fmt_line(format_args!("if ({result}) {{"));
                    } else {
                        self.push_fmt_line(format_args!("if (!{result}) {{"));
                    }
                    let right_value = self.lower_expr(right)?;
                    self.push_fmt_line(format_args!("{result} = {right_value};"));
                    self.push_line("}");
                    Ok(result)
                }
                HirBinaryOp::Equal
                | HirBinaryOp::NotEqual
                | HirBinaryOp::Less
                | HirBinaryOp::LessEqual
                | HirBinaryOp::Greater
                | HirBinaryOp::GreaterEqual => {
                    let left_value = self.lower_expr(left)?;
                    let left_value = self.spill(left_value, left.ty)?;
                    let right_value = self.lower_expr(right)?;
                    let right_value = self.spill(right_value, right.ty)?;
                    let operator = match op {
                        HirBinaryOp::Equal => "==",
                        HirBinaryOp::NotEqual => "!=",
                        HirBinaryOp::Less => "<",
                        HirBinaryOp::LessEqual => "<=",
                        HirBinaryOp::Greater => ">",
                        HirBinaryOp::GreaterEqual => ">=",
                        _ => unreachable!(),
                    };
                    Ok(format!("({left_value} {operator} {right_value})"))
                }
                _ => {
                    let left_value = self.lower_expr(left)?;
                    let left_value = self.spill(left_value, left.ty)?;
                    let right_value = self.lower_expr(right)?;
                    let right_value = self.spill(right_value, right.ty)?;
                    self.lower_binary(
                        *op,
                        expression.ty,
                        &left_value,
                        &right_value,
                        expression.span,
                    )
                }
            },
            HirExprKind::ExternalCall { symbol, args } => {
                let function = self
                    .generator
                    .external_functions
                    .get(symbol)
                    .ok_or_else(|| {
                        BackendError::new("E-C0005", "missing external function declaration")
                    })?;
                let mut lowered = Vec::with_capacity(args.len());
                for argument in args {
                    let value = self.lower_expr(argument)?;
                    lowered.push(self.spill(value, argument.ty)?);
                }
                Ok(format!(
                    "{}({})",
                    function.native_symbol,
                    lowered.join(", ")
                ))
            }
            HirExprKind::Call { symbol, args } => {
                let mut values = Vec::with_capacity(args.len());
                for argument in args {
                    let value = self.lower_expr(argument)?;
                    values.push(self.spill(value, argument.ty)?);
                }
                let symbol = symbol.ok_or_else(|| {
                    BackendError::new("E-C0006", "call has no resolved canonical symbol")
                })?;
                let name = self.resolve_call(symbol)?;
                Ok(format!("{name}({})", values.join(", ")))
            }
            HirExprKind::Convert {
                value,
                explicit,
                from,
            } => self.lower_conversion(value, *from, expression.ty, *explicit, expression.span),
            HirExprKind::PointerAddress { operand } => {
                let target = self.lower_lvalue(operand)?;
                if matches!(operand.kind, HirExprKind::Identifier { .. }) {
                    Ok(format!("(&{target})"))
                } else {
                    Ok(format!("(&({target}))"))
                }
            }
            HirExprKind::PointerValue { operand } => {
                self.lower_pointer_deref(operand, expression.span)
            }
            HirExprKind::Index { .. }
            | HirExprKind::HeapIndex { .. }
            | HirExprKind::Member { .. } => self.lower_lvalue(expression),
            HirExprKind::FileWritePath { path, content } => {
                let path_value = self.lower_expr(path)?;
                let path_value = self.spill(path_value, path.ty)?;
                let content_value = self.lower_expr(content)?;
                let content_value = self.spill(content_value, content.ty)?;
                Ok(format!(
                    "ec_file_write_text({path_value}, {content_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileInit => Ok("ec_file_init()".to_string()),
            HirExprKind::FileOpen {
                resource,
                path,
                mode,
            } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                let path_value = self.lower_expr(path)?;
                let path_value = self.spill(path_value, path.ty)?;
                Ok(format!(
                    "ec_file_open({resource_value}, {path_value}, {}, {}, {})",
                    match mode {
                        ec_semantic::file::FileMode::Read => "EC_FILE_MODE_READ",
                        ec_semantic::file::FileMode::Write => "EC_FILE_MODE_WRITE",
                        ec_semantic::file::FileMode::Append => "EC_FILE_MODE_APPEND",
                    },
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileClose { resource } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                Ok(format!(
                    "ec_file_close({resource_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileWrite {
                resource,
                content,
                progress,
            } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                let owned_source = matches!(&content.kind, HirExprKind::DynamicStringView { .. });
                let progress_value = if owned_source {
                    let value = self.lower_expr(progress)?;
                    Some(self.spill(value, progress.ty)?)
                } else {
                    None
                };
                let content_value = self.lower_expr(content)?;
                let content_value = self.spill(content_value, content.ty)?;
                let progress_value = match progress_value {
                    Some(value) => value,
                    None => {
                        let value = self.lower_expr(progress)?;
                        self.spill(value, progress.ty)?
                    }
                };
                Ok(format!(
                    "ec_file_write({resource_value}, {content_value}, {progress_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileExists { path, exists } => {
                let path_value = self.lower_expr(path)?;
                let path_value = self.spill(path_value, path.ty)?;
                let exists_value = self.lower_expr(exists)?;
                let exists_value = self.spill(exists_value, exists.ty)?;
                Ok(format!(
                    "ec_file_exists({path_value}, {exists_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileSize { resource, size } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                let size_value = self.lower_expr(size)?;
                let size_value = self.spill(size_value, size.ty)?;
                Ok(format!(
                    "ec_file_size({resource_value}, {size_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileModeConstant { mode } => Ok(match mode {
                ec_semantic::file::FileMode::Read => "EC_FILE_MODE_READ".to_string(),
                ec_semantic::file::FileMode::Write => "EC_FILE_MODE_WRITE".to_string(),
                ec_semantic::file::FileMode::Append => "EC_FILE_MODE_APPEND".to_string(),
            }),
            HirExprKind::FileStatusConstant { status } => {
                Ok(file_status_macro(*status).to_string())
            }
            HirExprKind::FileRead {
                resource,
                destination,
                requested,
                completed,
            } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                let destination_value = self.lower_expr(destination)?;
                let destination_value = self.spill(destination_value, destination.ty)?;
                let requested_value = self.lower_expr(requested)?;
                let requested_value = self.spill(requested_value, requested.ty)?;
                let completed_value = self.lower_expr(completed)?;
                let completed_value = self.spill(completed_value, completed.ty)?;
                Ok(format!(
                    "ec_file_read({resource_value}, {destination_value}, {requested_value}, {completed_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileEnd { resource, end } => {
                let resource_value = self.lower_expr(resource)?;
                let resource_value = self.spill(resource_value, resource.ty)?;
                let end_value = self.lower_expr(end)?;
                let end_value = self.spill(end_value, end.ty)?;
                Ok(format!(
                    "ec_file_end({resource_value}, {end_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::FileReadPath { path, destination } => {
                let path_value = self.lower_expr(path)?;
                let path_value = self.spill(path_value, path.ty)?;
                let destination_value = self.lower_expr(destination)?;
                let destination_value = self.spill(destination_value, destination.ty)?;
                Ok(format!(
                    "ec_file_read_path_text({path_value}, {destination_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::InputLine { destination } => {
                let destination_value = self.lower_expr(destination)?;
                let destination_value = self.spill(destination_value, destination.ty)?;
                Ok(format!(
                    "ec_input_line({destination_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringView { string } => {
                let target = self.lower_lvalue(string)?;
                Ok(format!(
                    "ec_string_view(&({target}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MathConstant { constant } => Ok(match constant {
                ec_semantic::math::MathConstant::Pi => "3.1415927410125732f".to_string(),
                ec_semantic::math::MathConstant::E => "2.7182817459106445f".to_string(),
            }),
            HirExprKind::MathStatusConstant { status } => Ok(match status {
                ec_semantic::math::MathStatus::Success => "EC_MATH_STATUS_SUCCESS".to_string(),
                ec_semantic::math::MathStatus::DomainError => "EC_MATH_STATUS_DOMAIN".to_string(),
                ec_semantic::math::MathStatus::Overflow => "EC_MATH_STATUS_OVERFLOW".to_string(),
                ec_semantic::math::MathStatus::PoleError => "EC_MATH_STATUS_POLE".to_string(),
                ec_semantic::math::MathStatus::InvalidValue => "EC_MATH_STATUS_INVALID".to_string(),
            }),
            HirExprKind::MathCall { operation, args } => {
                let mut lowered = Vec::with_capacity(args.len());
                for argument in args {
                    let value = self.lower_expr(argument)?;
                    lowered.push(self.spill(value, argument.ty)?);
                }
                let (helper, needs_context) = match operation {
                    ec_semantic::math::MathOperation::Abs => match self.types.kind(expression.ty) {
                        Some(TypeKind::Integer) => ("ec_math_abs_i32", true),
                        Some(TypeKind::Long) => ("ec_math_abs_i64", true),
                        Some(TypeKind::Decimal) => ("ec_math_abs_f32", true),
                        _ => return Err(BackendError::new("E-C0005", "invalid MathAbs type")),
                    },
                    ec_semantic::math::MathOperation::Min => match self.types.kind(expression.ty) {
                        Some(TypeKind::Integer) => ("ec_math_min_i32", false),
                        Some(TypeKind::Long) => ("ec_math_min_i64", false),
                        Some(TypeKind::Decimal) => ("ec_math_min_f32", true),
                        _ => return Err(BackendError::new("E-C0005", "invalid MathMin type")),
                    },
                    ec_semantic::math::MathOperation::Max => match self.types.kind(expression.ty) {
                        Some(TypeKind::Integer) => ("ec_math_max_i32", false),
                        Some(TypeKind::Long) => ("ec_math_max_i64", false),
                        Some(TypeKind::Decimal) => ("ec_math_max_f32", true),
                        _ => return Err(BackendError::new("E-C0005", "invalid MathMax type")),
                    },
                    ec_semantic::math::MathOperation::Pow => ("ec_math_pow_beginner", true),
                    ec_semantic::math::MathOperation::Sqrt => ("ec_math_sqrt_beginner", true),
                    ec_semantic::math::MathOperation::Round => ("ec_math_round_beginner", true),
                    ec_semantic::math::MathOperation::Floor => ("ec_math_floor_beginner", true),
                    ec_semantic::math::MathOperation::Ceil => ("ec_math_ceil_beginner", true),
                    ec_semantic::math::MathOperation::Sin => ("ec_math_sin_beginner", true),
                    ec_semantic::math::MathOperation::Cos => ("ec_math_cos_beginner", true),
                    ec_semantic::math::MathOperation::Tan => ("ec_math_tan_beginner", true),
                    ec_semantic::math::MathOperation::Log => ("ec_math_log_beginner", true),
                    ec_semantic::math::MathOperation::Log10 => ("ec_math_log10_beginner", true),
                    ec_semantic::math::MathOperation::Exp => ("ec_math_exp_beginner", true),
                    _ => {
                        return Err(BackendError::new(
                            "E-C0005",
                            "advanced mathematical operation reached beginner lowering",
                        ))
                    }
                };
                let mut call = format!("{helper}(");
                call.push_str(&lowered.join(", "));
                if needs_context {
                    call.push_str(", ");
                    call.push_str(c_source_literal(self.source.name()).as_str());
                    call.push_str(", ");
                    call.push_str(&self.source.line_col(expression.span.start).0.to_string());
                }
                call.push(')');
                Ok(call)
            }
            HirExprKind::MathTryCall { operation, args } => {
                let mut lowered = Vec::with_capacity(args.len());
                for argument in args {
                    let value = self.lower_expr(argument)?;
                    lowered.push(self.spill(value, argument.ty)?);
                }
                let helper = match operation {
                    ec_semantic::math::MathOperation::TryAbs => match self.types.kind(args[0].ty) {
                        Some(TypeKind::Integer) => "ec_math_try_abs_i32",
                        Some(TypeKind::Long) => "ec_math_try_abs_i64",
                        Some(TypeKind::Decimal) => "ec_math_try_abs_f32",
                        _ => return Err(BackendError::new("E-C0005", "invalid MathTryAbs type")),
                    },
                    ec_semantic::math::MathOperation::TryPow => "ec_math_try_pow",
                    ec_semantic::math::MathOperation::TrySqrt => "ec_math_try_sqrt",
                    ec_semantic::math::MathOperation::TryTan => "ec_math_try_tan",
                    ec_semantic::math::MathOperation::TryLog => "ec_math_try_log",
                    ec_semantic::math::MathOperation::TryLog10 => "ec_math_try_log10",
                    ec_semantic::math::MathOperation::TryExp => "ec_math_try_exp",
                    _ => {
                        return Err(BackendError::new(
                            "E-C0005",
                            "beginner mathematical operation reached advanced lowering",
                        ))
                    }
                };
                Ok(format!(
                    "{helper}({}, {}, {})",
                    lowered.join(", "),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringCreate => Ok("ec_string_create()".to_string()),
            HirExprKind::DynamicStringAppend { string, text } => {
                let target = self.lower_expr(string)?;
                let target = self.spill(target, string.ty)?;
                let text_value = self.lower_expr(text)?;
                let text_value = self.spill(text_value, text.ty)?;
                Ok(format!(
                    "ec_string_append({target}, {text_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringLength { string } => {
                let target = self.lower_lvalue(string)?;
                Ok(format!(
                    "ec_string_length(&({target}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringCapacity { string } => {
                let target = self.lower_lvalue(string)?;
                Ok(format!(
                    "ec_string_capacity(&({target}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringReserve { string, requested } => {
                let target = self.lower_expr(string)?;
                let target = self.spill(target, string.ty)?;
                let requested_value = self.lower_expr(requested)?;
                let requested_value = self.spill(requested_value, requested.ty)?;
                Ok(format!(
                    "ec_string_reserve({target}, {requested_value}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringClear { string } => {
                let target = self.lower_expr(string)?;
                let target = self.spill(target, string.ty)?;
                Ok(format!(
                    "ec_string_clear({target}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringFree { string } => {
                let target = self.lower_expr(string)?;
                let target = self.spill(target, string.ty)?;
                Ok(format!(
                    "ec_string_free({target}, {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicStringCompare { left, right } => {
                let left_value = self.lower_lvalue(left)?;
                let right_value = self.lower_lvalue(right)?;
                Ok(format!(
                    "ec_string_compare(&({left_value}), &({right_value}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicArrayCreate { .. } => Ok("ec_dyn_create()".to_string()),
            HirExprKind::DynamicArrayLength { array } => {
                Ok(format!("({}).length", self.lower_lvalue(array)?))
            }
            HirExprKind::DynamicArrayCapacity { array } => {
                Ok(format!("({}).capacity", self.lower_lvalue(array)?))
            }
            HirExprKind::DynamicArrayAppend {
                array,
                value,
                element_ty,
            } => {
                let array_value = self.lower_expr(array)?;
                let value_value = self.lower_expr(value)?;
                let value_value = self.spill(value_value, *element_ty)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let type_name = self.allocation_type_name(*element_ty);
                let result = format!("ec_t_{}", self.temp);
                self.temp += 1;
                self.push_fmt_line(format_args!(
                    "bool {result} = ec_dyn_append((ec_dynarray*)({array_value}), (const void*)(&{value_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {});",
                    c_source_literal(&type_name),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ));
                Ok(result)
            }
            HirExprKind::DynamicArrayResize {
                array,
                length,
                fill,
                element_ty,
            } => {
                let array_value = self.lower_expr(array)?;
                let length_value = self.lower_expr(length)?;
                let length_value = self.spill(length_value, length.ty)?;
                let fill_value = self.lower_expr(fill)?;
                let fill_value = self.spill(fill_value, *element_ty)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let type_name = self.allocation_type_name(*element_ty);
                let result = format!("ec_t_{}", self.temp);
                self.temp += 1;
                self.push_fmt_line(format_args!(
                    "bool {result} = ec_dyn_resize((ec_dynarray*)({array_value}), (int64_t)({length_value}), (const void*)(&{fill_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {});",
                    c_source_literal(&type_name),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ));
                Ok(result)
            }
            HirExprKind::DynamicArrayFree { array, element_ty } => {
                let array_value = self.lower_expr(array)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let type_name = self.allocation_type_name(*element_ty);
                Ok(format!(
                    "ec_dyn_free((ec_dynarray*)({array_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {})",
                    c_source_literal(&type_name),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::DynamicArrayIndex { .. } => self.lower_lvalue(expression),
            HirExprKind::MemoryAllocate { element_ty, count } => {
                let count_value = self.lower_expr(count)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let type_name = self.allocation_type_name(*element_ty);
                let c_type = self.generator.c_type(self.types, *element_ty)?;
                Ok(format!(
                    "(({c_type}*)ec_memory_allocate((int64_t)({count_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {}))",
                    c_source_literal(&type_name),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MemoryReallocate {
                element_ty,
                pointer,
                count,
            } => {
                let pointer_value = self.lower_expr(pointer)?;
                let pointer_value = self.spill(pointer_value, pointer.ty)?;
                let count_value = self.lower_expr(count)?;
                let count_value = self.spill(count_value, count.ty)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let type_name = self.allocation_type_name(*element_ty);
                let c_type = self.generator.c_type(self.types, *element_ty)?;
                Ok(format!(
                    "(({c_type}*)ec_memory_reallocate((void*)({pointer_value}), (int64_t)({count_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {}))",
                    c_source_literal(&type_name),
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MemoryFree { pointer } => {
                let (pointer_value, tag) = if matches!(pointer.kind, HirExprKind::Null) {
                    ("NULL".to_string(), 0u64)
                } else {
                    let target = self.types.pointer_target(pointer.ty).ok_or_else(|| {
                        BackendError::new("E-C0005", "MemoryFree argument is not a pointer")
                    })?;
                    (self.lower_expr(pointer)?, self.type_tag(target))
                };
                Ok(format!(
                    "ec_memory_free((void*)({pointer_value}), UINT64_C({tag}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MemorySize {
                element_ty,
                pointer,
            } => {
                let pointer_value = self.lower_expr(pointer)?;
                let tag = self.type_tag(*element_ty);
                Ok(format!(
                    "ec_memory_size((void*)({pointer_value}), UINT64_C({tag}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MemoryCopy {
                element_ty,
                destination,
                destination_offset,
                source,
                source_offset,
                count,
            }
            | HirExprKind::MemoryMove {
                element_ty,
                destination,
                destination_offset,
                source,
                source_offset,
                count,
            } => {
                let destination_value = self.lower_expr(destination)?;
                let destination_value = self.spill(destination_value, destination.ty)?;
                let destination_offset_value = self.lower_expr(destination_offset)?;
                let destination_offset_value =
                    self.spill(destination_offset_value, destination_offset.ty)?;
                let source_value = self.lower_expr(source)?;
                let source_value = self.spill(source_value, source.ty)?;
                let source_offset_value = self.lower_expr(source_offset)?;
                let source_offset_value = self.spill(source_offset_value, source_offset.ty)?;
                let count_value = self.lower_expr(count)?;
                let count_value = self.spill(count_value, count.ty)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                let helper = if matches!(expression.kind, HirExprKind::MemoryCopy { .. }) {
                    "ec_memory_copy"
                } else {
                    "ec_memory_move"
                };
                Ok(format!(
                    "{helper}((void*)({destination_value}), (int64_t)({destination_offset_value}), (void*)({source_value}), (int64_t)({source_offset_value}), (int64_t)({count_value}), {size}, {align}, UINT64_C({tag}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::MemoryFill {
                element_ty,
                destination,
                offset,
                count,
                value,
            } => {
                let destination_value = self.lower_expr(destination)?;
                let destination_value = self.spill(destination_value, destination.ty)?;
                let offset_value = self.lower_expr(offset)?;
                let offset_value = self.spill(offset_value, offset.ty)?;
                let count_value = self.lower_expr(count)?;
                let count_value = self.spill(count_value, count.ty)?;
                let value_value = self.lower_expr(value)?;
                let value_value = self.spill(value_value, *element_ty)?;
                let (size, align) = self.allocation_layout(*element_ty)?;
                let tag = self.type_tag(*element_ty);
                Ok(format!(
                    "ec_memory_fill((void*)({destination_value}), (int64_t)({offset_value}), (int64_t)({count_value}), (const void*)(&{value_value}), {size}, {align}, UINT64_C({tag}), {}, {})",
                    c_source_literal(self.source.name()),
                    self.source.line_col(expression.span.start).0
                ))
            }
            HirExprKind::InitializerList { .. } => Err(BackendError::new(
                "E-C0005",
                "initializer lists are only lowered in declarations",
            )),
            HirExprKind::NamedInitializer { struct_id, fields } => {
                let name = self.declare_zero_initialized_temp(expression.ty)?;
                self.lower_named_initializer_into(&name, *struct_id, fields)?;
                Ok(name)
            }
        }
    }

    /// Lower one pointer dereference with a mandatory null guard. The pointer
    /// expression is materialized exactly once before the check, and the check
    /// is emitted as its own statement so later RHS side effects cannot run
    /// before a failing destination is rejected.
    fn lower_pointer_deref(
        &mut self,
        operand: &HirExpr,
        span: ec_diagnostics::Span,
    ) -> Result<String, BackendError> {
        let pointer = self.lower_expr(operand)?;
        let pointer = self.spill(pointer, operand.ty)?;
        self.push_source_line(span);
        self.push_fmt_line(format_args!(
            "(void)ec_null_check((void*){pointer}, {}, {});",
            c_source_literal(self.source.name()),
            self.source.line_col(span.start).0
        ));
        Ok(format!("(*{pointer})"))
    }

    fn lower_dynamic_array_index(
        &mut self,
        array: &HirExpr,
        index: &HirExpr,
        element_ty: TypeId,
        span: ec_diagnostics::Span,
    ) -> Result<String, BackendError> {
        let array_value = self.lower_lvalue(array)?;
        let index_value = self.lower_expr(index)?;
        let index_value = self.spill(index_value, index.ty)?;
        let (size, align) = self.allocation_layout(element_ty)?;
        let tag = self.type_tag(element_ty);
        let c_type = self.generator.c_type(self.types, element_ty)?;
        let type_name = self.allocation_type_name(element_ty);
        let pointer = format!("ec_t_{}", self.temp);
        self.temp += 1;
        self.push_fmt_line(format_args!(
            "{c_type} *{pointer} = ({c_type}*)ec_dyn_index((ec_dynarray*)(&{array_value}), (int64_t)({index_value}), {size}, {align}, UINT64_C({tag}), {}, {}, {});",
            c_source_literal(&type_name),
            c_source_literal(self.source.name()),
            self.source.line_col(span.start).0
        ));
        Ok(format!("(*{pointer})"))
    }

    fn allocation_layout(&self, ty: TypeId) -> Result<(usize, usize), BackendError> {
        let layout = self.types.native_layout(ty).ok_or_else(|| {
            BackendError::new("E-C0005", "allocation element type has no native layout")
        })?;
        if layout.size == 0 || layout.alignment == 0 {
            return Err(BackendError::new(
                "E-C0005",
                "allocation element type has an empty native layout",
            ));
        }
        Ok((layout.size, layout.alignment))
    }

    fn type_tag(&self, ty: TypeId) -> u64 {
        self.types.identity(ty).raw()
    }

    fn allocation_type_name(&self, ty: TypeId) -> String {
        self.allocation_type_name_inner(ty, 0)
    }

    fn allocation_type_name_inner(&self, ty: TypeId, depth: usize) -> String {
        if depth > 64 {
            return "type".to_string();
        }
        match self.types.kind(ty) {
            Some(TypeKind::Byte) => "byte".to_string(),
            Some(TypeKind::Short) => "short".to_string(),
            Some(TypeKind::Integer) => "integer".to_string(),
            Some(TypeKind::Long) => "long".to_string(),
            Some(TypeKind::Decimal) => "decimal".to_string(),
            Some(TypeKind::Double) => "double".to_string(),
            Some(TypeKind::Boolean) => "boolean".to_string(),
            Some(TypeKind::Character) => "character".to_string(),
            Some(TypeKind::String) => "string".to_string(),
            Some(TypeKind::File) => "File".to_string(),
            Some(TypeKind::FileMode) => "FileMode".to_string(),
            Some(TypeKind::FileStatus) => "FileStatus".to_string(),
            Some(TypeKind::MathStatus) => "MathStatus".to_string(),
            Some(TypeKind::DynamicString) => "DynamicString".to_string(),
            Some(TypeKind::Void) => "void".to_string(),
            Some(TypeKind::Struct(id)) => self
                .types
                .structure_info(id)
                .map(|structure| structure.name.clone())
                .unwrap_or_else(|| "struct".to_string()),
            Some(TypeKind::Pointer(target)) => format!(
                "Pointer<{}>",
                self.allocation_type_name_inner(target, depth + 1)
            ),
            Some(TypeKind::Array(element, length)) => format!(
                "{}[{}]",
                self.allocation_type_name_inner(element, depth + 1),
                length
            ),
            Some(TypeKind::DynamicArray(element)) => format!(
                "DynamicArray<{}>",
                self.allocation_type_name_inner(element, depth + 1)
            ),
            Some(TypeKind::Error) | None => "error".to_string(),
        }
    }

    /// Resolve a writable/readable storage location. Index expressions are
    /// evaluated once, checked immediately, and materialized before any later
    /// expression (including an assignment RHS) is evaluated.
    fn lower_lvalue(&mut self, expression: &HirExpr) -> Result<String, BackendError> {
        match &expression.kind {
            HirExprKind::Identifier { .. } => self.lower_expr(expression),
            HirExprKind::Parenthesized { inner } => self.lower_lvalue(inner),
            HirExprKind::PointerValue { operand } => {
                self.lower_pointer_deref(operand, expression.span)
            }
            HirExprKind::HeapIndex {
                base,
                index,
                element_ty,
            } => self.lower_heap_index_storage(base, index, *element_ty, expression.span),
            HirExprKind::DynamicArrayIndex {
                array,
                index,
                element_ty,
            } => self.lower_dynamic_array_index(array, index, *element_ty, expression.span),
            HirExprKind::Index { base, index } => {
                let base_value = if hir_is_lvalue(base) {
                    self.lower_lvalue(base)?
                } else {
                    let value = self.lower_expr(base)?;
                    self.spill(value, base.ty)?
                };
                let (_, length) = self.types.array_info(base.ty).ok_or_else(|| {
                    BackendError::new("E-C0005", "indexed expression is not an array")
                })?;
                let index_ty = index.ty;
                let index_value = self.lower_expr(index)?;
                let index_value = self.spill(index_value, index_ty)?;
                self.reserve_bytes(NATIVE_SIZE_BYTES, "index temporary")?;
                let checked = format!("ec_index_{}", self.index_temp);
                self.index_temp += 1;
                self.push_source_line(index.span);
                self.push_fmt_line(format_args!(
                    "size_t {checked} = ec_check_index((int64_t)({index_value}), (size_t){length}, {}, {});",
                    c_source_literal(self.source.name()),
                    self.source.line_col(index.span.start).0
                ));
                Ok(format!("({base_value}).data[{checked}]"))
            }
            HirExprKind::Member {
                base,
                struct_id,
                field_index,
            } => {
                let base_value = if hir_is_lvalue(base) {
                    self.lower_lvalue(base)?
                } else {
                    let value = self.lower_expr(base)?;
                    self.spill(value, base.ty)?
                };
                let structure = self.types.structure_info(*struct_id).ok_or_else(|| {
                    BackendError::new("E-C0005", "structure definition is missing")
                })?;
                let field = structure
                    .fields
                    .get(*field_index)
                    .ok_or_else(|| BackendError::new("E-C0005", "structure field is missing"))?;
                Ok(format!(
                    "({base_value}).{}",
                    c_field_name(*field_index, &field.name)
                ))
            }
            _ => Err(BackendError::new(
                "E-C0005",
                "expression does not denote a storage location",
            )),
        }
    }

    fn lower_heap_index_storage(
        &mut self,
        base: &HirExpr,
        index: &HirExpr,
        element_ty: TypeId,
        span: ec_diagnostics::Span,
    ) -> Result<String, BackendError> {
        let base_value = if hir_is_lvalue(base) {
            self.lower_lvalue(base)?
        } else {
            self.lower_expr(base)?
        };
        let base_value = self.spill(base_value, base.ty)?;
        let index_ty = index.ty;
        let index_value = self.lower_expr(index)?;
        let index_value = self.spill(index_value, index_ty)?;
        let (size, alignment) = self.allocation_layout(element_ty)?;
        let identity = self.type_tag(element_ty);
        let c_type = self.generator.c_type(self.types, element_ty)?;
        self.reserve_bytes(ec_types::NATIVE_POINTER_BYTES, "heap index pointer")?;
        let checked = format!("ec_heap_index_{}", self.temp);
        self.temp += 1;
        self.push_source_line(span);
        self.push_fmt_line(format_args!(
            "{c_type} *{checked} = ({c_type}*)ec_memory_index((void*)({base_value}), (int64_t)({index_value}), {size}, {alignment}, UINT64_C({identity}), {}, {});",
            c_source_literal(self.source.name()),
            self.source.line_col(span.start).0
        ));
        Ok(format!("(*{checked})"))
    }

    fn lower_binary(
        &self,
        op: HirBinaryOp,
        ty: TypeId,
        left: &str,
        right: &str,
        span: ec_diagnostics::Span,
    ) -> Result<String, BackendError> {
        let suffix = if let Some(suffix) = integer_suffix(self.types, ty) {
            Some(suffix)
        } else if self.types.is_float(ty) {
            Some(float_suffix(self.types, ty)?)
        } else {
            None
        };
        let Some(suffix) = suffix else {
            return Err(BackendError::new(
                "E-C0005",
                "invalid arithmetic result type",
            ));
        };
        let operation = match op {
            HirBinaryOp::Add => "add",
            HirBinaryOp::Subtract => "sub",
            HirBinaryOp::Multiply => "mul",
            HirBinaryOp::Divide => "div",
            HirBinaryOp::Remainder => "rem",
            _ => {
                return Err(BackendError::new(
                    "E-C0005",
                    "non-arithmetic operator reached arithmetic lowering",
                ))
            }
        };
        if self.types.is_float(ty) {
            Ok(format!("ec_{operation}_{suffix}({left}, {right})"))
        } else {
            Ok(format!(
                "ec_{operation}_{suffix}({left}, {right}, {}, {})",
                c_source_literal(self.source.name()),
                self.source.line_col(span.start).0
            ))
        }
    }

    fn lower_conversion(
        &mut self,
        value: &HirExpr,
        from: TypeId,
        target: TypeId,
        explicit: bool,
        span: ec_diagnostics::Span,
    ) -> Result<String, BackendError> {
        let value = self.lower_expr(value)?;
        if from == target {
            return Ok(value);
        }
        let value = self.spill(value, from)?;
        let target_kind = self.types.kind(target);
        let from_kind = self.types.kind(from);
        let location = format!(
            "{}, {}",
            c_source_literal(self.source.name()),
            self.source.line_col(span.start).0
        );

        if self.types.is_float(target) {
            return Ok(format!(
                "(({}){})",
                self.generator.c_type(self.types, target)?,
                value
            ));
        }
        if target_kind == Some(TypeKind::Character) {
            let widened = format!("((int64_t){value})");
            return Ok(format!("ec_convert_i64_to_char({widened}, {location})"));
        }
        if self.types.is_integer(target) {
            if let Some(from_kind) = from_kind {
                if matches!(from_kind, TypeKind::Decimal | TypeKind::Double) {
                    let helper = match target_kind {
                        Some(TypeKind::Byte) => "ec_convert_f64_to_u8",
                        Some(TypeKind::Short) => "ec_convert_f64_to_i16",
                        Some(TypeKind::Integer) => "ec_convert_f64_to_i32",
                        Some(TypeKind::Long) => "ec_convert_f64_to_i64",
                        _ => {
                            return Err(BackendError::new(
                                "E-C0005",
                                "invalid floating conversion target",
                            ))
                        }
                    };
                    return Ok(format!("{helper}((double){value}, {location})"));
                }
                if matches!(
                    from_kind,
                    TypeKind::Byte | TypeKind::Short | TypeKind::Integer | TypeKind::Long
                ) {
                    let widening = integer_rank(target_kind) >= integer_rank(Some(from_kind));
                    if !explicit || widening {
                        return Ok(format!(
                            "(({}){value})",
                            self.generator.c_type(self.types, target)?
                        ));
                    }
                    let helper = match target_kind {
                        Some(TypeKind::Byte) => "ec_convert_i64_to_u8",
                        Some(TypeKind::Short) => "ec_convert_i64_to_i16",
                        Some(TypeKind::Integer) => "ec_convert_i64_to_i32",
                        Some(TypeKind::Long) => "ec_convert_i64_to_i64",
                        _ => {
                            return Err(BackendError::new(
                                "E-C0005",
                                "invalid integer conversion target",
                            ))
                        }
                    };
                    return Ok(format!("{helper}((int64_t){value}, {location})"));
                }
                if from_kind == TypeKind::Character {
                    if matches!(target_kind, Some(TypeKind::Byte | TypeKind::Short)) {
                        let helper = if target_kind == Some(TypeKind::Byte) {
                            "ec_convert_i64_to_u8"
                        } else {
                            "ec_convert_i64_to_i16"
                        };
                        return Ok(format!("{helper}((int64_t){value}, {location})"));
                    }
                    return Ok(format!(
                        "(({}){value})",
                        self.generator.c_type(self.types, target)?
                    ));
                }
            }
        }
        Err(BackendError::new(
            "E-C0005",
            "unsupported conversion reached code generation",
        ))
    }

    fn resolve_call(&self, symbol: SymbolId) -> Result<String, BackendError> {
        let canonical = self.symbols.canonical_symbol(symbol);
        if let Some(name) = self
            .symbols
            .symbol(canonical)
            .map(|symbol| symbol.name.as_str())
        {
            if name.starts_with("elib.prelude.") {
                return self
                    .generator
                    .prelude_exports
                    .get(name)
                    .cloned()
                    .ok_or_else(|| {
                        BackendError::new(
                            "E-C0007",
                            format!("Prelude implementation `{name}` was not emitted"),
                        )
                    });
            }
        }
        let map = if self.prelude {
            &self.generator.prelude_functions
        } else {
            &self.generator.user_functions
        };
        map.get(&canonical)
            .cloned()
            .or_else(|| map.get(&symbol).cloned())
            .ok_or_else(|| BackendError::new("E-C0006", "callee symbol was not emitted"))
    }

    fn reserve_bytes(&mut self, bytes: usize, context: &str) -> Result<(), BackendError> {
        let limit = self.generator.limits.function_storage_bytes;
        let total = self.local_bytes.checked_add(bytes).ok_or_else(|| {
            BackendError::new(
                "E-C0009",
                format!("local storage overflow while reserving {context} (limit {limit} bytes)"),
            )
        })?;
        if total > limit {
            return Err(BackendError::new(
                "E-C0009",
                format!("function local storage exceeds {limit} bytes while reserving {context}"),
            ));
        }
        self.local_bytes = total;
        Ok(())
    }

    fn reserve_type(&mut self, ty: TypeId, context: &str) -> Result<(), BackendError> {
        let size = self.types.aggregate_size(ty).ok_or_else(|| {
            BackendError::new(
                "E-C0005",
                format!("cannot compute native storage for {context}"),
            )
        })?;
        self.reserve_bytes(size, context)
    }

    fn reserve_parameters(&mut self, function: &HirFunction) -> Result<(), BackendError> {
        for parameter in &function.params {
            self.reserve_type(parameter.ty, &format!("parameter `{}`", parameter.name))?;
        }
        Ok(())
    }

    fn declare_temp(&mut self, ty: TypeId) -> Result<String, BackendError> {
        self.reserve_type(ty, "temporary")?;
        let name = format!("ec_t_{}", self.temp);
        self.temp += 1;
        self.push_fmt_line(format_args!(
            "{};",
            self.generator.declarator(self.types, ty, &name)?
        ));
        Ok(name)
    }

    fn spill(&mut self, value: String, ty: TypeId) -> Result<String, BackendError> {
        if self.types.is_void(ty) {
            return Err(BackendError::new(
                "E-C0005",
                "void expression cannot be materialized in a temporary",
            ));
        }
        self.reserve_type(ty, "expression temporary")?;
        let name = format!("ec_t_{}", self.temp);
        self.temp += 1;
        self.push_fmt_line(format_args!(
            "{} = {};",
            self.generator.declarator(self.types, ty, &name)?,
            value
        ));
        Ok(name)
    }
}

fn hir_is_lvalue(expression: &HirExpr) -> bool {
    match &expression.kind {
        HirExprKind::Identifier { .. } | HirExprKind::PointerValue { .. } => true,
        HirExprKind::Index { base, .. } | HirExprKind::Member { base, .. } => hir_is_lvalue(base),
        HirExprKind::HeapIndex { .. } | HirExprKind::DynamicArrayIndex { .. } => true,
        HirExprKind::Parenthesized { inner } => hir_is_lvalue(inner),
        _ => false,
    }
}

fn file_status_macro(status: ec_semantic::file::FileStatus) -> &'static str {
    match status {
        ec_semantic::file::FileStatus::Success => "EC_FILE_STATUS_SUCCESS",
        ec_semantic::file::FileStatus::InvalidPath => "EC_FILE_STATUS_INVALID_PATH",
        ec_semantic::file::FileStatus::NotFound => "EC_FILE_STATUS_NOT_FOUND",
        ec_semantic::file::FileStatus::AccessDenied => "EC_FILE_STATUS_ACCESS_DENIED",
        ec_semantic::file::FileStatus::ResourceExhausted => "EC_FILE_STATUS_RESOURCE_EXHAUSTED",
        ec_semantic::file::FileStatus::IOError => "EC_FILE_STATUS_IO_ERROR",
        ec_semantic::file::FileStatus::CloseError => "EC_FILE_STATUS_CLOSE_ERROR",
        ec_semantic::file::FileStatus::UnsupportedOperation => {
            "EC_FILE_STATUS_UNSUPPORTED_OPERATION"
        }
        ec_semantic::file::FileStatus::InvalidKind => "EC_FILE_STATUS_INVALID_KIND",
        ec_semantic::file::FileStatus::SizeOverflow => "EC_FILE_STATUS_SIZE_OVERFLOW",
        ec_semantic::file::FileStatus::InvalidEncoding => "EC_FILE_STATUS_INVALID_ENCODING",
        ec_semantic::file::FileStatus::RequestTooSmall => "EC_FILE_STATUS_REQUEST_TOO_SMALL",
    }
}

fn c_field_name(index: usize, name: &str) -> String {
    format!("ec_f_{index}_{}", sanitize_identifier(name))
}

fn split_runtime_block(block: &str) -> (String, String) {
    const MARKER: &str = "/* EC_RUNTIME_TYPES_END */";
    match block.find(MARKER) {
        Some(index) => {
            let implementation = index + MARKER.len();
            (
                block[..index].to_string(),
                block[implementation..].to_string(),
            )
        }
        None => (block.to_string(), String::new()),
    }
}

fn runtime_prototypes(function_text: &str) -> String {
    let mut out = String::new();
    let mut pending: Option<String> = None;
    let mut macro_continuation = false;
    let mut guards: Vec<Option<String>> = Vec::new();
    for line in function_text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("#if") {
            guards.push(Some(trimmed.to_string()));
            continue;
        }
        if trimmed.starts_with("#else") || trimmed.starts_with("#elif") {
            if let Some(last) = guards.last_mut() {
                *last = None;
            }
            continue;
        }
        if trimmed.starts_with("#endif") {
            guards.pop();
            continue;
        }
        if macro_continuation {
            macro_continuation = line.trim_end().ends_with('\\');
            continue;
        }
        if trimmed.starts_with("#define") {
            macro_continuation = line.trim_end().ends_with('\\');
            continue;
        }
        if let Some(mut signature) = pending.take() {
            signature.push(' ');
            signature.push_str(line.trim());
            if let Some(brace) = signature.find('{') {
                emit_prototype(&mut out, &signature[..brace], &guards);
            } else if let Some(semicolon) = signature.find(';') {
                emit_prototype(&mut out, &signature[..=semicolon], &guards);
            } else {
                pending = Some(signature);
            }
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("EC_RUNTIME_FN ") else {
            continue;
        };
        if let Some(brace) = rest.find('{') {
            emit_prototype(&mut out, &rest[..brace], &guards);
        } else if let Some(semicolon) = rest.find(';') {
            emit_prototype(&mut out, &rest[..=semicolon], &guards);
        } else {
            pending = Some(rest.to_string());
        }
    }
    out
}

fn emit_prototype(out: &mut String, signature: &str, guards: &[Option<String>]) {
    let guarded = guards.iter().all(Option::is_some);
    if guarded {
        for guard in guards {
            out.push_str(guard.as_deref().unwrap_or_default());
            out.push('\n');
        }
    }
    out.push_str(signature.trim_end());
    if !signature.trim_end().ends_with(';') {
        out.push(';');
    }
    out.push('\n');
    if guarded {
        for _ in guards {
            out.push_str("#endif\n");
        }
    }
}

fn macro_runtime_prototypes(function_text: &str) -> String {
    let mut out = String::new();
    for line in function_text.lines() {
        let trimmed = line.trim();
        if let Some(args) = trimmed
            .strip_prefix("EC_DEFINE_STEP_CHECK(")
            .and_then(|value| value.strip_suffix(')'))
        {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 2 {
                out.push_str(&format!(
                    "{} ec_check_step_{}({} step, const char *file, int line);\n",
                    parts[1], parts[0], parts[1]
                ));
            }
        } else if let Some(args) = trimmed
            .strip_prefix("EC_DEFINE_STEP_FITS(")
            .and_then(|value| value.strip_suffix(')'))
        {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                out.push_str(&format!(
                    "bool ec_step_fits_{}({} current, {} limit, {} step, bool ascending);\n",
                    parts[0], parts[1], parts[1], parts[1]
                ));
            }
        } else if let Some(args) = trimmed
            .strip_prefix("EC_DEFINE_SIGNED_ARITH(")
            .and_then(|value| value.strip_suffix(')'))
        {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 4 {
                for operation in ["add", "sub", "mul"] {
                    out.push_str(&format!(
                        "{} ec_{}_{}({} a, {} b, const char *file, int line);\n",
                        parts[1], operation, parts[0], parts[1], parts[1]
                    ));
                }
            }
        } else if let Some(args) = trimmed
            .strip_prefix("EC_DEFINE_SIGNED_DIV(")
            .and_then(|value| value.strip_suffix(')'))
        {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                for operation in ["div", "rem"] {
                    out.push_str(&format!(
                        "{} ec_{}_{}({} a, {} b, const char *file, int line);\n",
                        parts[1], operation, parts[0], parts[1], parts[1]
                    ));
                }
            }
        } else if let Some(args) = trimmed
            .strip_prefix("EC_DEFINE_SIGNED_NEG(")
            .and_then(|value| value.strip_suffix(')'))
        {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 {
                out.push_str(&format!(
                    "{} ec_neg_{}({} value, const char *file, int line);\n",
                    parts[1], parts[0], parts[1]
                ));
            }
        }
    }
    out
}

fn normalize_module_identity(module: &str) -> Result<String, BackendError> {
    let normalized = module.replace('\\', "/");
    if normalized.is_empty()
        || normalized.starts_with('/')
        || normalized
            .as_bytes()
            .get(1)
            .is_some_and(|byte| *byte == b':')
    {
        return Err(BackendError::new(
            "E-C0012",
            format!("module identity `{module}` is absolute or empty"),
        ));
    }
    let (prefix, rest) = match normalized.strip_prefix("local:") {
        Some(rest) => ("local:", rest.to_string()),
        None => ("", normalized),
    };
    let mut parts = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                return Err(BackendError::new(
                    "E-C0012",
                    format!("module identity `{module}` escapes the project root"),
                ))
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return Err(BackendError::new(
            "E-C0012",
            format!("module identity `{module}` has no path components"),
        ));
    }
    Ok(format!("{prefix}{}", parts.join("/")))
}

fn structure_c_name(name: &str) -> String {
    format!("ec_m_struct_{}", sanitize_identifier(name))
}

fn array_c_name(types: &TypeTable, ty: TypeId) -> Result<String, BackendError> {
    let key = type_identity_key(types, ty)?;
    let digest = sha256_hex(key.as_bytes());
    Ok(format!("ec_m_array_{}", &digest[..12]))
}

fn type_identity_key(types: &TypeTable, ty: TypeId) -> Result<String, BackendError> {
    let kind = types
        .kind(ty)
        .ok_or_else(|| BackendError::new("E-C0005", "missing type identity"))?;
    Ok(match kind {
        TypeKind::Byte => "byte".to_string(),
        TypeKind::Short => "short".to_string(),
        TypeKind::Integer => "integer".to_string(),
        TypeKind::Long => "long".to_string(),
        TypeKind::Character => "character".to_string(),
        TypeKind::Decimal => "decimal".to_string(),
        TypeKind::Double => "double".to_string(),
        TypeKind::Boolean => "boolean".to_string(),
        TypeKind::String => "string".to_string(),
        TypeKind::Void => "void".to_string(),
        TypeKind::File => "file".to_string(),
        TypeKind::FileMode => "file-mode".to_string(),
        TypeKind::FileStatus => "file-status".to_string(),
        TypeKind::MathStatus => "math-status".to_string(),
        TypeKind::DynamicString => "dynamic-string".to_string(),
        TypeKind::Pointer(target) => format!("ptr<{}>", type_identity_key(types, target)?),
        TypeKind::Array(element, length) => {
            format!("array<{};{length}>", type_identity_key(types, element)?)
        }
        TypeKind::DynamicArray(element) => {
            format!("dynarray<{}>", type_identity_key(types, element)?)
        }
        TypeKind::Struct(id) => {
            let structure = types
                .structure_info(id)
                .ok_or_else(|| BackendError::new("E-C0005", "missing structure identity"))?;
            format!("struct<{}>", structure.name)
        }
        TypeKind::Error => "error".to_string(),
    })
}

/// Deterministic canonical public ABI description for one module.
///
/// The encoding uses semantic type structure, not incidental `TypeId` or
/// `SymbolId` indices. Declaration order and unrelated symbols are excluded.
pub fn canonical_module_abi(
    program: &HirProgram,
    types: &TypeTable,
    module: &str,
) -> Result<String, BackendError> {
    let identity = normalize_module_identity(module)?;
    let mut functions: Vec<&HirFunction> = program
        .functions
        .iter()
        .filter(|function| function.module == module && function.is_public)
        .collect();
    functions.sort_by(|left, right| left.name.cmp(&right.name));
    let mut out = format!("module={identity};cc=default\n");
    for function in functions {
        out.push_str("fn=");
        out.push_str(&function.name);
        out.push('(');
        for (index, param) in function.params.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&canonical_type_encoding(
                types,
                param.ty,
                &mut HashSet::new(),
            )?);
        }
        out.push_str(")->");
        out.push_str(&canonical_type_encoding(
            types,
            function.return_type,
            &mut HashSet::new(),
        )?);
        out.push_str(";visibility=public\n");
    }
    Ok(out)
}

fn canonical_type_encoding(
    types: &TypeTable,
    ty: TypeId,
    visiting: &mut HashSet<ec_types::StructId>,
) -> Result<String, BackendError> {
    let kind = types
        .kind(ty)
        .ok_or_else(|| BackendError::new("E-C0005", "missing ABI type"))?;
    Ok(match kind {
        TypeKind::Byte => "byte:u8".to_string(),
        TypeKind::Short => "short:i16".to_string(),
        TypeKind::Integer => "integer:i32".to_string(),
        TypeKind::Long => "long:i64".to_string(),
        TypeKind::Character => "character:u32".to_string(),
        TypeKind::Decimal => "decimal:f32".to_string(),
        TypeKind::Double => "double:f64".to_string(),
        TypeKind::Boolean => "boolean:bool".to_string(),
        TypeKind::String => "string:{ptr,size_t}".to_string(),
        TypeKind::Void => "void".to_string(),
        TypeKind::File => "file".to_string(),
        TypeKind::FileMode => "file-mode:i32".to_string(),
        TypeKind::FileStatus => "file-status:i32".to_string(),
        TypeKind::DynamicString => "dynamic-string".to_string(),
        TypeKind::MathStatus => "math-status:i32".to_string(),
        TypeKind::Pointer(target) => {
            format!("ptr<{}>", canonical_type_encoding(types, target, visiting)?)
        }
        TypeKind::Array(element, length) => {
            let layout = types
                .native_layout(ty)
                .ok_or_else(|| BackendError::new("E-C0009", "cannot compute array ABI layout"))?;
            format!(
                "array<{};{length};size={};align={}>",
                canonical_type_encoding(types, element, visiting)?,
                layout.size,
                layout.alignment
            )
        }
        TypeKind::DynamicArray(element) => format!(
            "dynarray<{};size=24;align=8>",
            canonical_type_encoding(types, element, visiting)?
        ),
        TypeKind::Struct(id) => {
            let structure = types
                .structure_info(id)
                .ok_or_else(|| BackendError::new("E-C0005", "missing structure ABI"))?;
            if !visiting.insert(id) {
                return Ok(format!("struct-ref<{}>", structure.name));
            }
            let layout = types.structure_layout(id).ok_or_else(|| {
                BackendError::new("E-C0009", "cannot compute structure ABI layout")
            })?;
            let offsets = types.struct_field_offsets(id).ok_or_else(|| {
                BackendError::new("E-C0009", "cannot compute structure field offsets")
            })?;
            let mut fields = Vec::new();
            for (index, field) in structure.fields.iter().enumerate() {
                fields.push(format!(
                    "{}@{}:{}",
                    field.name,
                    offsets[index],
                    canonical_type_encoding(types, field.ty, visiting)?
                ));
            }
            visiting.remove(&id);
            format!(
                "struct<{};size={};align={};fields={{{}}}>",
                structure.name,
                layout.size,
                layout.alignment,
                fields.join(",")
            )
        }
        TypeKind::Error => "error".to_string(),
    })
}

fn sanitize_identifier(name: &str) -> String {
    let mut out = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || character == '_' {
            out.push(character);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push('_');
    }
    if out.as_bytes()[0].is_ascii_digit() {
        out.insert(0, '_');
    }
    out
}

fn canonical_suffix(canonical: &str) -> String {
    canonical
        .rsplit('.')
        .next()
        .unwrap_or(canonical)
        .to_string()
}

fn comment_text(text: &str) -> String {
    // Generated C must remain ASCII-clean and no user text may terminate or
    // reopen a C comment. Only identifier-safe ASCII and spaces survive.
    text.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' || character == ' ' {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn c_source_literal(name: &str) -> String {
    format!("\"{}\"", c_string_contents(name))
}

fn c_string_contents(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        match byte {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            // A lone `?` can begin a C17 trigraph. Emit every question mark as
            // a fixed three-digit octal escape so `??=` and the other eight
            // trigraphs can never be interpreted, while output bytes are
            // preserved exactly.
            b'?' => out.push_str("\\077"),
            0x20..=0x7E => out.push(*byte as char),
            _ => out.push_str(&format!("\\{byte:03o}")),
        }
    }
    out
}

fn c_string_literal(value: &str) -> String {
    format!(
        "ec_make_string(\"{}\", {})",
        c_string_contents(value),
        value.len()
    )
}

fn c_integer_literal(value: i128, ty: TypeId, types: &TypeTable) -> Result<String, BackendError> {
    let text = match types.kind(ty) {
        Some(TypeKind::Byte) => format!("((uint8_t){value})"),
        Some(TypeKind::Short) => {
            if value == i16::MIN as i128 {
                "INT16_MIN".to_string()
            } else {
                format!("((int16_t){value})")
            }
        }
        Some(TypeKind::Integer) => {
            if value == i32::MIN as i128 {
                "INT32_MIN".to_string()
            } else {
                format!("((int32_t){value})")
            }
        }
        Some(TypeKind::Long) => {
            if value == i64::MIN as i128 {
                "INT64_MIN".to_string()
            } else {
                format!("((int64_t){value}LL)")
            }
        }
        _ => {
            return Err(BackendError::new(
                "E-C0005",
                "integer literal has a non-integer type",
            ))
        }
    };
    Ok(text)
}

fn c_float_literal(value: f64, ty: TypeId, types: &TypeTable) -> Result<String, BackendError> {
    if !value.is_finite() {
        return Err(BackendError::new(
            "E-C0005",
            "non-finite floating literal cannot be emitted",
        ));
    }
    match types.kind(ty) {
        Some(TypeKind::Decimal) => {
            let value = value as f32;
            if value == 0.0 {
                Ok(if value.is_sign_negative() {
                    "(-0.0f)".to_string()
                } else {
                    "0.0f".to_string()
                })
            } else {
                // Rust's `{:e}` is a shortest round-trip representation; the
                // `f` suffix makes C round it directly to binary32, avoiding a
                // decimal->double->float double-rounding step.
                Ok(format!("{value:e}f"))
            }
        }
        Some(TypeKind::Double) => {
            if value == 0.0 {
                Ok(if value.is_sign_negative() {
                    "(-0.0)".to_string()
                } else {
                    "0.0".to_string()
                })
            } else {
                Ok(format!("{value:e}"))
            }
        }
        _ => Err(BackendError::new(
            "E-C0005",
            "floating literal has a non-floating type",
        )),
    }
}

fn integer_suffix(types: &TypeTable, ty: TypeId) -> Option<&'static str> {
    match types.kind(ty) {
        Some(TypeKind::Byte) => Some("u8"),
        Some(TypeKind::Short) => Some("i16"),
        Some(TypeKind::Integer) => Some("i32"),
        Some(TypeKind::Long) => Some("i64"),
        _ => None,
    }
}

fn float_suffix(types: &TypeTable, ty: TypeId) -> Result<&'static str, BackendError> {
    match types.kind(ty) {
        Some(TypeKind::Decimal) => Ok("f32"),
        Some(TypeKind::Double) => Ok("f64"),
        _ => Err(BackendError::new(
            "E-C0005",
            "floating expression has a non-floating type",
        )),
    }
}

fn integer_rank(kind: Option<TypeKind>) -> u8 {
    match kind {
        Some(TypeKind::Byte) => 0,
        Some(TypeKind::Short) => 1,
        Some(TypeKind::Integer) => 2,
        Some(TypeKind::Long) => 3,
        _ => 0,
    }
}

// Re-exported HIR operator aliases keep this crate decoupled from the AST
// crate while still matching the semantic HIR.
pub use ec_ast::BinaryOp as HirBinaryOp;
pub use ec_ast::UnaryOp as HirUnaryOp;

/// Primitive helper used by documentation/tests.
pub fn primitive_c_type(primitive: Primitive) -> &'static str {
    match primitive {
        Primitive::Byte => "uint8_t",
        Primitive::Short => "int16_t",
        Primitive::Integer => "int32_t",
        Primitive::Long => "int64_t",
        Primitive::Decimal => "float",
        Primitive::Double => "double",
        Primitive::Boolean => "bool",
        Primitive::Character => "uint32_t",
        Primitive::String => "ec_string",
        Primitive::Void => "void",
    }
}

/// Language used for generated runtime diagnostics and display words.
pub fn runtime_language(program: &HirProgram) -> LanguageMode {
    program.language
}

/// Locale tag used by the CLI when reporting backend errors.
pub fn backend_locale(program: &HirProgram) -> Locale {
    program.language.into()
}

#[cfg(test)]
mod tests;
