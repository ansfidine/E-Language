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
    "prelude",
];
const IMPLEMENTATIONS: &[&str] = &["compiler-runtime", "compiler-assisted", "e-authored"];
const STATUSES: &[&str] = &["implemented", "deferred"];
const RUNTIME_CAPABILITIES: &[&str] = &["memory", "collection"];

/// Parse and validate one metadata document.
pub fn parse_module(text: &str) -> Result<ModuleMetadata, String> {
    let mut module: BTreeMap<String, String> = BTreeMap::new();
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    let mut types: BTreeMap<String, String> = BTreeMap::new();
    let mut exports: Vec<ExportMetadata> = Vec::new();
    let mut current: Option<ExportMetadata> = None;
    let mut section = String::new();

    for (line_number, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[exports]]" {
            if let Some(export) = current.take() {
                exports.push(export);
            }
            current = Some(empty_export());
            section = "exports".to_string();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if let Some(export) = current.take() {
                exports.push(export);
            }
            section = line[1..line.len() - 1].to_string();
            if !matches!(section.as_str(), "module" | "headers" | "types") {
                return Err(format!(
                    "line {}: unknown section `{section}`",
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
                match key {
                    "operation" => {
                        if !export.operation.is_empty() {
                            return Err(format!("line {}: duplicate operation", line_number + 1));
                        }
                        export.operation = parse_string(value, line_number)?;
                    }
                    "canonical" => export.canonical = parse_string(value, line_number)?,
                    "french" => export.french = parse_string(value, line_number)?,
                    "english" => export.english = parse_string(value, line_number)?,
                    "category" => export.category = parse_string(value, line_number)?,
                    "implementation" => export.implementation = parse_string(value, line_number)?,
                    "type_arguments" => export.type_arguments = parse_usize(value, line_number)?,
                    "value_arguments" => export.value_arguments = parse_usize(value, line_number)?,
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
    if let Some(export) = current.take() {
        exports.push(export);
    }

    let schema = parse_usize(required(&module, "schema", "module")?, 0)?;
    if schema != 1 {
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
pub fn validate_module(module: &ModuleMetadata) -> Result<(), String> {
    if module.canonical.is_empty() || !module.canonical.starts_with("elib.") {
        return Err("module canonical identity must start with `elib.`".to_string());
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
            if !module
                .type_canonical
                .as_deref()
                .unwrap_or("")
                .starts_with(&module.canonical)
            {
                return Err("module type canonical identity must belong to its module".to_string());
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
        if !export
            .canonical
            .starts_with(&format!("{}.", module.canonical))
        {
            return Err(format!(
                "export canonical `{}` must belong to `{}`",
                export.canonical, module.canonical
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
        for capability in &export.runtime {
            if !RUNTIME_CAPABILITIES.contains(&capability.as_str()) {
                return Err(format!(
                    "export `{}` references unknown runtime capability `{capability}`",
                    export.operation
                ));
            }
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
        return_contract: String::new(),
        status: String::new(),
        runtime: Vec::new(),
    }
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
