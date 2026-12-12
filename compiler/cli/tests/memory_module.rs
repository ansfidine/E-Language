//! Contract tests for the built-in `elib.memory` module metadata.

use std::fs;
use std::path::PathBuf;

use ec_lexer::LanguageMode;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn memory_module_metadata_matches_the_compiler_contract() {
    let root = repo_root();
    let metadata = fs::read_to_string(root.join("elib/memory/module.toml"))
        .expect("read elib/memory/module.toml");
    assert!(metadata.contains("canonical = \"elib.memory\""));
    assert!(metadata.contains("french = \"memoire.eh\""));
    assert!(metadata.contains("english = \"memory.eh\""));
    assert!(metadata.contains("shared_implementation = true"));
    assert!(metadata.contains("requires_native_runtime = true"));

    for language in [LanguageMode::French, LanguageMode::English] {
        for (name, export) in ec_semantic::memory_exports(language) {
            assert!(
                metadata.contains(&format!("\"{name}\"")),
                "module metadata is missing export {name}"
            );
            assert!(metadata.contains(match export {
                ec_semantic::MemoryExport::Allocate => "allocate",
                ec_semantic::MemoryExport::Free => "free",
                ec_semantic::MemoryExport::Reallocate => "reallocate",
                ec_semantic::MemoryExport::Size => "size",
                ec_semantic::MemoryExport::Copy => "copy",
                ec_semantic::MemoryExport::Move => "move",
                ec_semantic::MemoryExport::Fill => "fill",
            }));
        }
    }

    assert_eq!(
        ec_semantic::MEMORY_MODULE_CANONICAL,
        "elib.memory",
        "canonical module identity"
    );
    assert_eq!(ec_semantic::MEMORY_MODULE_VERSION, "0.1.0-draft");
    assert_eq!(
        ec_semantic::MEMORY_IMPLEMENTATION_KIND,
        "specialized-native"
    );
    let requires_runtime = ec_semantic::MEMORY_REQUIRES_NATIVE_RUNTIME as u8;
    let shared_implementation = ec_semantic::MEMORY_SHARED_IMPLEMENTATION as u8;
    assert_eq!(requires_runtime, 1);
    assert_eq!(shared_implementation, 1);

    let specs = ec_semantic::MEMORY_EXPORT_SPECS;
    assert_eq!(specs.len(), 7, "all approved memory exports are declared");
    let implemented: Vec<_> = specs.iter().filter(|spec| spec.implemented).collect();
    assert_eq!(implemented.len(), 7, "all approved exports are implemented");
    assert!(specs.iter().all(|spec| spec.implemented));
    let size = specs
        .iter()
        .find(|spec| spec.operation == "size")
        .expect("size contract");
    assert_eq!(size.english, "MemorySize");
    assert_eq!(size.value_arguments, 1);
    assert_eq!(size.return_contract, "long");
    let copy = specs
        .iter()
        .find(|spec| spec.operation == "copy")
        .expect("copy contract");
    assert_eq!(copy.value_arguments, 5);
    let fill = specs
        .iter()
        .find(|spec| spec.operation == "fill")
        .expect("fill contract");
    assert_eq!(fill.value_arguments, 4);
    let allocate = specs
        .iter()
        .find(|spec| spec.operation == "allocate")
        .expect("allocate contract");
    assert_eq!(allocate.canonical, "elib.memory.allocate");
    assert_eq!(allocate.french, "MemoireAllouer");
    assert_eq!(allocate.english, "MemoryAllocate");
    assert_eq!(allocate.type_arguments, 1);
    assert_eq!(allocate.value_arguments, 1);
    assert_eq!(allocate.return_contract, "Pointer<T>");
}

#[test]
fn bilingual_memory_headers_document_the_same_api_without_macros() {
    let root = repo_root();
    let french =
        fs::read_to_string(root.join("elib/memory/memoire.eh")).expect("read French memory header");
    let english =
        fs::read_to_string(root.join("elib/memory/memory.eh")).expect("read English memory header");

    for name in [
        "MemoireAllouer<T>",
        "MemoireLiberer",
        "MemoireReallouer<T>",
        "MemoireTaille",
        "MemoireCopier",
        "MemoireDeplacer",
        "MemoireRemplir",
    ] {
        assert!(french.contains(name), "French header is missing {name}");
    }
    for name in [
        "MemoryAllocate<T>",
        "MemoryFree",
        "MemoryReallocate<T>",
        "MemorySize",
        "MemoryCopy",
        "MemoryMove",
        "MemoryFill",
    ] {
        assert!(english.contains(name), "English header is missing {name}");
    }

    for header in [&french, &english] {
        assert!(
            !header.contains("#define"),
            "headers must not define macros"
        );
        assert!(
            !header.contains("#include"),
            "headers must not nest includes"
        );
        assert!(
            header.contains("elib.memory"),
            "both headers must name the canonical module"
        );
    }
}
