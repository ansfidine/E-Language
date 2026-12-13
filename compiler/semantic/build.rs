//! Build-time loader and validator for authoritative ELib module metadata.
//!
//! The parser/validator lives in `elib_metadata.rs`, shared with the semantic
//! crate's unit tests. The compiler embeds the generated contracts and never
//! reads module metadata from user working directories at runtime.

include!("elib_metadata.rs");

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    println!(
        "cargo:rerun-if-changed={}",
        manifest.join("elib_metadata.rs").display()
    );
    let mut modules = Vec::new();
    for relative in [
        "../../elib/memory/module.toml",
        "../../elib/collection/module.toml",
        "../../elib/file/module.toml",
        "../../elib/string/module.toml",
        "../../elib/input/module.toml",
        "../../elib/math/module.toml",
    ] {
        let path = manifest.join(relative);
        println!("cargo:rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let module = parse_module(&text)
            .unwrap_or_else(|error| panic!("invalid ELib metadata {}: {error}", path.display()));
        modules.push(module);
    }
    validate_modules(&modules)
        .unwrap_or_else(|error| panic!("invalid ELib module registry: {error}"));

    let memory = modules
        .iter()
        .find(|module| module.canonical == "elib.memory")
        .expect("elib.memory metadata");
    let collection = modules
        .iter()
        .find(|module| module.canonical == "elib.collection")
        .expect("elib.collection metadata");
    let file = modules
        .iter()
        .find(|module| module.canonical == "elib.file")
        .expect("elib.file metadata");
    let string = modules
        .iter()
        .find(|module| module.canonical == "elib.string")
        .expect("elib.string metadata");
    let input = modules
        .iter()
        .find(|module| module.canonical == "elib.input")
        .expect("elib.input metadata");
    let math = modules
        .iter()
        .find(|module| module.canonical == "elib.math")
        .expect("elib.math metadata");

    let mut generated = String::new();
    generated.push_str("// Generated from elib/*/module.toml. Do not edit.\n\n");
    generated.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct ElibModuleSpec {\n\
         \x20   pub schema: usize,\n\
         \x20   pub canonical: &'static str,\n\
         \x20   pub version: &'static str,\n\
         \x20   pub kind: &'static str,\n\
         \x20   pub requires_native_runtime: bool,\n\
         \x20   pub shared_implementation: bool,\n\
         \x20   pub french_header: &'static str,\n\
         \x20   pub english_header: &'static str,\n\
         \x20   pub french_type: Option<&'static str>,\n\
         \x20   pub english_type: Option<&'static str>,\n\
         \x20   pub type_canonical: Option<&'static str>,\n\
         }\n\n",
    );
    generated.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct ElibExportSpec {\n\
         \x20   pub module_canonical: &'static str,\n\
         \x20   pub operation: &'static str,\n\
         \x20   pub canonical: &'static str,\n\
         \x20   pub french: &'static str,\n\
         \x20   pub english: &'static str,\n\
         \x20   pub category: &'static str,\n\
         \x20   pub implementation: &'static str,\n\
         \x20   pub type_arguments: usize,\n\
         \x20   pub value_arguments: usize,\n\
         \x20   pub arguments: &'static [&'static str],\n\
         \x20   pub return_contract: &'static str,\n\
         \x20   pub implemented: bool,\n\
         \x20   pub runtime: &'static [&'static str],\n\
         }\n\n",
    );
    generated.push_str("pub const ELIB_MODULES: &[ElibModuleSpec] = &[\n");
    for module in &modules {
        generated.push_str(&format!(
            "    ElibModuleSpec {{ schema: {}, canonical: {:?}, version: {:?}, kind: {:?}, requires_native_runtime: {}, shared_implementation: {}, french_header: {:?}, english_header: {:?}, french_type: {:?}, english_type: {:?}, type_canonical: {:?} }},\n",
            module.schema,
            module.canonical,
            module.version,
            module.kind,
            module.requires_native_runtime,
            module.shared_implementation,
            module.french_header,
            module.english_header,
            module.french_type,
            module.english_type,
            module.type_canonical
        ));
    }
    generated.push_str("];\n\n");
    generated.push_str("pub const ELIB_EXPORTS: &[ElibExportSpec] = &[\n");
    for module in &modules {
        for export in &module.exports {
            generated.push_str(&format!(
                "    ElibExportSpec {{ module_canonical: {:?}, operation: {:?}, canonical: {:?}, french: {:?}, english: {:?}, category: {:?}, implementation: {:?}, type_arguments: {}, value_arguments: {}, arguments: &[{}], return_contract: {:?}, implemented: {}, runtime: &[{}] }},\n",
                module.canonical,
                export.operation,
                export.canonical,
                export.french,
                export.english,
                export.category,
                export.implementation,
                export.type_arguments,
                export.value_arguments,
                export.arguments.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", "),
                export.return_contract,
                export.status == "implemented",
                export.runtime.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    generated.push_str("];\n\n");

    // Backward-compatible memory contract surface used by the semantic dispatch.
    generated.push_str(&format!(
        "pub const MEMORY_MODULE_CANONICAL: &str = {:?};\n",
        memory.canonical
    ));
    generated.push_str(&format!(
        "pub const MEMORY_MODULE_VERSION: &str = {:?};\n",
        memory.version
    ));
    generated.push_str(&format!(
        "pub const MEMORY_IMPLEMENTATION_KIND: &str = {:?};\n",
        memory.kind
    ));
    generated.push_str(&format!(
        "pub const MEMORY_REQUIRES_NATIVE_RUNTIME: bool = {};\n",
        memory.requires_native_runtime
    ));
    generated.push_str(&format!(
        "pub const MEMORY_SHARED_IMPLEMENTATION: bool = {};\n",
        memory.shared_implementation
    ));
    generated.push_str(&format!(
        "pub const MEMORY_HEADER_FRENCH: &str = {:?};\n",
        memory.french_header
    ));
    generated.push_str(&format!(
        "pub const MEMORY_HEADER_ENGLISH: &str = {:?};\n\n",
        memory.english_header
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
         \x20   pub arguments: &'static [&'static str],\n\
         \x20   pub return_contract: &'static str,\n\
         \x20   pub implemented: bool,\n\
         }\n\n",
    );
    generated.push_str("pub const MEMORY_EXPORT_SPECS: &[MemoryExportSpec] = &[\n");
    for export in &memory.exports {
        generated.push_str(&format!(
            "    MemoryExportSpec {{ operation: {:?}, canonical: {:?}, french: {:?}, english: {:?}, type_arguments: {}, value_arguments: {}, arguments: &[{}], return_contract: {:?}, implemented: {} }},\n",
            export.operation,
            export.canonical,
            export.french,
            export.english,
            export.type_arguments,
            export.value_arguments,
            export.arguments.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", "),
            export.return_contract,
            export.status == "implemented"
        ));
    }
    generated.push_str("];\n\n");

    generated.push_str(&format!(
        "pub const COLLECTION_MODULE_CANONICAL: &str = {:?};\n",
        collection.canonical
    ));
    generated.push_str(&format!(
        "pub const COLLECTION_HEADER: &str = {:?};\n",
        collection.french_header
    ));
    generated.push_str(&format!(
        "pub const COLLECTION_TYPE_FRENCH: &str = {:?};\n",
        collection
            .french_type
            .as_deref()
            .expect("collection French type")
    ));
    generated.push_str(&format!(
        "pub const COLLECTION_TYPE_ENGLISH: &str = {:?};\n\n",
        collection
            .english_type
            .as_deref()
            .expect("collection English type")
    ));
    generated.push_str("pub const COLLECTION_EXPORTS: &[ElibExportSpec] = &[\n");
    for export in &collection.exports {
        generated.push_str(&format!(
            "    ElibExportSpec {{ module_canonical: {:?}, operation: {:?}, canonical: {:?}, french: {:?}, english: {:?}, category: {:?}, implementation: {:?}, type_arguments: {}, value_arguments: {}, arguments: &[{}], return_contract: {:?}, implemented: {}, runtime: &[{}] }},\n",
            collection.canonical,
            export.operation,
            export.canonical,
            export.french,
            export.english,
            export.category,
            export.implementation,
            export.type_arguments,
            export.value_arguments,
            export.arguments.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", "),
            export.return_contract,
            export.status == "implemented",
            export.runtime.iter().map(|value| format!("{value:?}")).collect::<Vec<_>>().join(", ")
        ));
    }
    generated.push_str("];\n\n");

    generated.push_str(&format!(
        "pub const FILE_MODULE_CANONICAL: &str = {:?};\n",
        file.canonical
    ));
    generated.push_str(&format!(
        "pub const FILE_HEADER_FRENCH: &str = {:?};\n",
        file.french_header
    ));
    generated.push_str(&format!(
        "pub const FILE_HEADER_ENGLISH: &str = {:?};\n",
        file.english_header
    ));
    generated.push_str(&format!(
        "pub const FILE_TYPE_FRENCH: &str = {:?};\n",
        file.french_type.as_deref().expect("file French type")
    ));
    generated.push_str(&format!(
        "pub const FILE_TYPE_ENGLISH: &str = {:?};\n",
        file.english_type.as_deref().expect("file English type")
    ));
    generated.push_str(&format!(
        "pub const STRING_MODULE_CANONICAL: &str = {:?};\n",
        string.canonical
    ));
    generated.push_str(&format!(
        "pub const STRING_HEADER_FRENCH: &str = {:?};\n",
        string.french_header
    ));
    generated.push_str(&format!(
        "pub const STRING_HEADER_ENGLISH: &str = {:?};\n",
        string.english_header
    ));
    generated.push_str(&format!(
        "pub const STRING_TYPE_FRENCH: &str = {:?};\n",
        string.french_type.as_deref().expect("string French type")
    ));
    generated.push_str(&format!(
        "pub const STRING_TYPE_ENGLISH: &str = {:?};\n",
        string.english_type.as_deref().expect("string English type")
    ));
    generated.push_str(&format!(
        "pub const INPUT_MODULE_CANONICAL: &str = {:?};\n",
        input.canonical
    ));
    generated.push_str(&format!(
        "pub const INPUT_HEADER_FRENCH: &str = {:?};\n",
        input.french_header
    ));
    generated.push_str(&format!(
        "pub const INPUT_HEADER_ENGLISH: &str = {:?};\n",
        input.english_header
    ));
    generated.push_str(&format!(
        "pub const MATH_MODULE_CANONICAL: &str = {:?};\n",
        math.canonical
    ));
    generated.push_str(&format!(
        "pub const MATH_HEADER_FRENCH: &str = {:?};\n",
        math.french_header
    ));
    generated.push_str(&format!(
        "pub const MATH_HEADER_ENGLISH: &str = {:?};\n",
        math.english_header
    ));
    generated.push_str(&format!(
        "pub const MATH_TYPE_FRENCH: &str = {:?};\n",
        math.french_type.as_deref().expect("math French type")
    ));
    generated.push_str(&format!(
        "pub const MATH_TYPE_ENGLISH: &str = {:?};\n",
        math.english_type.as_deref().expect("math English type")
    ));

    let out = PathBuf::from(env::var("OUT_DIR").expect("out dir"));
    fs::write(out.join("elib_contract.rs"), generated).expect("write generated ELib contract");
}
