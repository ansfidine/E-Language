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
            }));
        }
    }

    assert_eq!(
        ec_semantic::MEMORY_MODULE_CANONICAL,
        "elib.memory",
        "canonical module identity"
    );
}

#[test]
fn bilingual_memory_headers_document_the_same_api_without_macros() {
    let root = repo_root();
    let french =
        fs::read_to_string(root.join("elib/memory/memoire.eh")).expect("read French memory header");
    let english =
        fs::read_to_string(root.join("elib/memory/memory.eh")).expect("read English memory header");

    for name in ["MemoireAllouer<T>", "MemoireLiberer", "MemoireReallouer<T>"] {
        assert!(french.contains(name), "French header is missing {name}");
    }
    for name in ["MemoryAllocate<T>", "MemoryFree", "MemoryReallocate<T>"] {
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
