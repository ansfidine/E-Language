//! Strict C17 reference-program compilation and execution.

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
            "ec-c17-reference-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join(relative)
}

fn compiler() -> Option<(String, bool)> {
    let value = env::var("EC_CC")
        .or_else(|_| env::var("CC"))
        .unwrap_or_else(|_| "cc".to_string());
    if value.trim().is_empty() {
        return None;
    }
    let name = Path::new(&value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&value)
        .to_ascii_lowercase();
    let msvc = name == "cl" || name == "cl.exe" || name.contains("clang-cl");
    let mut command = Command::new(&value);
    if msvc {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    match command.output() {
        Ok(output) => if msvc {
            format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .to_ascii_lowercase()
            .contains("microsoft")
        } else {
            output.status.success()
        }
        .then_some((value, msvc)),
        Err(_) => None,
    }
}

fn compile_reference(compiler: &(String, bool), sources: &[PathBuf], executable: &Path) -> bool {
    let (program, msvc) = compiler;
    let mut command = Command::new(program);
    if *msvc {
        command
            .arg("/nologo")
            .arg("/std:c17")
            .arg("/W4")
            .arg("/WX")
            .arg("/D_CRT_SECURE_NO_WARNINGS=1");
        command.arg(format!("/Fe:{}", executable.display()));
        for source in sources {
            command.arg(source);
        }
    } else {
        command
            .arg("-std=c17")
            .arg("-Wall")
            .arg("-Wextra")
            .arg("-Werror")
            .arg("-pedantic")
            .arg("-ffp-contract=off")
            .arg("-O2")
            .arg("-o")
            .arg(executable);
        for source in sources {
            command.arg(source);
        }
        command.arg("-lm");
    }
    match command.output() {
        Ok(output) => {
            if !output.status.success() {
                eprintln!(
                    "C17 compiler failed:\nstdout={}\nstderr={}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            output.status.success()
        }
        Err(error) => {
            eprintln!("cannot run C17 compiler: {error}");
            false
        }
    }
}

fn run_case(compiler: &(String, bool), label: &str, sources: &[&str], expected: &str) {
    run_case_with_inputs(compiler, label, sources, expected, &[]);
}

fn run_case_with_inputs(
    compiler: &(String, bool),
    label: &str,
    sources: &[&str],
    expected: &str,
    inputs: &[(&str, &str)],
) {
    let temp = TempDir::new(label);
    let executable = temp.path.join("reference");
    for (source, target) in inputs {
        fs::copy(fixture(source), temp.path.join(target)).expect("C17 fixture");
    }
    let sources: Vec<PathBuf> = sources.iter().map(|source| fixture(source)).collect();
    assert!(
        compile_reference(compiler, &sources, &executable),
        "{label}: strict C17 compilation failed"
    );
    let output: Output = Command::new(&executable)
        .current_dir(&temp.path)
        .output()
        .expect("run C17 reference");
    assert!(
        output.status.success(),
        "{label}: reference failed with {}\nstderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    // Windows C runtimes translate `\n` to CRLF unless a program requests
    // binary mode; the reference programs intentionally stay portable C17.
    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    assert_eq!(stdout, expected, "{label}: unexpected output");
}

#[test]
fn traditional_c17_references_compile_and_execute() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found");
        }
        eprintln!("skipping C17 reference tests: no C17 compiler found");
        return;
    };
    run_case(
        &compiler,
        "modular-calculation",
        &[
            "examples/reference/c17/modular/calculation/calculation.c",
            "examples/reference/c17/modular/calculation/main.c",
        ],
        "25\n27\n",
    );
    run_case(
        &compiler,
        "point",
        &[
            "examples/reference/c17/modular/point/point.c",
            "examples/reference/c17/modular/point/main.c",
        ],
        "30\n",
    );
    run_case(
        &compiler,
        "dynamic-array",
        &["examples/reference/c17/dynamic_array.c"],
        "10\n20\n30\n",
    );
    run_case(
        &compiler,
        "extended-memory",
        &["examples/reference/c17/extended_memory.c"],
        "16\n5\n5\n10\n5\n",
    );
    run_case(
        &compiler,
        "stabilized-collection",
        &["examples/reference/c17/stabilized_collection.c"],
        "Initial length:\n5\n10\n20\n35\n40\n50\n100\n100\n100\nSum:\n455\nFinal length:\n0\n",
    );
    run_case(
        &compiler,
        "stabilized-memory",
        &["examples/reference/c17/stabilized_memory.c"],
        "20\n99\n10\n10\n50\n10\n",
    );
    run_case(
        &compiler,
        "modular-stabilized-collection",
        &[
            "examples/reference/c17/modular/stabilized_collection/statistics.c",
            "examples/reference/c17/modular/stabilized_collection/main.c",
        ],
        "100\n",
    );
    run_case(
        &compiler,
        "file-writing",
        &["examples/reference/c17/file_writing.c"],
        "File saved.\n",
    );
    run_case(
        &compiler,
        "file-resource-basic",
        &["examples/reference/c17/file_resources/basic.c"],
        "14\n",
    );
    run_case_with_inputs(
        &compiler,
        "file-reading-beginner",
        &["examples/reference/c17/file_reading/beginner.c"],
        "Bonjour Easy C\n14\n",
        &[("examples/fixtures/file_reading.txt", "data.txt")],
    );
    run_case_with_inputs(
        &compiler,
        "file-reading-advanced",
        &["examples/reference/c17/file_reading/advanced.c"],
        "Bonjour Easy C\n14\ntrue\n",
        &[("examples/fixtures/file_reading.txt", "data.txt")],
    );
    run_case(
        &compiler,
        "native-scalar",
        &[
            "examples/reference/c17/native_scalar.c",
            "examples/native/scalar.c",
        ],
        "42\n",
    );
    run_case(
        &compiler,
        "separate-calculation",
        &[
            "examples/reference/c17/separate/calculation.c",
            "examples/reference/c17/separate/main.c",
        ],
        "42\n",
    );
    run_case(
        &compiler,
        "math-basic",
        &["examples/reference/c17/mathematics/basic.c"],
        "25\n10\n20\n8\n9\n3\n-3\n-2\n",
    );
    run_case(
        &compiler,
        "math-geometry",
        &["examples/reference/c17/mathematics/geometry.c"],
        "5\n",
    );
    run_case(
        &compiler,
        "math-trigonometry",
        &["examples/reference/c17/mathematics/trigonometry.c"],
        "0\n1\n0\n",
    );
    run_case(
        &compiler,
        "math-advanced",
        &["examples/reference/c17/mathematics/advanced.c"],
        "true\n99\n9\ntrue\n",
    );
    run_case(
        &compiler,
        "math-mixed-square",
        &["examples/reference/c17/mathematics/mixed_square.c"],
        "9\n",
    );
    run_case(
        &compiler,
        "math-reverse-square",
        &["examples/reference/c17/mathematics/reverse_square.c"],
        "16\n",
    );
    run_case(
        &compiler,
        "combined-elib",
        &["examples/reference/c17/combined_elib.c"],
        "Bonjour Easy C\n14\n3\n8\n",
    );
    run_case(
        &compiler,
        "dynamic-string-create",
        &["examples/reference/c17/dynamic_strings/create_display.c"],
        "Bonjour Easy C\n14\n",
    );
    run_case(
        &compiler,
        "dynamic-string-reserve",
        &["examples/reference/c17/dynamic_strings/reserve_clear.c"],
        "7\n0\nEasy C\n",
    );
    run_case(
        &compiler,
        "dynamic-string-compare",
        &["examples/reference/c17/dynamic_strings/compare.c"],
        "0\n-1\n1\n",
    );
    run_case(
        &compiler,
        "dynamic-string-utf8",
        &["examples/reference/c17/dynamic_strings/utf8_lengths.c"],
        "7\n5\n6\n10\n4\n",
    );
    run_case(
        &compiler,
        "dynamic-string-nul",
        &["examples/reference/c17/dynamic_strings/embedded_nul.c"],
        "A\0B\n3\n",
    );
    run_case(
        &compiler,
        "dynamic-string-reset",
        &["examples/reference/c17/dynamic_strings/reset_reuse.c"],
        "Bonjour\nagain\n",
    );
    run_case(
        &compiler,
        "modular-dynamic-string",
        &[
            "examples/reference/c17/modular/dynamic_strings/text.c",
            "examples/reference/c17/modular/dynamic_strings/main.c",
        ],
        "Bonjour Easy C\n14\n",
    );
    run_case(
        &compiler,
        "file-resource-append",
        &["examples/reference/c17/file_resources/append.c"],
        "14\n",
    );
    run_case(
        &compiler,
        "file-resource-exists",
        &["examples/reference/c17/file_resources/exists.c"],
        "exists\n",
    );
    run_case(
        &compiler,
        "file-resource-size",
        &["examples/reference/c17/file_resources/size.c"],
        "7\n",
    );
    run_case(
        &compiler,
        "file-resource-queries",
        &["examples/reference/c17/file_resources/queries.c"],
        "5\n",
    );
    run_case(
        &compiler,
        "modular-file-resources",
        &[
            "examples/reference/c17/modular/file_resources/report.c",
            "examples/reference/c17/modular/file_resources/main.c",
        ],
        "14\n",
    );
    run_case(
        &compiler,
        "modular-student-report",
        &[
            "examples/reference/c17/modular/student_report/report.c",
            "examples/reference/c17/modular/student_report/main.c",
        ],
        "Report saved.\n",
    );
    run_case(
        &compiler,
        "modular-dynamic-array",
        &[
            "examples/reference/c17/modular/dynamic_array/array_ops.c",
            "examples/reference/c17/modular/dynamic_array/main.c",
        ],
        "3\n4\n60\n5\n7\n74\n",
    );
}
