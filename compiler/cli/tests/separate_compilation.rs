//! DO025 experimental separate-compilation differential tests.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = env::temp_dir().join(format!(
            "ec-do025-separate-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(&path, contents).expect("fixture");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_with(separate: bool, source: &Path, cwd: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
    command.arg("run").arg(source).args(extra).current_dir(cwd);
    if separate {
        command.env("EC_SEPARATE_COMPILATION", "1");
    }
    command.output().expect("ec run")
}

fn assert_matches_single_unit(temp: &TempDir, source: &str, extra: &[&str]) {
    let single = run_with(false, Path::new(source), &temp.path, extra);
    let separate = run_with(true, Path::new(source), &temp.path, extra);
    assert!(
        single.status.success(),
        "single-unit failed: {}",
        String::from_utf8_lossy(&single.stderr)
    );
    assert!(
        separate.status.success(),
        "separate failed: {}",
        String::from_utf8_lossy(&separate.stderr)
    );
    assert_eq!(single.stdout, separate.stdout, "{source}");
    assert_eq!(single.status.code(), separate.status.code(), "{source}");
}

#[test]
fn separate_backend_matches_single_unit_for_multiple_modules() {
    let temp = TempDir::new("differential");
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { return left + right; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 22); return 0; }\n",
    );
    assert_matches_single_unit(&temp, "main.e", &[]);
}

#[test]
fn separate_backend_preserves_mixed_language_examples() {
    if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = [
        ("examples/modular/mixed/french_library/main.e", "25\n"),
        ("examples/modular/mixed/mathematics/main.e", "9\n"),
        (
            "examples/modular/mixed/dynamic_strings/main.e",
            "Bonjour Easy C\n14\n",
        ),
        (
            "examples/modular/mixed/stabilized_collection/main.e",
            "100\n",
        ),
    ];
    for (source, expected) in cases {
        let output = run_with(true, Path::new(source), &root, &[]);
        assert!(
            output.status.success(),
            "{source}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{source}"
        );
    }
}

#[test]
fn separate_backend_links_native_scalar_calls() {
    if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = run_with(
        true,
        Path::new("examples/modular/mixed/native_interop/main.e"),
        &root,
        &[
            "--c-source",
            "examples/native/scalar.c",
            "--native-header",
            "examples/native/scalar.h",
            "--native-include",
            "examples/native",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}
