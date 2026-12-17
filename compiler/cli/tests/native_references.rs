//! DO024 canonical native C interoperability references.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn compiler_works(value: &str) -> bool {
    if value.trim().is_empty() {
        return false;
    }
    let name = Path::new(value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(value)
        .to_ascii_lowercase();
    let mut command = Command::new(value);
    if name == "cl" || name == "cl.exe" || name.contains("clang-cl") {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    match command.output() {
        Ok(output) if name == "cl" || name == "cl.exe" || name.contains("clang-cl") => {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            text.to_ascii_lowercase().contains("microsoft")
        }
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}

fn native_compiler() -> String {
    for variable in ["EC_CC", "CC"] {
        if let Ok(value) = env::var(variable) {
            if compiler_works(&value) {
                return value;
            }
        }
    }
    #[cfg(windows)]
    let candidates = ["cl", "clang", "gcc", "cc"];
    #[cfg(not(windows))]
    let candidates = ["cc", "gcc", "clang"];
    for candidate in candidates {
        if compiler_works(candidate) {
            return candidate.to_string();
        }
    }
    "cc".to_string()
}

fn native_available() -> bool {
    compiler_works(&native_compiler())
}

fn require_native() -> bool {
    if native_available() {
        return true;
    }
    assert!(
        env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none(),
        "EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found"
    );
    eprintln!("skipping native test: no C17 compiler");
    false
}

fn run_reference(source: &str) -> String {
    let root = repo_root();
    let output = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("run")
        .arg(source)
        .arg("--c-source")
        .arg("examples/native/scalar.c")
        .arg("--native-header")
        .arg("examples/native/scalar.h")
        .arg("--native-include")
        .arg("examples/native")
        .current_dir(&root)
        .output()
        .expect("run native reference");
    assert!(
        output.status.success(),
        "{source}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn native_scalar_references_execute_bilingually_and_modularly() {
    if !require_native() {
        return;
    }
    assert_eq!(
        run_reference("examples/en/native_scalar.e"),
        "42\n42\n10.5\ntrue\n"
    );
    assert_eq!(
        run_reference("examples/fr/natif_scalaire.e"),
        "42\n42\n10.5\nvrai\n"
    );
    assert_eq!(
        run_reference("examples/modular/mixed/native_interop/main.e"),
        "42\n"
    );
    assert_eq!(
        run_reference("examples/modular/mixed/native_interop_reverse/principal.e"),
        "42\n"
    );
}
