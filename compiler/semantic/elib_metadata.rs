// Restricted ELib module-metadata schema, parser and validator.
//
// This file is shared by the semantic build script (via `include!`) and the
// semantic crate (via `#[path]`), so there is one parser/validator and no
// second metadata interpretation.

use std::collections::{BTreeMap, HashMap, HashSet};

/// One validated ELib export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportMetadata {
    pub operation: String,
    pub canonical: String,
    pub french: String,
    pub english: String,
    pub category: String,
    pub implementation: String,
    pub type_arguments: usize,
    pub value_arguments: usize,
    pub arguments: Vec<String>,
    pub return_contract: String,
    pub status: String,
    pub runtime: Vec<String>,
}

/// One validated ELib module contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleMetadata {
    pub schema: usize,
    pub canonical: String,
    pub version: String,
    pub kind: String,
    pub requires_native_runtime: bool,
    pub shared_implementation: bool,
    pub french_header: String,
    pub english_header: String,
    pub french_type: Option<String>,
    pub english_type: Option<String>,
    pub type_canonical: Option<String>,
    pub exports: Vec<ExportMetadata>,
}

const MODULE_KEYS: &[&str] = &[
    "schema",
    "canonical",
    "version",
    "kind",
    "requires_native_runtime",
    "shared_implementation",
];
const HEADER_KEYS: &[&str] = &["french", "english"];
const TYPE_KEYS: &[&str] = &["french", "english", "canonical"];
const EXPORT_KEYS: &[&str] = &[
    "operation",
    "canonical",
    "french",
    "english",
    "category",
    "implementation",
    "type_arguments",
    "value_arguments",
    "arguments",
    "return_contract",
    "status",
    "runtime",
];
const KINDS: &[&str] = &["specialized-native", "prelude", "native-library"];
const CATEGORIES: &[&str] = &[
    "allocation",
    "reallocation",
    "release",
    "query",
    "copy",
    "move",
    "fill",
    "collection",
    "file",
    "string",
    "input",
    "math",
    "prelude",
];
const IMPLEMENTATIONS: &[&str] = &["compiler-runtime", "compiler-assisted", "e-authored"];
const STATUSES: &[&str] = &["implemented", "deferred"];
const RUNTIME_CAPABILITIES: &[&str] = &["memory", "collection", "file", "string", "input", "math"];
const EXPORT_REQUIRED: &[&str] = &[
    "operation",
    "canonical",
    "french",
    "english",
    "category",
    "implementation",
    "type_arguments",
    "value_arguments",
    "arguments",
    "return_contract",
    "status",
    "runtime",
];

