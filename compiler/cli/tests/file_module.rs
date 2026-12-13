//! Contract tests for the built-in `elib.file` module metadata and headers.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn file_module_metadata_and_headers_match_the_contract() {
    let root = repo_root();
    let metadata = fs::read_to_string(root.join("elib/file/module.toml")).expect("file metadata");
    assert!(metadata.contains("schema = 2"));
    assert!(metadata.contains("canonical = \"elib.file\""));
    assert!(metadata.contains("french = \"fichier.eh\""));
    assert!(metadata.contains("english = \"file.eh\""));
    assert!(metadata.contains("french = \"Fichier\""));
    assert!(metadata.contains("english = \"File\""));
    assert!(metadata.contains("operation = \"write\""));
    assert!(metadata.contains("arguments = [\"string\", \"text_source\"]"));
    assert!(metadata.contains("return_contract = \"boolean\""));
    assert!(metadata.contains("runtime = [\"file\"]"));

    for header in ["fichier.eh", "file.eh"] {
        let text = fs::read_to_string(root.join("elib/file").join(header))
            .unwrap_or_else(|error| panic!("{header}: {error}"));
        assert!(text.contains("elib.file"));
        assert!(!text.contains("#define"));
        assert!(!text.contains("#include"));
    }
}

#[test]
fn file_headers_resolve_only_through_the_standard_registry() {
    let temp = std::env::temp_dir().join(format!("ec-file-module-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).expect("temp");
    let source = temp.join("main.e");
    fs::write(
        &source,
        "@lang en;\n#include<file.eh>\nfunction main() { return 0; }\n",
    )
    .expect("source");
    let output = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("check")
        .arg(&source)
        .output()
        .expect("check");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = fs::remove_dir_all(&temp);
}
