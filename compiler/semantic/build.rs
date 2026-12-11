//! Build-time compiler of the authoritative `elib.memory` module declaration.
//!
//! The module contract lives in `elib/memory/module.toml`. This script parses
//! the restricted TOML subset used by that file and generates Rust constants,
//! so the compiler never reads module metadata from the user's working
//! directory at runtime and there is only one editable contract.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Default)]
struct Export {
    operation: String,
    canonical: String,
    french: String,
    english: String,
    type_arguments: usize,
    value_arguments: usize,
    return_contract: String,
    status: String,
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let contract_path = manifest.join("../../elib/memory/module.toml");
    println!("cargo:rerun-if-changed={}", contract_path.display());
    let text = fs::read_to_string(&contract_path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", contract_path.display()));

    let mut module = HashMap::new();
    let mut headers = HashMap::new();
    let mut exports: Vec<Export> = Vec::new();
    let mut section = String::new();
    let mut current: Option<Export> = None;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[exports]]" {
            if let Some(export) = current.take() {
                exports.push(export);
            }
            current = Some(Export::default());
            section = "exports".to_string();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if let Some(export) = current.take() {
                exports.push(export);
            }
            section = line[1..line.len() - 1].to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            panic!("invalid module contract line: {raw_line}");
        };
        let key = key.trim();
        let value = value.trim();
        match section.as_str() {
            "module" => {
                module.insert(key.to_string(), parse_value(value));
            }
            "headers" => {
                headers.insert(key.to_string(), parse_string(value));
            }
            "exports" => {
                let export = current
                    .as_mut()
                    .expect("export key outside [[exports]] section");
                match key {
                    "operation" => export.operation = parse_string(value),
                    "canonical" => export.canonical = parse_string(value),
                    "french" => export.french = parse_string(value),
                    "english" => export.english = parse_string(value),
                    "type_arguments" => export.type_arguments = parse_usize(value),
                    "value_arguments" => export.value_arguments = parse_usize(value),
                    "return_contract" => export.return_contract = parse_string(value),
                    "status" => export.status = parse_string(value),
                    other => panic!("unknown export key `{other}`"),
                }
            }
            _ => panic!("unknown module contract section `{section}`"),
        }
    }
    if let Some(export) = current.take() {
        exports.push(export);
    }

    let canonical = required_string(&module, "canonical");
    let version = required_string(&module, "version");
    let kind = required_string(&module, "kind");
    let requires_native_runtime = required_bool(&module, "requires_native_runtime");
    let shared_implementation = required_bool(&module, "shared_implementation");
    let french_header = headers
        .get("french")
        .cloned()
        .expect("missing French header");
    let english_header = headers
        .get("english")
        .cloned()
        .expect("missing English header");

    let mut generated = String::new();
    generated.push_str("// Generated from elib/memory/module.toml. Do not edit.\n\n");
    generated.push_str(&format!(
        "pub const MEMORY_MODULE_CANONICAL: &str = {canonical:?};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_MODULE_VERSION: &str = {version:?};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_IMPLEMENTATION_KIND: &str = {kind:?};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_REQUIRES_NATIVE_RUNTIME: bool = {requires_native_runtime};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_SHARED_IMPLEMENTATION: bool = {shared_implementation};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_HEADER_FRENCH: &str = {french_header:?};\n"
    ));
    generated.push_str(&format!(
        "pub const MEMORY_HEADER_ENGLISH: &str = {english_header:?};\n\n"
    ));

    generated.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct MemoryExportSpec {\n\
         \x20   pub operation: &'static str,\n\
         \x20   pub canonical: &'static str,\n\
         \x20   pub french: &'static str,\n\
         \x20   pub english: &'static str,\n\
         \x20   pub type_arguments: usize,\n\
         \x20   pub value_arguments: usize,\n\
         \x20   pub return_contract: &'static str,\n\
         \x20   pub implemented: bool,\n\
         }\n\n",
    );
    generated.push_str("pub const MEMORY_EXPORT_SPECS: &[MemoryExportSpec] = &[\n");
    for export in &exports {
        generated.push_str(&format!(
            "    MemoryExportSpec {{ operation: {:?}, canonical: {:?}, french: {:?}, english: {:?}, type_arguments: {}, value_arguments: {}, return_contract: {:?}, implemented: {} }},\n",
            export.operation,
            export.canonical,
            export.french,
            export.english,
            export.type_arguments,
            export.value_arguments,
            export.return_contract,
            export.status == "implemented"
        ));
    }
    generated.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("out dir"));
    fs::write(out.join("memory_contract.rs"), generated).expect("write generated memory contract");
}

fn parse_value(value: &str) -> String {
    if value.starts_with('"') {
        parse_string(value)
    } else {
        value.to_string()
    }
}

fn parse_string(value: &str) -> String {
    let trimmed = value.trim();
    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
        panic!("expected a quoted string, found `{trimmed}`");
    }
    trimmed[1..trimmed.len() - 1].to_string()
}

fn parse_usize(value: &str) -> usize {
    value
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("expected an unsigned integer, found `{value}`"))
}

fn required_string(map: &HashMap<String, String>, key: &str) -> String {
    map.get(key)
        .cloned()
        .unwrap_or_else(|| panic!("missing module key `{key}`"))
}

fn required_bool(map: &HashMap<String, String>, key: &str) -> bool {
    match required_string(map, key).as_str() {
        "true" => true,
        "false" => false,
        other => panic!("module key `{key}` must be true or false, found `{other}`"),
    }
}