/// Parse and validate one metadata document.
pub fn parse_module(text: &str) -> Result<ModuleMetadata, String> {
    let mut module: BTreeMap<String, String> = BTreeMap::new();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let mut types: BTreeMap<String, String> = BTreeMap::new();
    let mut exports: Vec<ExportMetadata> = Vec::new();
    let mut current: Option<ExportMetadata> = None;
    let mut current_fields: HashSet<String> = HashSet::new();
    let mut seen_sections: HashSet<String> = HashSet::new();
    let mut section = String::new();

    for (line_number, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[exports]]" {
            push_export(&mut exports, current.take(), &mut current_fields)?;
            current = Some(empty_export());
            section = "exports".to_string();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            push_export(&mut exports, current.take(), &mut current_fields)?;
            section = line[1..line.len() - 1].to_string();
            if !matches!(section.as_str(), "module" | "headers" | "types") {
                return Err(format!(
                    "line {}: unknown section `{section}`",
                    line_number + 1
                ));
            }
            if !seen_sections.insert(section.clone()) {
                return Err(format!(
                    "line {}: duplicate singleton section `[{section}]`",
                    line_number + 1
                ));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: expected `key = value`", line_number + 1));
        };
        let key = key.trim();
        let value = value.trim();
        match section.as_str() {
            "module" => {
                if !MODULE_KEYS.contains(&key) {
                    return Err(format!(
                        "line {}: unknown module key `{key}`",
                        line_number + 1
                    ));
                }
                insert_unique(
                    &mut module,
                    key,
                    parse_value(value, line_number)?,
                    line_number,
                )?;
            }
            "headers" => {
                if !HEADER_KEYS.contains(&key) {
                    return Err(format!(
                        "line {}: unknown header key `{key}`",
                        line_number + 1
                    ));
                }
                insert_unique(
                    &mut headers,
                    key,
                    parse_string(value, line_number)?,
                    line_number,
                )?;
            }
            "types" => {
                if !TYPE_KEYS.contains(&key) {
                    return Err(format!(
                        "line {}: unknown type key `{key}`",
                        line_number + 1
                    ));
                }
                insert_unique(
                    &mut types,
                    key,
                    parse_string(value, line_number)?,
                    line_number,
                )?;
            }
            "exports" => {
                let export = current.as_mut().ok_or_else(|| {
                    format!("line {}: export key before [[exports]]", line_number + 1)
                })?;
                if !EXPORT_KEYS.contains(&key) {
                    return Err(format!(
                        "line {}: unknown export key `{key}`",
                        line_number + 1
                    ));
                }
                if !current_fields.insert(key.to_string()) {
                    return Err(format!(
                        "line {}: duplicate export key `{key}`",
                        line_number + 1
                    ));
                }
                match key {
                    "operation" => export.operation = parse_string(value, line_number)?,
                    "canonical" => export.canonical = parse_string(value, line_number)?,
                    "french" => export.french = parse_string(value, line_number)?,
                    "english" => export.english = parse_string(value, line_number)?,
                    "category" => export.category = parse_string(value, line_number)?,
                    "implementation" => export.implementation = parse_string(value, line_number)?,
                    "type_arguments" => export.type_arguments = parse_usize(value, line_number)?,
                    "value_arguments" => export.value_arguments = parse_usize(value, line_number)?,
                    "arguments" => export.arguments = parse_string_array(value, line_number)?,
                    "return_contract" => export.return_contract = parse_string(value, line_number)?,
                    "status" => export.status = parse_string(value, line_number)?,
                    "runtime" => export.runtime = parse_string_array(value, line_number)?,
                    _ => unreachable!(),
                }
            }
            _ => {
                return Err(format!(
                    "line {}: key outside a recognized section",
                    line_number + 1
                ))
            }
        }
    }
    push_export(&mut exports, current.take(), &mut current_fields)?;

    let schema = parse_usize(required(&module, "schema", "module")?, 0)?;
    if schema != 2 {
        return Err(format!("unsupported ELib metadata schema version {schema}"));
    }
    let module = ModuleMetadata {
        schema,
        canonical: required(&module, "canonical", "module")?.to_string(),
        version: required(&module, "version", "module")?.to_string(),
        kind: required(&module, "kind", "module")?.to_string(),
        requires_native_runtime: parse_bool(required(
            &module,
            "requires_native_runtime",
            "module",
        )?)?,
        shared_implementation: parse_bool(required(&module, "shared_implementation", "module")?)?,
        french_header: required(&headers, "french", "headers")?.to_string(),
        english_header: required(&headers, "english", "headers")?.to_string(),
        french_type: types.get("french").cloned(),
        english_type: types.get("english").cloned(),
        type_canonical: types.get("canonical").cloned(),
        exports,
    };
    validate_module(&module)?;
    Ok(module)
}

/// Validate one module and its exports.
fn expected_module_shape(module: &ModuleMetadata) -> Result<(), String> {
    match module.canonical.as_str() {
        "elib.memory" | "elib.collection" | "elib.file" | "elib.string" | "elib.input"
        | "elib.math" => {
            if module.kind != "specialized-native" {
                return Err(format!(
                    "module `{}` must use kind `specialized-native`",
                    module.canonical
                ));
            }
            if !module.requires_native_runtime {
                return Err(format!(
                    "module `{}` must require the native runtime",
                    module.canonical
                ));
            }
            if !module.shared_implementation {
                return Err(format!(
                    "module `{}` must declare one shared implementation",
                    module.canonical
                ));
            }
            Ok(())
        }
        other => Err(format!("unsupported standard module `{other}`")),
    }
}

fn expected_export_shape(
    module: &ModuleMetadata,
    export: &ExportMetadata,
) -> Result<(&'static [&'static str], &'static str, &'static str), String> {
    let shape = match module.canonical.as_str() {
        "elib.memory" => match export.operation.as_str() {
            "allocate" => (&["memory"][..], "compiler-runtime", "allocation"),
            "reallocate" => (&["memory"][..], "compiler-runtime", "reallocation"),
            "free" => (&["memory"][..], "compiler-runtime", "release"),
            "size" => (&["memory"][..], "compiler-runtime", "query"),
            "copy" => (&["memory"][..], "compiler-runtime", "copy"),
            "move" => (&["memory"][..], "compiler-runtime", "move"),
            "fill" => (&["memory"][..], "compiler-runtime", "fill"),
            other => {
                return Err(format!(
                    "elib.memory has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        "elib.collection" => match export.operation.as_str() {
            "create" | "append" | "resize" => (
                &["memory", "collection"][..],
                "compiler-assisted",
                "collection",
            ),
            "free" => (
                &["memory", "collection"][..],
                "compiler-assisted",
                "release",
            ),
            "length" | "capacity" => (&["collection"][..], "compiler-assisted", "query"),
            other => {
                return Err(format!(
                    "elib.collection has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        "elib.string" => match export.operation.as_str() {
            "create" | "length" | "capacity" | "clear" | "compare" => {
                (&["string"][..], "compiler-runtime", "string")
            }
            "append" | "reserve" | "free" => {
                (&["memory", "string"][..], "compiler-runtime", "string")
            }
            other => {
                return Err(format!(
                    "elib.string has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        "elib.input" => match export.operation.as_str() {
            "input" => (
                &["input", "string", "memory"][..],
                "compiler-runtime",
                "input",
            ),
            other => {
                return Err(format!(
                    "elib.input has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        "elib.math" => match export.operation.as_str() {
            "abs" | "min" | "max" | "pow" | "sqrt" | "round" | "floor" | "ceil" | "sin" | "cos"
            | "tan" | "log" | "log10" | "exp" | "try-abs" | "try-pow" | "try-sqrt" | "try-tan"
            | "try-log" | "try-log10" | "try-exp" => (&["math"][..], "compiler-runtime", "math"),
            other => {
                return Err(format!(
                    "elib.math has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        "elib.file" => match export.operation.as_str() {
            "write" | "init" | "open" | "close" | "resource-write" | "exists" | "size" | "end" => {
                (&["file"][..], "compiler-runtime", "file")
            }
            "read" => (
                &["file", "string", "memory"][..],
                "compiler-runtime",
                "file",
            ),
            other => {
                return Err(format!(
                    "elib.file has no supported metadata shape for operation `{other}`"
                ))
            }
        },
        other => return Err(format!("unsupported standard module `{other}`")),
    };
    Ok(shape)
}

pub fn validate_module(module: &ModuleMetadata) -> Result<(), String> {
    expected_module_shape(module)?;
    if !valid_identity(&module.canonical) || !module.canonical.starts_with("elib.") {
        return Err(format!(
            "module canonical identity `{}` is not a valid ELib identity",
            module.canonical
        ));
    }
    if module.version.is_empty() {
        return Err("module version must not be empty".to_string());
    }
    if !KINDS.contains(&module.kind.as_str()) {
        return Err(format!("invalid module kind `{}`", module.kind));
    }
    for header in [&module.french_header, &module.english_header] {
        if !header.ends_with(".eh") || header.contains('/') || header.contains('\\') {
            return Err(format!("invalid module header `{header}`"));
        }
    }
    match (
        module.french_type.is_some(),
        module.english_type.is_some(),
        module.type_canonical.is_some(),
    ) {
        (false, false, false) => {}
        (true, true, true) => {
            let type_canonical = module.type_canonical.as_deref().unwrap_or("");
            if !valid_identity(type_canonical)
                || !type_canonical.starts_with(&format!("{}.", module.canonical))
            {
                return Err(format!(
                    "module type canonical identity `{type_canonical}` must belong exactly to `{}`",
                    module.canonical
                ));
            }
        }
        _ => return Err("module [types] requires french, english and canonical".to_string()),
    }
    if module.exports.is_empty() {
        return Err("module must declare at least one export".to_string());
    }
    let mut operations = HashSet::new();
    let mut canonicals = HashSet::new();
    let mut french = HashSet::new();
    let mut english = HashSet::new();
    for export in &module.exports {
        if !operations.insert(export.operation.clone()) {
            return Err(format!("duplicate operation `{}`", export.operation));
        }
        if !canonicals.insert(export.canonical.clone()) {
            return Err(format!("duplicate export canonical `{}`", export.canonical));
        }
        if !valid_identity(&export.canonical)
            || !export
                .canonical
                .starts_with(&format!("{}.", module.canonical))
        {
            return Err(format!(
                "export canonical `{}` must belong exactly to `{}`",
                export.canonical, module.canonical
            ));
        }
        if module
            .type_canonical
            .as_ref()
            .map(|type_canonical| type_canonical == &export.canonical)
            .unwrap_or(false)
        {
            return Err(format!(
                "export canonical `{}` conflicts with the module type identity",
                export.canonical
            ));
        }
        if export.french.is_empty() || export.english.is_empty() {
            return Err(format!(
                "export `{}` requires French and English names",
                export.operation
            ));
        }
        if !french.insert(export.french.clone()) {
            return Err(format!("duplicate French export name `{}`", export.french));
        }
        if !english.insert(export.english.clone()) {
            return Err(format!(
                "duplicate English export name `{}`",
                export.english
            ));
        }
        if !CATEGORIES.contains(&export.category.as_str()) {
            return Err(format!(
                "export `{}` has invalid category `{}`",
                export.operation, export.category
            ));
        }
        if !IMPLEMENTATIONS.contains(&export.implementation.as_str()) {
            return Err(format!(
                "export `{}` has invalid implementation `{}`",
                export.operation, export.implementation
            ));
        }
        if !STATUSES.contains(&export.status.as_str()) {
            return Err(format!(
                "export `{}` has invalid status `{}`",
                export.operation, export.status
            ));
        }
        if export.return_contract.is_empty() {
            return Err(format!(
                "export `{}` requires a return contract",
                export.operation
            ));
        }
        if export.arguments.len() != export.value_arguments {
            return Err(format!(
                "export `{}` declares {} value arguments but {} argument contracts",
                export.operation,
                export.value_arguments,
                export.arguments.len()
            ));
        }
        for argument in &export.arguments {
            if !valid_contract_type(argument) {
                return Err(format!(
                    "export `{}` has invalid argument contract `{argument}`",
                    export.operation
                ));
            }
        }
        if !valid_contract_type(&export.return_contract) {
            return Err(format!(
                "export `{}` has invalid return contract `{}`",
                export.operation, export.return_contract
            ));
        }
        validate_operation_contract(module, export)?;
        let mut seen_runtime = HashSet::new();
        for capability in &export.runtime {
            if !RUNTIME_CAPABILITIES.contains(&capability.as_str()) {
                return Err(format!(
                    "export `{}` references unknown runtime capability `{capability}`",
                    export.operation
                ));
            }
            if !seen_runtime.insert(capability) {
                return Err(format!(
                    "export `{}` declares duplicate runtime capability `{capability}`",
                    export.operation
                ));
            }
        }
        let (expected_runtime, expected_implementation, expected_category) =
            expected_export_shape(module, export)?;
        let mut actual_runtime = export.runtime.clone();
        actual_runtime.sort();
        let mut required_runtime: Vec<String> = expected_runtime
            .iter()
            .map(|value| value.to_string())
            .collect();
        required_runtime.sort();
        if actual_runtime != required_runtime {
            return Err(format!(
                "export `{}` runtime capabilities {:?} do not match the required {:?}",
                export.operation, export.runtime, expected_runtime
            ));
        }
        if export.implementation != expected_implementation {
            return Err(format!(
                "export `{}` implementation `{}` does not match `{expected_implementation}`",
                export.operation, export.implementation
            ));
        }
        if export.category != expected_category {
            return Err(format!(
                "export `{}` category `{}` does not match `{expected_category}`",
                export.operation, export.category
            ));
        }
        if export.status != "implemented" {
            return Err(format!(
                "export `{}` is supported by the compiler and must be implemented",
                export.operation
            ));
        }
    }
    Ok(())
}

/// Validate uniqueness across all loaded modules.
pub fn validate_modules(modules: &[ModuleMetadata]) -> Result<(), String> {
    let mut canonicals = HashSet::new();
    let mut headers: HashMap<String, String> = HashMap::new();
    let mut exports = HashSet::new();
    let mut french = HashSet::new();
    let mut english = HashSet::new();
    for module in modules {
        validate_module(module)?;
        if !canonicals.insert(module.canonical.clone()) {
            return Err(format!("duplicate module canonical `{}`", module.canonical));
        }
        for header in [&module.french_header, &module.english_header] {
            if let Some(existing) = headers.get(header) {
                if existing != &module.canonical {
                    return Err(format!("conflicting module header alias `{header}`"));
                }
            } else {
                headers.insert(header.clone(), module.canonical.clone());
            }
        }
        for export in &module.exports {
            if !exports.insert(export.canonical.clone()) {
                return Err(format!(
                    "duplicate export canonical across modules `{}`",
                    export.canonical
                ));
            }
            if !french.insert(export.french.clone()) {
                return Err(format!(
                    "conflicting French export name `{}`",
                    export.french
                ));
            }
            if !english.insert(export.english.clone()) {
                return Err(format!(
                    "conflicting English export name `{}`",
                    export.english
                ));
            }
        }
    }
    Ok(())
}

fn valid_identifier_component(component: &str) -> bool {
    !component.is_empty()
        && component
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !component.starts_with('-')
        && !component.ends_with('-')
}

fn valid_identity(identity: &str) -> bool {
    let mut components = identity.split('.');
    let Some(first) = components.next() else {
        return false;
    };
    if first != "elib" || !valid_identifier_component(first) {
        return false;
    }
    let remaining: Vec<&str> = components.collect();
    !remaining.is_empty()
        && remaining
            .iter()
            .all(|component| valid_identifier_component(component))
}

fn normalize_contract(contract: &str) -> String {
    contract
        .trim()
        .to_ascii_lowercase()
        .replace("dynamicarray", "dynamic_array")
        .replace("descriptorreference", "descriptor_reference")
        .replace("filemode", "file_mode")
        .replace("filestatus", "file_status")
        .replace("dynamicstring", "dynamic_string")
        .replace("mathstatus", "math_status")
}

fn valid_contract_type(contract: &str) -> bool {
    let contract = normalize_contract(contract);
    let Some(open) = contract.find('<') else {
        return matches!(
            contract.as_str(),
            "void"
                | "byte"
                | "short"
                | "integer"
                | "long"
                | "decimal"
                | "double"
                | "boolean"
                | "character"
                | "string"
                | "t"
                | "file"
                | "file_mode"
                | "file_status"
                | "dynamic_string"
                | "text_source"
                | "numeric"
                | "math_status"
        );
    };
    if !contract.ends_with('>') {
        return false;
    }
    let base = &contract[..open];
    let inner = &contract[open + 1..contract.len() - 1];
    if !matches!(base, "pointer" | "dynamic_array" | "descriptor_reference") {
        return false;
    }
    valid_contract_type(inner)
}

fn validate_operation_contract(
    module: &ModuleMetadata,
    export: &ExportMetadata,
) -> Result<(), String> {
    let (type_arguments, value_arguments, arguments, return_contract): (
        usize,
        usize,
        &[&str],
        &str,
    ) = match module.canonical.as_str() {
        "elib.memory" => match export.operation.as_str() {
            "allocate" => (1, 1, &["long"], "pointer<T>"),
            "reallocate" => (1, 2, &["pointer<T>", "long"], "pointer<T>"),
            "free" => (0, 1, &["pointer<T>"], "void"),
            "size" => (0, 1, &["pointer<T>"], "long"),
            "copy" | "move" => (
                0,
                5,
                &["pointer<T>", "long", "pointer<T>", "long", "long"],
                "void",
            ),
            "fill" => (0, 4, &["pointer<T>", "long", "long", "T"], "void"),
            other => {
                return Err(format!(
                    "elib.memory has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        "elib.string" => match export.operation.as_str() {
            "create" => (0, 0, &[], "dynamic_string"),
            "append" => (0, 2, &["pointer<dynamic_string>", "string"], "boolean"),
            "length" | "capacity" => (0, 1, &["dynamic_string"], "long"),
            "reserve" => (0, 2, &["pointer<dynamic_string>", "long"], "boolean"),
            "clear" | "free" => (0, 1, &["pointer<dynamic_string>"], "void"),
            "compare" => (0, 2, &["dynamic_string", "dynamic_string"], "integer"),
            other => {
                return Err(format!(
                    "elib.string has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        "elib.input" => match export.operation.as_str() {
            "input" => (0, 1, &["pointer<dynamic_string>"], "boolean"),
            other => {
                return Err(format!(
                    "elib.input has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        "elib.math" => match export.operation.as_str() {
            "abs" => (0, 1, &["numeric"], "numeric"),
            "min" | "max" => (0, 2, &["numeric", "numeric"], "numeric"),
            "pow" => (0, 2, &["decimal", "decimal"], "decimal"),
            "sqrt" | "round" | "floor" | "ceil" | "sin" | "cos" | "tan" | "log" | "log10"
            | "exp" => (0, 1, &["decimal"], "decimal"),
            "try-abs" => (0, 2, &["numeric", "pointer<numeric>"], "math_status"),
            "try-pow" => (
                0,
                3,
                &["decimal", "decimal", "pointer<decimal>"],
                "math_status",
            ),
            "try-sqrt" | "try-tan" | "try-log" | "try-log10" | "try-exp" => {
                (0, 2, &["decimal", "pointer<decimal>"], "math_status")
            }
            other => {
                return Err(format!(
                    "elib.math has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        "elib.file" => match export.operation.as_str() {
            "write" => (0, 2, &["string", "text_source"], "boolean"),
            "init" => (0, 0, &[], "file"),
            "open" => (
                0,
                3,
                &["pointer<file>", "string", "file_mode"],
                "file_status",
            ),
            "close" => (0, 1, &["pointer<file>"], "file_status"),
            "resource-write" => (
                0,
                3,
                &["pointer<file>", "text_source", "pointer<long>"],
                "file_status",
            ),
            "exists" => (0, 2, &["string", "pointer<boolean>"], "file_status"),
            "size" => (0, 2, &["pointer<file>", "pointer<long>"], "file_status"),
            "read" => (
                0,
                4,
                &[
                    "pointer<file>",
                    "pointer<dynamic_string>",
                    "long",
                    "pointer<long>",
                ],
                "file_status",
            ),
            "end" => (0, 2, &["pointer<file>", "pointer<boolean>"], "file_status"),
            other => {
                return Err(format!(
                    "elib.file has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        "elib.collection" => match export.operation.as_str() {
            "create" => (1, 1, &["long"], "dynamic_array<T>"),
            "append" => (0, 2, &["pointer<dynamic_array<T>>", "T"], "boolean"),
            "length" | "capacity" => (0, 1, &["descriptor_reference<dynamic_array<T>>"], "long"),
            "resize" => (0, 3, &["pointer<dynamic_array<T>>", "long", "T"], "boolean"),
            "free" => (0, 1, &["pointer<dynamic_array<T>>"], "void"),
            other => {
                return Err(format!(
                    "elib.collection has no supported semantic contract for operation `{other}`"
                ))
            }
        },
        other => return Err(format!("unsupported standard module `{other}`")),
    };
    let actual_arguments: Vec<String> = export
        .arguments
        .iter()
        .map(|argument| normalize_contract(argument))
        .collect();
    let expected_arguments: Vec<String> = arguments
        .iter()
        .map(|argument| normalize_contract(argument))
        .collect();
    if export.type_arguments != type_arguments
        || export.value_arguments != value_arguments
        || actual_arguments != expected_arguments
        || normalize_contract(&export.return_contract) != normalize_contract(return_contract)
    {
        return Err(format!(
            "export `{}.{}` metadata does not match its supported semantic contract",
            module.canonical, export.operation
        ));
    }
    Ok(())
}

fn empty_export() -> ExportMetadata {
    ExportMetadata {
        operation: String::new(),
        canonical: String::new(),
        french: String::new(),
        english: String::new(),
        category: String::new(),
        implementation: String::new(),
        type_arguments: 0,
        value_arguments: 0,
        arguments: Vec::new(),
        return_contract: String::new(),
        status: String::new(),
        runtime: Vec::new(),
    }
}

fn push_export(
    exports: &mut Vec<ExportMetadata>,
    export: Option<ExportMetadata>,
    fields: &mut HashSet<String>,
) -> Result<(), String> {
    let Some(export) = export else {
        fields.clear();
        return Ok(());
    };
    let name = if export.operation.is_empty() {
        "<unknown>"
    } else {
        export.operation.as_str()
    };
    for required in EXPORT_REQUIRED {
        if !fields.contains(*required) {
            return Err(format!(
                "export `{name}` is missing required field `{required}`"
            ));
        }
    }
    exports.push(export);
    fields.clear();
    Ok(())
}

fn insert_unique(
    map: &mut BTreeMap<String, String>,
    key: &str,
    value: String,
    line: usize,
) -> Result<(), String> {
    if map.insert(key.to_string(), value).is_some() {
        return Err(format!("line {}: duplicate key `{key}`", line + 1));
    }
    Ok(())
}

fn parse_value(value: &str, line: usize) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.starts_with('"') {
        parse_string(trimmed, line)
    } else {
        Ok(trimmed.to_string())
    }
}

fn parse_string(value: &str, line: usize) -> Result<String, String> {
    let trimmed = value.trim();
    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
        return Err(format!("line {}: expected a quoted string", line + 1));
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.contains('"') {
        return Err(format!("line {}: unsupported quote in string", line + 1));
    }
    Ok(inner.to_string())
}

fn parse_usize(value: &str, line: usize) -> Result<usize, String> {
    value
        .trim()
        .parse()
        .map_err(|_| format!("line {}: expected an unsigned integer", line + 1))
}

fn parse_bool(value: &str) -> Result<bool, String> {
    match value.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!("expected true or false, found `{other}`")),
    }
}

fn parse_string_array(value: &str, line: usize) -> Result<Vec<String>, String> {
    let trimmed = value.trim();
    if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
        return Err(format!("line {}: expected a string array", line + 1));
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    if inner.trim().is_empty() {
        return Ok(Vec::new());
    }
    inner
        .split(',')
        .map(|item| parse_string(item.trim(), line))
        .collect()
}

fn required<'a>(
    map: &'a BTreeMap<String, String>,
    key: &str,
    section: &str,
) -> Result<&'a str, String> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("missing required {section} key `{key}`"))
}
