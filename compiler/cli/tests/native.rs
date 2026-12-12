//! Native compilation and execution tests.
//!
//! These tests exercise the real C17 backend through the `ec` binary. They are
//! skipped only when no compiler is installed; CI sets
//! `EC_REQUIRE_NATIVE_TESTS=1` so a missing toolchain is a hard failure.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn run_project_files(label: &str, root: &str, files: &[(&str, &str)]) -> Output {
    let temp = TempDir::new(label);
    let mut root_path = temp.path().to_path_buf();
    for (relative, source) in files {
        let path = temp.path().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create project directory");
        }
        fs::write(&path, source).expect("write project source");
        if *relative == root {
            root_path = path;
        }
    }
    ec().arg("run")
        .arg(&root_path)
        .output()
        .expect("run modular project")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join(relative)
}

fn native_required() -> bool {
    env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some()
}

fn probe(program: &str) -> bool {
    let name = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program)
        .to_ascii_lowercase();
    let msvc = name == "cl" || name == "cl.exe" || name.contains("clang-cl");
    let mut command = Command::new(program);
    if msvc {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    match command.output() {
        Ok(output) => {
            if msvc {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                text.to_ascii_lowercase().contains("microsoft")
            } else {
                output.status.success()
            }
        }
        Err(_) => false,
    }
}

fn compiler_available() -> bool {
    if let Ok(value) = env::var("EC_CC").or_else(|_| env::var("CC")) {
        if !value.trim().is_empty() {
            return probe(&value);
        }
    }
    let candidates: &[&str] = if cfg!(windows) {
        &["cl", "clang", "gcc", "cc"]
    } else {
        &["cc", "gcc", "clang"]
    };
    candidates.iter().any(|candidate| probe(candidate))
}

fn ensure_native() -> bool {
    if compiler_available() {
        return true;
    }
    if native_required() {
        panic!("EC_REQUIRE_NATIVE_TESTS is set but no native C17 compiler was found");
    }
    eprintln!("skipping native test: no C17 compiler found");
    false
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path =
            env::temp_dir().join(format!("ec-native-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run_source(label: &str, source: &str) -> Output {
    let temp = TempDir::new(label);
    let path = temp.path().join("program.e");
    fs::write(&path, source).expect("write source");
    ec().arg("run").arg(&path).output().expect("run ec")
}

fn run_source_with_profile(label: &str, source: &str, profile: &str) -> Output {
    let temp = TempDir::new(label);
    let path = temp.path().join("program.e");
    fs::write(&path, source).expect("write source");
    ec().arg("run")
        .arg(&path)
        .arg(profile)
        .output()
        .expect("run ec")
}

fn assert_stdout(output: &Output, expected: &str) {
    assert!(
        output.status.success(),
        "status={:?}\nstdout={}\nstderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        expected.as_bytes(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn french_hello_world_compiles_and_runs() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "hello-fr",
        "@lang fr;\nfonction principal() {\n    afficher \"Bonjour le monde !\";\n    returner 0;\n}\n",
    );
    assert_stdout(&output, "Bonjour le monde !\n");
}

#[test]
fn english_hello_world_compiles_and_runs() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "hello-en",
        "@lang en;\nfunction main() {\n    display \"Hello, World!\";\n    return 0;\n}\n",
    );
    assert_stdout(&output, "Hello, World!\n");
}

#[test]
fn arithmetic_and_prelude_reference_matches_expected_output() {
    if !ensure_native() {
        return;
    }
    let file = fixture("examples/en/arithmetic.e");
    let output = ec().arg("run").arg(file).output().expect("run arithmetic");
    assert_stdout(&output, "15\n5\n50\n2\n0\n15\n5\n50\n2\n0\n");

    let french = fixture("examples/fr/arithmetic.e");
    let output = ec()
        .arg("run")
        .arg(french)
        .output()
        .expect("run arithmetic fr");
    assert_stdout(&output, "15\n5\n50\n2\n0\n15\n5\n50\n2\n0\n");
}

#[test]
fn functions_forward_calls_and_typed_values_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "functions",
        "@lang en;\n\
         function main() {\n\
             display later(5);\n\
             display square(6);\n\
             return 0;\n\
         }\n\
         function integer later(integer value) { return value + 1; }\n\
         function integer square(integer value) { return value * value; }\n",
    );
    assert_stdout(&output, "6\n36\n");
}

#[test]
fn pointers_and_nested_pointers_read_and_write() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "pointers",
        "@lang en;\n\
         function main() {\n\
             define integer age = 19;\n\
             define Pointer<integer> ptr = PointerAddress(age);\n\
             define Pointer<Pointer<integer>> nested = PointerAddress(ptr);\n\
             PointerValue(ptr) = 25;\n\
             display age;\n\
             display PointerValue(PointerValue(nested));\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "25\n25\n");
}

#[test]
fn utf8_strings_characters_and_embedded_nul_are_preserved() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "utf8",
        "@lang en;\n\
         function main() {\n\
             display \"ASCII\";\n\
             display \"Français: été\";\n\
             display \"中文\";\n\
             display \"العربية\";\n\
             display \"😀\";\n\
             display \"quote: \\\" slash: \\\\\";\n\
             display \"nul:a\\0b\";\n\
             display 'é';\n\
             display '😀';\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(
        &output,
        "ASCII\nFrançais: été\n中文\nالعربية\n😀\nquote: \" slash: \\\nnul:a\0b\né\n😀\n",
    );
}

#[test]
fn floating_point_special_values_have_stable_spellings() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "float-specials",
        "@lang en;\n\
         function main() {\n\
             display 1.0 / 0.0;\n\
             display -1.0 / 0.0;\n\
             display 0.0 / 0.0;\n\
             display -0.0;\n\
             display 1.5;\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "inf\n-inf\nnan\n-0\n1.5\n");
}

#[test]
fn boolean_display_follows_the_source_language() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "bool-en",
        "@lang en;\nfunction main() { display true; display false; return 0; }\n",
    );
    assert_stdout(&english, "true\nfalse\n");

    let french = run_source(
        "bool-fr",
        "@lang fr;\nfonction principal() { afficher vrai; afficher faux; returner 0; }\n",
    );
    assert_stdout(&french, "vrai\nfaux\n");
}

#[test]
fn explicit_conversions_execute_and_reject_out_of_range_values() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "conversions",
        "@lang en;\n\
         function main() {\n\
             display convert<integer>(19.95);\n\
             display convert<byte>(255.9);\n\
             display convert<long>(-9223372036854775808.0);\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "19\n255\n-9223372036854775808\n");

    let output = run_source(
        "conversion-error",
        "@lang en;\n\
         function main() {\n\
             define double value = 1e300;\n\
             display convert<integer>(value);\n\
             return 0;\n\
         }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0009"), "{stderr}");
    assert!(stderr.contains("program.e:4"), "{stderr}");
}

#[test]
fn checked_integer_overflow_terminates_with_runtime_diagnostic() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "overflow",
        "@lang en;\n\
         function main() {\n\
             define integer value = 2147483647;\n\
             display value + 1;\n\
             return 0;\n\
         }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0001"), "{stderr}");
    assert!(stderr.contains("overflow"), "{stderr}");
}

#[test]
fn division_remainder_and_signed_minimum_errors_terminate() {
    if !ensure_native() {
        return;
    }
    let division = run_source(
        "divzero",
        "@lang fr;\n\
         fonction principal() {\n\
             definir entier a = 10;\n\
             definir entier b = 0;\n\
             afficher a / b;\n\
             returner 0;\n\
         }\n",
    );
    assert_eq!(division.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&division.stderr);
    assert!(stderr.contains("E-R0004"), "{stderr}");
    assert!(stderr.contains("zéro"), "{stderr}");

    let remainder = run_source(
        "minrem",
        "@lang en;\n\
         function main() {\n\
             define integer minimum = -2147483648;\n\
             define integer minus_one = -1;\n\
             display minimum % minus_one;\n\
             return 0;\n\
         }\n",
    );
    assert_eq!(remainder.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&remainder.stderr).contains("E-R0007"));
}

#[test]
fn evaluation_order_is_left_to_right_with_exactly_once_calls() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "evaluation-order",
        "@lang en;\n\
         function integer first() { display 1; return 1; }\n\
         function integer second() { display 2; return 2; }\n\
         function integer pair(integer a, integer b) { return a * 10 + b; }\n\
         function main() {\n\
             display first() + second();\n\
             display pair(first(), second());\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "1\n2\n3\n1\n2\n12\n");
}

#[test]
fn binary32_constant_and_runtime_results_match() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "binary32",
        "@lang en;\n\
         function main() {\n\
             define integer result = convert<integer>(\n\
                 (convert<decimal>(16777216) + 1.0)\n\
                 - convert<decimal>(16777216)\n\
             );\n\
             display result;\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "0\n");
}

#[test]
fn missing_entry_point_and_unresolved_includes_fail_without_executable() {
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("build-errors");
    let library = temp.path().join("library.e");
    fs::write(
        &library,
        "@lang en;\nfunction integer helper(integer x) { return x + 1; }\n",
    )
    .expect("write library");
    let executable = temp.path().join("library");
    let output = ec()
        .args(["build", library.to_str().unwrap(), "-o"])
        .arg(&executable)
        .output()
        .expect("build library");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-C0002"));
    assert!(!executable.exists());

    let include = temp.path().join("include.e");
    fs::write(
        &include,
        "@lang en;\n#include<missing.eh>\nfunction main() { return 0; }\n",
    )
    .expect("write include");
    let output = ec()
        .args(["build", include.to_str().unwrap(), "-o"])
        .arg(temp.path().join("include"))
        .output()
        .expect("build include");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-C0001"));
}

#[test]
fn paths_with_spaces_build_and_run() {
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("spaces");
    let spaced = temp.path().join("source dir with spaces");
    fs::create_dir_all(&spaced).expect("create spaced dir");
    let source = spaced.join("hello program.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"space ok\"; return 0; }\n",
    )
    .expect("write spaced source");
    let executable = spaced.join(if cfg!(windows) {
        "hello program.exe"
    } else {
        "hello program"
    });
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .arg("--release")
        .output()
        .expect("build spaced");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(&executable).output().expect("run spaced");
    assert_stdout(&run, "space ok\n");
}

#[test]
fn keep_c_and_translate_preserve_generated_source() {
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("keep-c");
    let source = temp.path().join("keep.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"keep\"; return 0; }\n",
    )
    .expect("write source");
    let executable = temp.path().join("keep");
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .arg("--keep-c")
        .output()
        .expect("build keep");
    assert!(output.status.success());
    let kept = executable.with_extension("c");
    assert!(kept.exists(), "{}", kept.display());
    let c_source = fs::read_to_string(&kept).expect("read kept C");
    assert!(c_source.contains("int main(void)"));

    let translated = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .output()
        .expect("translate");
    assert!(translated.status.success());
    let stdout = String::from_utf8_lossy(&translated.stdout);
    assert!(stdout.contains("#line"));
    assert!(stdout.contains("int main(void)"));
}

#[test]
fn debug_and_release_do_not_change_arithmetic_results() {
    if !ensure_native() {
        return;
    }
    let source = fixture("examples/en/arithmetic.e");
    let debug = ec()
        .arg("run")
        .arg(&source)
        .arg("--debug")
        .output()
        .expect("debug run");
    let release = ec()
        .arg("run")
        .arg(&source)
        .arg("--release")
        .output()
        .expect("release run");
    assert!(debug.status.success());
    assert!(release.status.success());
    assert_eq!(debug.stdout, release.stdout);
}

#[cfg(unix)]
#[test]
fn native_compiler_failure_is_reported_without_false_success() {
    use std::os::unix::fs::PermissionsExt;

    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("compiler-failure");
    let script = temp.path().join("failing-cc");
    fs::write(
        &script,
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo fake-cc; exit 0; fi\necho 'fake compiler error' >&2\nexit 1\n",
    )
    .expect("write script");
    let mut permissions = fs::metadata(&script).expect("metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("chmod");

    let source = temp.path().join("fail.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"no\"; return 0; }\n",
    )
    .expect("write source");
    let executable = temp.path().join("fail");
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .env("EC_CC", &script)
        .output()
        .expect("build with failing compiler");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("fake compiler error"), "{stderr}");
    assert!(!stderr.contains("built `"), "{stderr}");
    assert!(!executable.exists());
}

#[test]
fn runtime_conversion_boundaries_cover_all_integer_widths() {
    if !ensure_native() {
        return;
    }
    let accepted = run_source(
        "conversion-boundaries",
        "@lang en;\n\
         function main() {\n\
             define double b = 255.9;\n\
             define double s = -32768.9;\n\
             define double i = 2147483647.9;\n\
             define double l = -9223372036854775808.0;\n\
             display convert<byte>(b);\n\
             display convert<short>(s);\n\
             display convert<integer>(i);\n\
             display convert<long>(l);\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&accepted, "255\n-32768\n2147483647\n-9223372036854775808\n");

    for (ty, value) in [
        ("byte", "256.0"),
        ("short", "32768.0"),
        ("integer", "2147483648.0"),
        ("long", "9223372036854775808.0"),
    ] {
        let source = format!(
            "@lang en;\nfunction main() {{ define double v = {value}; display convert<{ty}>(v); return 0; }}\n"
        );
        let output = run_source("conversion-boundary-error", &source);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{ty} {value}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("E-R0009"),
            "{ty} {value}"
        );
    }
}

#[test]
fn checked_runtime_helpers_cover_every_integer_error_code() {
    if !ensure_native() {
        return;
    }
    let cases = [
        (
            "sub",
            "define integer minimum = -2147483648; display minimum - 1;",
            "E-R0002",
        ),
        (
            "mul",
            "define integer value = 46341; display value * value;",
            "E-R0003",
        ),
        (
            "rem-zero",
            "define integer value = 10; define integer zero = 0; display value % zero;",
            "E-R0005",
        ),
        (
            "min-div",
            "define integer minimum = -2147483648; define integer minus_one = -1; display minimum / minus_one;",
            "E-R0006",
        ),
        (
            "neg",
            "define integer minimum = -2147483648; display -minimum;",
            "E-R0008",
        ),
    ];
    for (label, body, code) in cases {
        let source = format!("@lang en;\nfunction main() {{ {body} return 0; }}\n");
        let output = run_source(label, &source);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(code),
            "{label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn c17_trigraph_sequences_are_preserved_in_native_output() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "trigraphs",
        "@lang en;\nfunction main() {\n    display \"??=??/??'??(??)??!??<??>??-\";\n    display \"What??! and ? alone\";\n    return 0;\n}\n",
    );
    assert_stdout(
        &output,
        "??=??/??'??(??)??!??<??>??-\nWhat??! and ? alone\n",
    );
}

#[cfg(unix)]
#[test]
fn paths_with_comment_delimiters_quotes_and_unicode_build_safely() {
    use std::os::unix::fs::PermissionsExt;
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("weird-path");
    let directory = temp.path().join("a* q??=");
    fs::create_dir_all(&directory).expect("create weird dir");
    let source = directory.join("b\"c\\ d é.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"weird path ok\"; return 0; }\n",
    )
    .expect("write source");
    let output = ec()
        .arg("run")
        .arg(&source)
        .output()
        .expect("run weird path");
    assert_stdout(&output, "weird path ok\n");

    let translated = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .output()
        .expect("translate weird path");
    assert!(translated.status.success());
    let c_source = String::from_utf8_lossy(&translated.stdout);
    for line in c_source.lines() {
        if line.trim_start().starts_with("/*") {
            assert!(
                !line.contains("a*/b"),
                "user path leaked into generated comment: {line}"
            );
        }
    }
    fs::metadata(&source)
        .expect("source metadata")
        .permissions()
        .set_mode(0o644);
}

#[test]
fn decimal_and_double_literal_rounding_is_consistent_at_runtime() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "literal-rounding",
        "@lang en;\n\
         function main() {\n\
             display 0.1;\n\
             define decimal d = 0.1;\n\
             display d;\n\
             define double x = 0.1;\n\
             display x;\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(
        &output,
        "0.10000000000000001\n0.100000001\n0.10000000000000001\n",
    );
}

#[cfg(unix)]
fn fake_compiler(workspace: &TempDir) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script = workspace.path().join("fake-cc");
    fs::write(
        &script,
        r#"#!/bin/sh
if [ "$1" = "--version" ]; then
    echo "fake-cc 1.0"
    exit 0
fi
out=""
while [ "$#" -gt 0 ]; do
    if [ "$1" = "-o" ]; then
        shift
        out=$1
    fi
    shift
done
case "${EC_FAKE_MODE:-}" in
    no-output)
        exit 0
        ;;
    partial)
        if [ -n "$out" ]; then
            printf 'partial-artifact' > "$out"
        fi
        exit 1
        ;;
    valid)
        if [ -z "$out" ]; then
            exit 2
        fi
        printf '#!/bin/sh\necho fake-ok\n' > "$out"
        chmod +x "$out"
        exit 0
        ;;
    *)
        echo "fake-cc: unknown mode" >&2
        exit 2
        ;;
esac
"#,
    )
    .expect("write fake compiler");
    let mut permissions = fs::metadata(&script).expect("metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("chmod");
    script
}

#[cfg(unix)]
#[test]
fn native_publication_is_transactional_for_simulated_compilers() {
    let workspace = TempDir::new("artifact-integrity");
    let source = workspace.path().join("program.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"source\"; return 0; }\n",
    )
    .expect("write source");
    let compiler = fake_compiler(&workspace);
    let destination = workspace.path().join("program");
    let build = |mode: &str, destination: &Path| {
        ec().arg("build")
            .arg(&source)
            .arg("-o")
            .arg(destination)
            .env("EC_CC", &compiler)
            .env("EC_FAKE_MODE", mode)
            .output()
            .expect("run fake build")
    };

    // Success without an artifact must not publish or report success.
    let output = build("no-output", &destination);
    assert_eq!(output.status.code(), Some(1));
    assert!(!destination.exists());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("built `"));

    // Failure after producing a partial artifact must preserve the destination.
    fs::write(&destination, b"OLD-EXECUTABLE").expect("seed destination");
    let output = build("partial", &destination);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        fs::read(&destination).expect("read destination"),
        b"OLD-EXECUTABLE"
    );

    // A valid replacement is published and executable.
    let output = build("valid", &destination);
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("built `"));
    let run = Command::new(&destination)
        .output()
        .expect("run fake executable");
    assert_eq!(run.stdout, b"fake-ok\n");

    // A directory destination is rejected before compilation and left intact.
    let directory = workspace.path().join("directory-output");
    fs::create_dir_all(&directory).expect("create directory");
    let output = build("valid", &directory);
    assert_eq!(output.status.code(), Some(2));
    assert!(directory.is_dir());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is a directory"));

    for entry in fs::read_dir(workspace.path()).expect("read workspace") {
        let name = entry.expect("entry").file_name();
        assert!(
            !name.to_string_lossy().starts_with("ec-build-"),
            "staging directory was not cleaned up: {}",
            name.to_string_lossy()
        );
    }
    let _ = fs::remove_file(&destination);
}

#[cfg(unix)]
#[test]
fn unwritable_output_directory_fails_before_native_compilation() {
    use std::os::unix::fs::PermissionsExt;

    let workspace = TempDir::new("unwritable");
    let source = workspace.path().join("program.e");
    fs::write(
        &source,
        "@lang en;\nfunction main() { display \"never compiled\"; return 0; }\n",
    )
    .expect("write source");
    let output_dir = workspace.path().join("readonly");
    fs::create_dir_all(&output_dir).expect("create readonly dir");
    fs::set_permissions(&output_dir, fs::Permissions::from_mode(0o500)).expect("make readonly");

    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(output_dir.join("program"))
        .output()
        .expect("run ec");
    let _ = fs::set_permissions(&output_dir, fs::Permissions::from_mode(0o700));
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("staging directory"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output_dir.join("program").exists());
}

#[test]
fn generated_helper_like_identifiers_do_not_collide() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "identifier-collisions",
        "@lang en;\n\
         function integer ec_add_i32(integer a, integer b) { return a + b; }\n\
         function integer ec_display_string(integer a, integer b) { return a * b; }\n\
         function main() {\n\
             define integer ec_t_0 = 10;\n\
             display ec_add_i32(ec_t_0, 2);\n\
             display ec_display_string(ec_t_0, 3);\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "12\n30\n");
}

#[test]
fn long_arithmetic_chains_lower_and_execute() {
    if !ensure_native() {
        return;
    }
    let mut expression = String::from("0");
    for _ in 0..120 {
        expression.push_str(" + 1");
    }
    let source = format!("@lang en;\nfunction main() {{ display {expression}; return 0; }}\n");
    let output = run_source("long-expression", &source);
    assert_stdout(&output, "120\n");
}

#[test]
fn french_and_english_conditionals_execute() {
    if !ensure_native() {
        return;
    }
    let french = run_source(
        "conditional-fr",
        "@lang fr;\nfonction principal() { definir entier age = 19; si (age >= 18) { afficher \"Majeur\"; } sinon { afficher \"Mineur\"; } returner 0; }\n",
    );
    assert_stdout(&french, "Majeur\n");
    let english = run_source(
        "conditional-en",
        "@lang en;\nfunction main() { define integer age = 17; if (age >= 18) { display \"Adult\"; } else { display \"Minor\"; } if (true) { display \"Always\"; } return 0; }\n",
    );
    assert_stdout(&english, "Minor\nAlways\n");
}

#[test]
fn while_and_do_while_loop_semantics_execute() {
    if !ensure_native() {
        return;
    }
    let zero_iterations = run_source(
        "while-zero",
        "@lang en;\nfunction main() { define integer i = 3; while (i < 3) { display i; i = i + 1; } display 9; return 0; }\n",
    );
    assert_stdout(&zero_iterations, "9\n");

    let do_once = run_source(
        "do-once",
        "@lang en;\nfunction main() { define integer i = 9; do { display i; i = i + 1; } while (i < 10); while (true) { display 7; break; } return 0; }\n",
    );
    assert_stdout(&do_once, "9\n7\n");

    let while_continue = run_source(
        "while-continue",
        "@lang en;\nfunction main() { define integer i = 0; while (i < 3) { i = i + 1; if (i == 2) { continue; } display i; } return 0; }\n",
    );
    assert_stdout(&while_continue, "1\n3\n");

    let do_continue = run_source(
        "do-continue",
        "@lang en;\nfunction main() { define integer i = 0; do { i = i + 1; if (i < 3) { continue; } display i; } while (i < 4); return 0; }\n",
    );
    assert_stdout(&do_continue, "3\n4\n");
}

#[test]
fn factorial_and_fibonacci_reference_programs_execute() {
    if !ensure_native() {
        return;
    }
    for file in ["examples/en/factorial.e", "examples/fr/factorial.e"] {
        let output = ec().arg("run").arg(fixture(file)).output().expect("run ec");
        assert_stdout(&output, "120\n");
    }
    for file in ["examples/en/fibonacci.e", "examples/fr/fibonacci.e"] {
        let output = ec().arg("run").arg(fixture(file)).output().expect("run ec");
        assert_stdout(&output, "0\n1\n1\n2\n3\n5\n8\n13\n21\n34\n");
    }
}

#[test]
fn factorial_overflow_inside_a_loop_is_checked() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "factorial-overflow",
        "@lang en;\n\
         function integer factorial(integer number) {\n\
             define integer result = 1;\n\
             for (define integer i = 2; i <= number; i = i + 1) { result = multiplication(result, i); }\n\
             return result;\n\
         }\n\
         function main() { display factorial(13); return 0; }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0003"));
    assert!(
        stderr.contains("program.e:") || stderr.contains("elib/prelude/arithmetic.e:"),
        "missing source mapping: {stderr}"
    );
}

#[test]
fn runtime_source_mapping_inside_a_loop_points_to_the_operation() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-source-map",
        "@lang en;\n\
         function main() {\n\
             define integer result = 1;\n\
             for (define integer i = 2; i <= 13; i = i + 1) { result = result * i; }\n\
             display result;\n\
             return 0;\n\
         }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0003"), "{stderr}");
    assert!(stderr.contains("program.e:4"), "{stderr}");
}

#[test]
fn break_and_continue_preserve_for_loop_update_and_nesting() {
    if !ensure_native() {
        return;
    }
    let for_flow = run_source(
        "break-continue",
        "@lang en;\n\
         function main() {\n\
             for (define integer i = 0; i < 10; i = i + 1) {\n\
                 if (i == 3) { continue; }\n\
                 if (i == 6) { break; }\n\
                 display i;\n\
             }\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&for_flow, "0\n1\n2\n4\n5\n");

    let nested = run_source(
        "nested-loops",
        "@lang en;\n\
         function main() {\n\
             for (define integer i = 0; i < 3; i = i + 1) {\n\
                 for (define integer j = 0; j < 3; j = j + 1) {\n\
                     if (j == 1) { continue; }\n\
                     if (j == 2) { break; }\n\
                     display i * 10 + j;\n\
                 }\n\
             }\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&nested, "0\n10\n20\n");
}

#[test]
fn short_circuit_logical_operators_are_lazy_and_exactly_once() {
    if !ensure_native() {
        return;
    }
    let source = "@lang en;\n\
         function boolean explode() { define integer zero = 0; display 99; display 1 / zero; return true; }\n\
         function boolean tick() { display 7; return true; }\n\
         function main() {\n\
             display false and explode();\n\
             display true or explode();\n\
             display false && !explode();\n\
             display true || !explode();\n\
             display true and tick();\n\
             return 0;\n\
         }\n";
    let skipped = run_source("short-circuit-skip", source);
    assert_stdout(&skipped, "false\ntrue\nfalse\ntrue\n7\ntrue\n");

    let release = run_source_with_profile("short-circuit-release", source, "--release");
    assert_stdout(&release, "false\ntrue\nfalse\ntrue\n7\ntrue\n");

    let evaluated = run_source(
        "short-circuit-evaluate",
        "@lang en;\n\
         function boolean explode() { define integer zero = 0; display 1 / zero; return true; }\n\
         function main() { display true and explode(); return 0; }\n",
    );
    assert_eq!(evaluated.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&evaluated.stderr).contains("E-R0004"));
}

#[test]
fn comparisons_cover_numeric_boolean_float_and_character_cases() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "comparisons",
        "@lang en;\n\
         function main() {\n\
             display 1 == 1;\n\
             display 1 != 2;\n\
             display 2 < 3;\n\
             display 3 <= 3;\n\
             display 4 > 3;\n\
             display 4 >= 5;\n\
             define boolean yes = true;\n\
             define boolean no = false;\n\
             display yes == yes;\n\
             display yes != no;\n\
             display 'a' < 'é';\n\
             define double nan = 0.0 / 0.0;\n\
             display nan == nan;\n\
             display nan != nan;\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(
        &output,
        "true\ntrue\ntrue\ntrue\ntrue\nfalse\ntrue\ntrue\ntrue\nfalse\ntrue\n",
    );
}

#[test]
fn recursive_factorial_and_definite_returns_execute() {
    if !ensure_native() {
        return;
    }
    for source in [
        "@lang en;\nfunction integer factorial(integer number) { if (number <= 1) { return 1; } return number * factorial(number - 1); }\nfunction main() { display factorial(5); return 0; }\n",
        "@lang fr;\nfonction entier factorielle(entier nombre) { si (nombre <= 1) { returner 1; } returner nombre * factorielle(nombre - 1); }\nfonction principal() { afficher factorielle(5); returner 0; }\n",
    ] {
        let output = run_source("recursive-factorial", source);
        assert_stdout(&output, "120\n");
    }
}

#[test]
fn logical_precedence_and_negation_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "precedence",
        "@lang en;\n\
         function main() {\n\
             display 1 + 2 * 3 == 7 and not false or false;\n\
             display (1 + 2) * 3 == 9 && !false;\n\
             display not (1 < 2) or 2 < 3;\n\
             return 0;\n\
         }\n",
    );
    assert_stdout(&output, "true\ntrue\ntrue\n");
}

#[test]
fn for_loop_omitted_clauses_and_break_are_supported() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "for-empty",
        "@lang en;\nfunction main() { define integer i = 0; for (;;) { display i; break; } return 0; }\n",
    );
    assert_stdout(&output, "0\n");
}

#[test]
fn control_flow_debug_and_release_are_equivalent() {
    if !ensure_native() {
        return;
    }
    let source = fixture("examples/en/factorial.e");
    let debug = ec()
        .arg("run")
        .arg(&source)
        .arg("--debug")
        .output()
        .expect("debug");
    let release = ec()
        .arg("run")
        .arg(&source)
        .arg("--release")
        .output()
        .expect("release");
    assert!(debug.status.success());
    assert!(release.status.success());
    assert_eq!(debug.stdout, release.stdout);
    assert_eq!(debug.stdout, b"120\n");
}

#[test]
fn french_named_logical_operators_short_circuit() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "logical-fr",
        "@lang fr;\n\
         fonction booleen exploser() { definir entier zero = 0; afficher 1 / zero; returner vrai; }\n\
         fonction principal() {\n\
             afficher faux et exploser();\n\
             afficher vrai ou exploser();\n\
             afficher non faux;\n\
             returner 0;\n\
         }\n",
    );
    assert_stdout(&output, "faux\nvrai\nvrai\n");
}

#[test]
fn division_by_zero_inside_a_loop_condition_is_checked_every_iteration() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-condition-error",
        "@lang en;\nfunction main() { define integer zero = 0; while (1 / zero == 0) { display 1; } return 0; }\n",
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-R0004"));

    let break_skips_condition = run_source(
        "do-break-condition",
        "@lang en;\nfunction main() { define integer zero = 0; do { display 1; break; } while (1 / zero == 0); return 0; }\n",
    );
    assert_stdout(&break_skips_condition, "1\n");
}

#[test]
fn do_while_with_unconditional_return_executes() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do-return",
        "@lang en;\nfunction integer value() { do { return 1; } while (false); }\nfunction main() { display value(); return 0; }\n",
    );
    assert_stdout(&output, "1\n");
}

#[test]
fn arrays_structures_and_nested_aggregates_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "aggregates",
        r#"@lang en;
struct Point { integer int; integer y; integer marks[2]; }
function main() {
    define integer values[3] = {10, 20, 30};
    define integer defaults[2];
    define Point point = {1, 2, {7, 8}};
    define Point copy = point;
    define Point points[2];
    points[1] = copy;
    values[1] = values[1] + points[1].int + defaults[0];
    display values[1];
    display points[1].marks[1];
    return 0;
}
"#,
    );
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "21\n8\n");
}

#[test]
fn pointer_member_access_and_assignment_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "pointer-member",
        r#"@lang en;
struct Point { integer x; integer y; }
function main() {
    define Point point = {5, 6};
    define Pointer<Point> pointer = PointerAddress(point);
    display PointerValue(pointer).x;
    PointerValue(pointer).y = 9;
    display point.y;
    return 0;
}
"#,
    );
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "5\n9\n");
}

#[test]
fn array_index_bounds_fail_at_runtime_with_e_r0010() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "bounds",
        r#"@lang en;
function main() {
    define integer values[2] = {1, 2};
    define integer index = -1;
    display values[index];
    return 0;
}
"#,
    );
    assert!(!output.status.success(), "out-of-bounds access succeeded");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("E-R0010"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn student_management_reference_examples_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    for relative in [
        "examples/en/student_management.e",
        "examples/fr/student_management.e",
    ] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run student management example");
        assert!(
            output.status.success(),
            "{relative} stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "102\n80\n",
            "{relative}"
        );
    }
}

#[test]
fn case_sensitive_identifiers_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "case-en",
        "@lang en;\nfunction main() { define integer age = 25; define integer Age = 30; display age; display Age; return 0; }\n",
    );
    assert_stdout(&english, "25\n30\n");
    let french = run_source(
        "case-fr",
        "@lang fr;\nfonction principal() { definir entier age = 25; definir entier Age = 30; afficher age; afficher Age; returner 0; }\n",
    );
    assert_stdout(&french, "25\n30\n");
}

#[test]
fn incorrect_keyword_capitalization_is_rejected_with_a_suggestion() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "keyword-case-en",
        "@lang en;\nDefine integer value = 1;\nfunction main() { return 0; }\n",
    );
    assert!(!english.status.success());
    let stderr = String::from_utf8_lossy(&english.stderr);
    assert!(stderr.contains("E-P0112"), "{stderr}");
    assert!(stderr.contains("define"), "{stderr}");

    let french = run_source(
        "keyword-case-fr",
        "@lang fr;\nfonction principal() { Definir entier valeur = 1; returner 0; }\n",
    );
    assert!(!french.status.success());
    let stderr = String::from_utf8_lossy(&french.stderr);
    assert!(stderr.contains("E-P0112"), "{stderr}");
    assert!(stderr.contains("definir"), "{stderr}");
}

#[test]
fn simplified_loop_reference_examples_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let mut outputs = Vec::new();
    for relative in [
        "examples/en/simplified_loops.e",
        "examples/fr/simplified_loops.e",
    ] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run simplified loop example");
        assert!(
            output.status.success(),
            "{relative} stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        outputs.push(String::from_utf8_lossy(&output.stdout).to_string());
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(
        outputs[0],
        "ascending\n0\n1\n2\n3\n4\n\
         descending\n5\n4\n3\n2\n1\n\
         step\n0\n2\n4\n6\n8\n10\n\
         explicit\n1\n2\n3\n\
         nested\n1\n2\n3\n2\n4\n6\n"
    );
}

#[test]
fn simplified_loop_boundaries_and_non_divisible_ranges() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-boundaries",
        r#"@lang en;
function main() {
    loop (from 2147483645 to 2147483647) { display counter; }
    loop (from -2147483646 to -2147483648) { display counter; }
    loop (from 7 to 7) { display counter; }
    loop (from 2147483640 to 2147483647 step 5) { display counter; }
    loop (from 0 to 10 step 3) { display counter; }
    loop (define byte b from 250 to 255 step 2) { display b; }
    loop (define byte b from 5 to 1 step 2) { display b; }
    loop (define long l from 9223372036854775805 to 9223372036854775807) { display l; }
    return 0;
}
"#,
    );
    assert_stdout(
        &output,
        "2147483645\n2147483646\n2147483647\n\
         -2147483646\n-2147483647\n-2147483648\n\
         7\n\
         2147483640\n2147483645\n\
         0\n3\n6\n9\n\
         250\n252\n254\n\
         5\n3\n1\n\
         9223372036854775805\n9223372036854775806\n9223372036854775807\n",
    );
}

#[test]
fn simplified_loop_break_continue_and_return_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-control",
        r#"@lang en;
function integer find(integer limit) {
    loop (from 0 to limit) {
        if (counter == 2) { return multiplication(counter, 10); }
    }
    return -1;
}
function main() {
    loop (from 0 to 5) {
        if (counter == 2) { continue; }
        display counter;
    }
    loop (from 0 to 5) {
        if (counter == 3) { break; }
        display counter;
    }
    loop (from 0 to 6 step 2) {
        if (counter == 4) { continue; }
        display counter;
    }
    display find(5);
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n3\n4\n5\n0\n1\n2\n0\n2\n6\n20\n");
}

#[test]
fn simplified_loop_range_expressions_are_evaluated_once_in_order() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-once",
        r#"@lang en;
function integer bump(Pointer<integer> value) {
    PointerValue(value) = PointerValue(value) + 1;
    return PointerValue(value);
}
function main() {
    define integer count = 0;
    define Pointer<integer> pointer = PointerAddress(count);
    loop (from bump(pointer) to bump(pointer) step bump(pointer)) {
        display counter;
        define integer ignored = bump(pointer);
    }
    display count;
    return 0;
}
"#,
    );
    assert_stdout(&output, "1\n4\n");
}

#[test]
fn simplified_loop_non_positive_runtime_steps_fail_with_e_r0011() {
    if !ensure_native() {
        return;
    }
    for (label, step) in [("zero", "0"), ("negative", "-1")] {
        let source = format!(
            "@lang en;\nfunction main() {{ define integer stepValue = {step}; loop (from 0 to 3 step stepValue) {{ display counter; }} return 0; }}\n"
        );
        let output = run_source(&format!("loop-step-{label}"), &source);
        assert!(!output.status.success(), "{label} step succeeded");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("E-R0011"), "{stderr}");
    }
}

#[test]
fn simplified_loop_student_management_examples_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = ec()
        .arg("run")
        .arg(fixture("examples/en/student_management_simplified.e"))
        .output()
        .expect("run English simplified student management");
    assert!(
        english.status.success(),
        "{}",
        String::from_utf8_lossy(&english.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&english.stdout),
        "Steve\nPassed\nMaria\nPassed\nAlex\nFailed\nTotal passed:\n2\n"
    );

    let french = ec()
        .arg("run")
        .arg(fixture("examples/fr/student_management_simplified.e"))
        .output()
        .expect("run French simplified student management");
    assert!(
        french.status.success(),
        "{}",
        String::from_utf8_lossy(&french.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&french.stdout),
        "Steve\nAdmis\nMaria\nAdmis\nAlex\nNon admis\nTotal admis :\n2\n"
    );
}

#[test]
fn traditional_and_simplified_loops_coexist() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-coexist",
        r#"@lang en;
function main() {
    for (define integer i = 0; i < 3; i = i + 1) { display i; }
    loop (from 0 to 2) { display counter; }
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n2\n0\n1\n2\n");
}

#[test]
fn simplified_loop_counter_scope_and_shadowing() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-scope",
        r#"@lang en;
function main() {
    define integer counter = 99;
    loop (from 0 to 1) { display counter; }
    display counter;
    loop (define integer i from 1 to 2) {
        display i;
        loop (from 3 to 4) { display counter; }
        display i;
    }
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n99\n1\n3\n4\n1\n2\n3\n4\n2\n");
}

#[test]
fn contextual_loop_words_remain_ordinary_identifiers() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "loop-context-en",
        r#"@lang en;
function main() {
    define integer from = 1;
    define integer to = 3;
    define integer step = 1;
    loop (from 0 to to step step) { display counter; }
    loop (from from to to) { display counter; }
    display from + to + step;
    return 0;
}
"#,
    );
    assert_stdout(&english, "0\n1\n2\n3\n1\n2\n3\n5\n");

    let french = run_source(
        "loop-context-fr",
        r#"@lang fr;
fonction principal() {
    definir entier de = 1;
    definir entier a = 3;
    definir entier pas = 1;
    boucle (de 0 a a pas pas) { afficher compter; }
    boucle (de de a a) { afficher compter; }
    afficher de + a + pas;
    returner 0;
}
"#,
    );
    assert_stdout(&french, "0\n1\n2\n3\n1\n2\n3\n5\n");
}

#[test]
fn case_sensitive_structure_fields_and_function_names_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "case-structures",
        r#"@lang en;
struct Pair { integer value; integer Value; }
struct pair { integer lower; }
function integer Value() { return 10; }
function integer value() { return 20; }
function main() {
    define Pair first = {1, 2};
    define pair second = {3};
    first.value = value();
    first.Value = Value();
    display first.value;
    display first.Value;
    display second.lower;
    return 0;
}
"#,
    );
    assert_stdout(&output, "20\n10\n3\n");
}

#[test]
fn simplified_loop_debug_and_release_are_equivalent() {
    if !ensure_native() {
        return;
    }
    let source = fixture("examples/en/simplified_loops.e");
    let debug = ec()
        .arg("run")
        .arg(&source)
        .arg("--debug")
        .output()
        .expect("debug");
    let release = ec()
        .arg("run")
        .arg(&source)
        .arg("--release")
        .output()
        .expect("release");
    assert!(debug.status.success());
    assert!(release.status.success());
    assert_eq!(debug.stdout, release.stdout);
}

#[test]
fn automatic_counter_binds_bilingually_through_native_execution() {
    if !ensure_native() {
        return;
    }
    let french = run_source(
        "auto-counter-fr",
        "@lang fr;\nfonction principal() { boucle (de 1 a 3) { afficher compter; } returner 0; }\n",
    );
    assert_stdout(&french, "1\n2\n3\n");
    let english = run_source(
        "auto-counter-en",
        "@lang en;\nfunction main() { loop (from 1 to 3) { display counter; } return 0; }\n",
    );
    assert_stdout(&english, "1\n2\n3\n");
}

#[test]
fn simplified_loop_checks_all_integer_counter_boundaries() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-all-boundaries",
        r#"@lang en;
function main() {
    loop (define byte b from 0 to 2) { display b; }
    loop (define byte b from 2 to 0) { display b; }
    loop (define byte b from 255 to 255) { display b; }
    loop (define short s from -32768 to -32765) { display s; }
    loop (define short s from 32767 to 32764) { display s; }
    loop (from -2 to 2) { display counter; }
    loop (define long l from -9223372036854775806 to -9223372036854775808) { display l; }
    return 0;
}
"#,
    );
    assert_stdout(
        &output,
        "0\n1\n2\n2\n1\n0\n255\n\
         -32768\n-32767\n-32766\n-32765\n\
         32767\n32766\n32765\n32764\n\
         -2\n-1\n0\n1\n2\n\
         -9223372036854775806\n-9223372036854775807\n-9223372036854775808\n",
    );
}

#[test]
fn simplified_loop_captures_range_sources_before_body_mutation() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "loop-capture",
        r#"@lang en;
function main() {
    define integer end = 3;
    loop (from 0 to end) {
        end = -1;
        display counter;
    }
    display end;
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n2\n3\n-1\n");
}

#[test]
fn array_lvalue_resolution_precedes_rhs_and_nested_indices_are_ordered() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "lvalue-order",
        r#"@lang en;
struct State { integer next; }
function integer next(Pointer<State> state) {
    define integer value = PointerValue(state).next;
    PointerValue(state).next = value + 1;
    return value;
}
function main() {
    define State state = {0};
    define integer values[3] = {10, 20, 30};
    values[next(PointerAddress(state))] = next(PointerAddress(state));
    display values[0];
    display state.next;

    define integer matrix[2][2] = {{1, 2}, {3, 4}};
    state.next = 0;
    display matrix[next(PointerAddress(state))][next(PointerAddress(state))];
    return 0;
}
"#,
    );
    assert_stdout(&output, "1\n2\n2\n");
}

#[test]
fn aggregate_initializers_materialize_left_to_right_exactly_once() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "initializer-order",
        r#"@lang en;
struct State { integer next; }
struct Pair { integer first; integer second; }
function integer bump(Pointer<State> state) {
    define integer value = PointerValue(state).next;
    PointerValue(state).next = value + 1;
    return value;
}
function main() {
    define State state = {0};
    define Pair pair = {bump(PointerAddress(state)), bump(PointerAddress(state))};
    define integer values[3] = {
        bump(PointerAddress(state)),
        bump(PointerAddress(state)),
        bump(PointerAddress(state))
    };
    display pair.first;
    display pair.second;
    display values[0];
    display values[1];
    display values[2];
    display state.next;
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n2\n3\n4\n5\n");
}

#[test]
fn aggregate_parameters_returns_and_array_copies_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "aggregate-abi",
        r#"@lang en;
struct Point { integer x; integer y; integer scores[2]; }
function Point make(integer value) {
    return Point { y: value + 1, x: value, scores: {value * 10, value * 20} };
}
function integer total(Point point) {
    point.x = 1000;
    return point.x + point.y + point.scores[0] + point.scores[1];
}
function integer[3] triple(integer value) {
    define integer values[3] = {value, value * 2, value * 3};
    return values;
}
function integer first(integer values[3]) {
    values[0] = 999;
    return values[0];
}
function main() {
    define Point point = make(1);
    define Point copy = point;
    copy.x = 9;
    display point.x;
    display copy.x;
    display total(point);
    display point.x;
    define integer values[3] = triple(2);
    display first(values);
    display values[0];
    define integer duplicate[3] = values;
    duplicate[0] = 88;
    display values[0];
    display duplicate[0];
    return 0;
}
"#,
    );
    assert_stdout(&output, "1\n9\n1032\n1\n999\n2\n2\n88\n");
}

#[test]
fn named_structure_initializers_evaluate_in_source_order() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "named-init-order",
        r#"@lang en;
struct State { integer next; }
struct Point { integer x; integer y; }
function integer bump(Pointer<State> state) {
    define integer value = PointerValue(state).next;
    PointerValue(state).next = value + 1;
    return value;
}
function main() {
    define State state = {0};
    define Point point = Point { y: bump(PointerAddress(state)), x: bump(PointerAddress(state)) };
    display point.y;
    display point.x;
    display state.next;
    return 0;
}
"#,
    );
    assert_stdout(&output, "0\n1\n2\n");
}

#[test]
fn aggregate_fields_and_elements_are_addressable() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "aggregate-address",
        r#"@lang en;
struct Point { integer x; integer y; integer scores[2]; }
function main() {
    define Point point = {1, 2, {3, 4}};
    define Pointer<integer> field = PointerAddress(point.y);
    PointerValue(field) = 7;
    define Pointer<integer> element = PointerAddress(point.scores[1]);
    PointerValue(element) = 8;
    display point.y;
    display point.scores[1];
    display point.y + point.scores[1];
    return 0;
}
"#,
    );
    assert_stdout(&output, "7\n8\n15\n");
}

#[test]
fn temporary_aggregate_results_can_be_read() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "aggregate-rvalue",
        r#"@lang en;
struct Point { integer x; integer y; }
function Point makePoint(integer value) { return Point { x: value, y: value + 1 }; }
function integer[2] makeValues(integer value) {
    define integer values[2] = {value, value + 1};
    return values;
}
function main() {
    display makePoint(3).x;
    display makePoint(3).y;
    display makeValues(5)[0];
    display makeValues(5)[1];
    return 0;
}
"#,
    );
    assert_stdout(&output, "3\n4\n5\n6\n");
}

#[test]
fn array_wrapper_abi_assertions_cover_all_primitive_and_aggregate_categories() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "array-abi-matrix",
        r#"@lang en;
struct Padded { byte small; long wide; short tail; }
struct Holder { Padded items[2]; integer values[3]; }
function main() {
    define byte bytes[2] = {1, 2};
    define short shorts[2] = {-3, 4};
    define integer integers[2] = {5, 6};
    define long longs[2] = {7, 8};
    define decimal decimals[2] = {1.5, 2.5};
    define double doubles[2] = {3.5, 4.5};
    define character characters[2] = {'a', 'b'};
    define boolean flags[2] = {true, false};
    define string words[2] = {"one", "two"};
    define integer matrix[2][2] = {{9, 10}, {11, 12}};
    define Padded padded[2] = {{1, 2, 3}, {4, 5, 6}};
    define Holder holder = {{{7, 8, 9}, {10, 11, 12}}, {13, 14, 15}};
    display bytes[1];
    display shorts[0];
    display integers[0] + integers[1];
    display longs[1];
    display convert<integer>(decimals[0] + decimals[1]);
    display convert<integer>(doubles[0] + doubles[1]);
    display characters[1];
    display flags[0];
    display words[1];
    display matrix[1][0];
    display padded[1].small;
    display holder.items[1].tail;
    display holder.values[2];
    return 0;
}
"#,
    );
    assert_stdout(&output, "2\n-3\n11\n8\n4\n8\nb\ntrue\ntwo\n11\n4\n12\n15\n");
}

#[test]
fn null_declaration_comparison_and_reassignment_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "null-en",
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> ptr = null;
    if (ptr == null) { display "Null pointer"; }
    ptr = PointerAddress(age);
    display PointerValue(ptr);
    ptr = null;
    if (null != ptr) { display "unexpected"; } else { display "Null again"; }
    return 0;
}
"#,
    );
    assert_stdout(&english, "Null pointer\n25\nNull again\n");

    let french = run_source(
        "null-fr",
        r#"@lang fr;
fonction principal() {
    definir entier age = 25;
    definir Pointeur<entier> ptr = nul;
    si (ptr == nul) { afficher "Pointeur vide"; }
    ptr = PointeurAdresse(age);
    afficher PointeurValeur(ptr);
    ptr = nul;
    si (nul != ptr) { afficher "inattendu"; } sinon { afficher "Toujours vide"; }
    returner 0;
}
"#,
    );
    assert_stdout(&french, "Pointeur vide\n25\nToujours vide\n");
}

#[test]
fn null_assignment_preserves_independent_aliases() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-aliases",
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> first = PointerAddress(age);
    define Pointer<integer> second = first;
    first = null;
    PointerValue(second) = 30;
    display age;
    return 0;
}
"#,
    );
    assert_stdout(&output, "30\n");
}

#[test]
fn null_crosses_function_boundaries_and_guards_dereferences() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-functions",
        r#"@lang en;
function Pointer<integer> choose(boolean available, Pointer<integer> value) {
    if (available) { return value; }
    return null;
}
function integer show(Pointer<integer> value) {
    if (value != null) { return PointerValue(value); }
    return -1;
}
function main() {
    define integer age = 25;
    display show(choose(true, PointerAddress(age)));
    display show(choose(false, PointerAddress(age)));
    display show(null);
    return 0;
}
"#,
    );
    assert_stdout(&output, "25\n-1\n-1\n");
}

#[test]
fn null_checks_short_circuit_without_dereferencing() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-short-circuit",
        r#"@lang en;
function main() {
    define Pointer<integer> ptr = null;
    if (ptr != null and PointerValue(ptr) > 10) {
        display "value";
    } else {
        display "safe";
    }
    if (ptr == null or PointerValue(ptr) > 10) {
        display "or-safe";
    }
    return 0;
}
"#,
    );
    assert_stdout(&output, "safe\nor-safe\n");
}

#[test]
fn dynamic_null_read_reports_e_r0012_with_source_location() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-runtime-read",
        r#"@lang en;
function Pointer<integer> getNull() { return null; }
function main() {
    define Pointer<integer> value = getNull();
    display PointerValue(value);
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(stderr.contains("program.e:5"), "{stderr}");
    assert!(stderr.contains("null pointer dereference"), "{stderr}");
}

#[test]
fn dynamic_null_write_is_checked_before_rhs_side_effects() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-runtime-write",
        r#"@lang en;
function Pointer<integer> getNull() { return null; }
function integer sideEffect() { display "SIDE"; return 7; }
function main() {
    PointerValue(getNull()) = sideEffect();
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("SIDE"),
        "RHS ran before the null check"
    );
}

#[test]
fn null_debug_and_release_behavior_is_equivalent() {
    if !ensure_native() {
        return;
    }
    let source = r#"@lang en;
function Pointer<integer> getNull() { return null; }
function main() {
    define Pointer<integer> value = getNull();
    if (value == null) { display "checked"; }
    return 0;
}
"#;
    let debug = run_source_with_profile("null-debug", source, "--debug");
    let release = run_source_with_profile("null-release", source, "--release");
    assert_stdout(&debug, "checked\n");
    assert_stdout(&release, "checked\n");
}

#[test]
fn dynamic_null_member_access_is_checked_before_reading_fields() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-runtime-member",
        r#"@lang en;
struct Box { integer value; }
function Pointer<Box> getNull() { return null; }
function main() {
    define Pointer<Box> box = getNull();
    display PointerValue(box).value;
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(stderr.contains("program.e:6"), "{stderr}");
}

#[test]
fn dynamic_null_member_write_is_checked_before_rhs_side_effects() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-runtime-member-write",
        r#"@lang en;
struct Box { integer value; }
function Pointer<Box> getNull() { return null; }
function integer sideEffect() { display "SIDE"; return 9; }
function main() {
    PointerValue(getNull()).value = sideEffect();
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("SIDE"));
}

#[test]
fn null_pointer_reference_programs_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    for (relative, empty) in [
        ("examples/en/null_pointers.e", "Null pointer"),
        ("examples/fr/null_pointers.e", "Pointeur vide"),
    ] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run null pointer reference");
        assert!(
            output.status.success(),
            "{relative}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("{empty}\n25\n-1\n30\n"),
            "{relative}"
        );
    }
}

#[test]
fn null_checks_inside_traditional_and_simplified_loops_are_safe() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-loop-safe",
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> value = PointerAddress(age);
    while (value != null) {
        display PointerValue(value);
        value = null;
    }
    for (define integer i = 0; i < 2; i = i + 1) {
        display i;
    }
    loop (from 0 to 1) {
        display counter;
    }
    return 0;
}
"#,
    );
    assert_stdout(&output, "25\n0\n1\n0\n1\n");
}

#[test]
fn nullable_pointer_after_a_loop_retains_the_runtime_guard() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-loop-runtime",
        r#"@lang en;
function Pointer<integer> getNull() { return null; }
function main() {
    define integer age = 25;
    define Pointer<integer> value = PointerAddress(age);
    define integer i = 0;
    while (i < 3) {
        i = i + 1;
        if (i == 2) { value = getNull(); }
    }
    display PointerValue(value);
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(stderr.contains("program.e:11"), "{stderr}");
}

#[test]
fn nested_dynamic_null_dereference_is_checked_before_the_inner_access() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "null-nested-runtime",
        r#"@lang en;
function Pointer<Pointer<integer>> getNull() { return null; }
function main() {
    display PointerValue(PointerValue(getNull()));
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0012"), "{stderr}");
    assert!(stderr.contains("program.e:4"), "{stderr}");
}

#[test]
fn loop_carried_nullness_and_side_effect_refinement_execute() {
    if !ensure_native() {
        return;
    }
    let simplified = run_source(
        "null-loop-carried",
        r#"@lang en;
function main() {
    define integer age = 25;
    define Pointer<integer> ptr = null;
    loop (from 0 to 2) {
        if (counter == 0) {
            ptr = PointerAddress(age);
            continue;
        }
        display PointerValue(ptr);
    }
    return 0;
}
"#,
    );
    assert_stdout(&simplified, "25\n25\n");

    let side_effect = run_source(
        "null-side-effect",
        r#"@lang en;
function boolean bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
    return true;
}
function main() {
    define integer age = 25;
    define Pointer<integer> ptr = null;
    if (ptr == null && bind(PointerAddress(ptr), PointerAddress(age))) {
        display PointerValue(ptr);
    }
    return 0;
}
"#,
    );
    assert_stdout(&side_effect, "25\n");
}

// --- DO013 ELib memory module ----------------------------------------------

#[test]
fn memory_allocation_reallocation_and_release_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "memory-en",
        r#"@lang en;
#include<memory.eh>
struct Student { string name; integer age; }
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return 1; }
    PointerValue(value) = 42;
    define Pointer<integer> resized = MemoryReallocate<integer>(value, 4);
    if (resized == null) { return 2; }
    value = resized;
    display PointerValue(value);
    MemoryFree(value);
    value = null;

    define Pointer<Student> student = MemoryAllocate<Student>(1);
    if (student == null) { return 3; }
    PointerValue(student).age = 25;
    display PointerValue(student).age;
    MemoryFree(student);
    student = null;
    return 0;
}
"#,
    );
    assert_stdout(&english, "42\n25\n");
    assert!(
        String::from_utf8_lossy(&english.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&english.stderr)
    );

    let french = run_source(
        "memory-fr",
        r#"@lang fr;
#inclure<memoire.eh>
structure Etudiant { texte nom; entier age; }
fonction principal() {
    definir Pointeur<entier> valeur = MemoireAllouer<entier>(1);
    si (valeur == nul) { returner 1; }
    PointeurValeur(valeur) = 42;
    definir Pointeur<entier> agrandi = MemoireReallouer<entier>(valeur, 4);
    si (agrandi == nul) { returner 2; }
    valeur = agrandi;
    afficher PointeurValeur(valeur);
    MemoireLiberer(valeur);
    valeur = nul;

    definir Pointeur<Etudiant> etudiant = MemoireAllouer<Etudiant>(1);
    si (etudiant == nul) { returner 3; }
    PointeurValeur(etudiant).age = 25;
    afficher PointeurValeur(etudiant).age;
    MemoireLiberer(etudiant);
    etudiant = nul;
    returner 0;
}
"#,
    );
    assert_stdout(&french, "42\n25\n");
}

#[test]
fn memory_zero_count_and_free_null_are_noops() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-zero",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(0);
    if (value == null) { display "no allocation"; }
    MemoryFree(value);
    MemoryFree(null);
    define Pointer<integer> grown = MemoryReallocate<integer>(null, 2);
    if (grown != null) { display "reallocated from null"; }
    MemoryFree(grown);
    define Pointer<integer> released = MemoryReallocate<integer>(null, 1);
    if (released != null) {
        define Pointer<integer> empty = MemoryReallocate<integer>(released, 0);
        if (empty == null) { display "released by reallocation"; }
    }
    display "done";
    return 0;
}
"#,
    );
    assert_stdout(
        &output,
        "no allocation\nreallocated from null\nreleased by reallocation\ndone\n",
    );
}

#[test]
fn memory_leak_report_is_bounded_and_does_not_change_exit_status() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-leak",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    PointerValue(value) = 7;
    display "ok";
    return 0;
}
"#,
    );
    assert_stdout(&output, "ok\n");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("EC: 1 unreleased allocation(s), 4 requested byte(s)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("program.e:4: integer[1] (4 byte(s))"),
        "{stderr}"
    );
}

#[test]
fn memory_invalid_release_is_a_runtime_error_preserving_valid_guarantees() {
    if !ensure_native() {
        return;
    }
    let automatic = run_source(
        "memory-automatic-free",
        r#"@lang en;
#include<memory.eh>
function void release(Pointer<integer> value) { MemoryFree(value); }
function main() {
    define integer local = 1;
    release(PointerAddress(local));
    return 0;
}
"#,
    );
    assert_eq!(automatic.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&automatic.stderr).contains("E-R0013"),
        "{}",
        String::from_utf8_lossy(&automatic.stderr)
    );

    let interior = run_source(
        "memory-interior-free",
        r#"@lang en;
#include<memory.eh>
struct Pair { integer first; integer second; }
function main() {
    define Pointer<Pair> value = MemoryAllocate<Pair>(1);
    define Pointer<integer> interior = PointerAddress(PointerValue(value).second);
    MemoryFree(interior);
    return 0;
}
"#,
    );
    assert_eq!(interior.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&interior.stderr);
    assert!(stderr.contains("E-R0013"), "{stderr}");
}

#[test]
fn memory_dynamic_invalid_counts_are_diagnosed_before_allocation() {
    if !ensure_native() {
        return;
    }
    for (label, count) in [
        ("memory-negative-count", "-1"),
        ("memory-overflowing-count", "9223372036854775807"),
    ] {
        let source = format!(
            "@lang en;\n#include<memory.eh>\nfunction main() {{\n    define long count = {count};\n    define Pointer<integer> value = MemoryAllocate<integer>(count);\n    return 0;\n}}\n"
        );
        let output = run_source(label, &source);
        assert_eq!(output.status.code(), Some(1), "{label}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("E-R0015"), "{label}: {stderr}");
        assert!(stderr.contains("program.e:5"), "{label}: {stderr}");
    }

    let compile_time = run_source(
        "memory-constant-negative",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(-1);
    return 0;
}
"#,
    );
    assert_eq!(compile_time.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&compile_time.stderr).contains("E-T0050"),
        "{}",
        String::from_utf8_lossy(&compile_time.stderr)
    );
}

#[test]
fn memory_allocation_count_is_evaluated_exactly_once() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-count-once",
        r#"@lang en;
#include<memory.eh>
function integer counted() {
    display "count";
    return 2;
}
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(counted());
    if (value == null) { return 1; }
    MemoryFree(value);
    return 0;
}
"#,
    );
    assert_stdout(&output, "count\n");
}

#[test]
fn memory_reallocation_of_automatic_storage_is_a_runtime_error() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-realloc-automatic",
        r#"@lang en;
#include<memory.eh>
function Pointer<integer> resize(Pointer<integer> value) {
    return MemoryReallocate<integer>(value, 2);
}
function main() {
    define integer local = 1;
    define Pointer<integer> value = resize(PointerAddress(local));
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-R0014"), "{stderr}");
    assert!(stderr.contains("program.e:4"), "{stderr}");
}

#[test]
fn memory_free_of_automatic_storage_is_rejected_at_compile_time() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-automatic-check",
        r#"@lang en;
#include<memory.eh>
function main() {
    define integer local = 1;
    define Pointer<integer> value = PointerAddress(local);
    MemoryFree(value);
    return 0;
}
"#,
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("E-T0052"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn memory_module_resolves_without_external_include_paths() {
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("memory-temp-cwd");
    let path = temp.path().join("program.e");
    fs::write(
        &path,
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    PointerValue(value) = 9;
    display PointerValue(value);
    MemoryFree(value);
    return 0;
}
"#,
    )
    .expect("write source");
    let output = ec()
        .arg("run")
        .arg(&path)
        .current_dir(temp.path())
        .output()
        .expect("run ec");
    assert_stdout(&output, "9\n");
}

#[test]
fn memory_failed_reallocation_preserves_the_original_allocation() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-realloc-failure",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> original = MemoryAllocate<integer>(1);
    if (original == null) { return 1; }
    PointerValue(original) = 7;
    define long huge = 2305843009213693951;
    define Pointer<integer> resized = MemoryReallocate<integer>(original, huge);
    if (resized != null) {
        display "unexpected reallocation success";
        MemoryFree(resized);
        return 2;
    }
    display PointerValue(original);
    MemoryFree(original);
    original = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "7\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn memory_leak_report_lists_at_most_eight_records_and_summarizes_the_rest() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-leak-bounded",
        r#"@lang en;
#include<memory.eh>
function main() {
    define integer index = 0;
    loop (from 0 to 9) {
        define Pointer<integer> value = MemoryAllocate<integer>(1);
        PointerValue(value) = index;
        index = index + 1;
    }
    return 0;
}
"#,
    );
    assert_stdout(&output, "");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("EC: 10 unreleased allocation(s), 40 requested byte(s)"),
        "{stderr}"
    );
    assert!(
        stderr.contains("EC: ... and 2 more allocation(s)"),
        "{stderr}"
    );
    assert_eq!(stderr.matches("integer[1]").count(), 8, "{stderr}");
}

#[test]
fn call_mutated_pointer_release_uses_the_registry() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "memory-call-mutation",
        r#"@lang en;
#include<memory.eh>
function void setHeap(Pointer<Pointer<integer>> slot) {
    PointerValue(slot) = MemoryAllocate<integer>(1);
}
function main() {
    define Pointer<integer> ptr = null;
    setHeap(PointerAddress(ptr));
    if (ptr == null) { return 1; }
    PointerValue(ptr) = 25;
    display PointerValue(ptr);
    MemoryFree(ptr);
    ptr = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "25\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn memory_import_paths_are_exact_in_both_languages() {
    if !ensure_native() {
        return;
    }
    for (language, path, allocate, free) in [
        (
            "en",
            "custom/memory.eh",
            "MemoryAllocate<integer>(1)",
            "MemoryFree(value)",
        ),
        (
            "en",
            "../memory.eh",
            "MemoryAllocate<integer>(1)",
            "MemoryFree(value)",
        ),
        (
            "fr",
            "custom/memoire.eh",
            "MemoireAllouer<entier>(1)",
            "MemoireLiberer(value)",
        ),
        (
            "fr",
            "../memoire.eh",
            "MemoireAllouer<entier>(1)",
            "MemoireLiberer(value)",
        ),
    ] {
        let include = if language == "fr" {
            format!("#inclure<{path}>")
        } else {
            format!("#include<{path}>")
        };
        let (pointer, entry_point, return_keyword) = if language == "fr" {
            ("Pointeur<entier>", "fonction principal()", "returner")
        } else {
            ("Pointer<integer>", "function main()", "return")
        };
        let define = if language == "fr" {
            "definir"
        } else {
            "define"
        };
        let source = format!(
            "@lang {language};\n{include}\n{entry_point} {{ {define} {pointer} value = {allocate}; {free}; {return_keyword} 0; }}\n"
        );
        let output = run_source("memory-exact-import", &source);
        assert_eq!(output.status.code(), Some(1), "{path}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("E-S0005"), "{path}: {stderr}");
    }
}

#[test]
fn linked_list_reference_programs_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    for (language, relative) in [
        ("en", "examples/en/linked_list.e"),
        ("fr", "examples/fr/linked_list.e"),
    ] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run linked list");
        assert_stdout(&output, "10\n20\n30\n");
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{language}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn pointer_containing_structures_copy_shallowly_and_reallocate() {
    if !ensure_native() {
        return;
    }
    let shallow = run_source(
        "do014-shallow-copy",
        r#"@lang en;
#include<memory.eh>
struct Reference { Pointer<integer> ptr; }
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return 1; }
    PointerValue(value) = 10;
    define Reference first = Reference { ptr: value };
    define Reference second = first;
    PointerValue(second.ptr) = 50;
    display PointerValue(first.ptr);
    MemoryFree(value);
    value = null;
    first.ptr = null;
    second.ptr = null;
    return 0;
}
"#,
    );
    assert_stdout(&shallow, "50\n");

    let reallocation = run_source(
        "do014-realloc-struct-pointer",
        r#"@lang en;
#include<memory.eh>
struct Node { integer value; Pointer<Node> next; }
function main() {
    define Pointer<Node> first = MemoryAllocate<Node>(1);
    if (first == null) { return 1; }
    define Pointer<Node> second = MemoryAllocate<Node>(1);
    if (second == null) { MemoryFree(first); return 1; }
    PointerValue(first).value = 7;
    PointerValue(first).next = second;
    PointerValue(second).value = 9;
    PointerValue(second).next = null;

    define Pointer<Node> resized = MemoryReallocate<Node>(first, 2);
    if (resized == null) {
        MemoryFree(first);
        MemoryFree(second);
        return 1;
    }
    display PointerValue(resized).value;
    display PointerValue(PointerValue(resized).next).value;
    MemoryFree(resized);
    MemoryFree(second);
    return 0;
}
"#,
    );
    assert_stdout(&reallocation, "7\n9\n");
    assert!(
        String::from_utf8_lossy(&reallocation.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&reallocation.stderr)
    );
}

#[test]
fn recursive_tree_and_mutual_pointer_fields_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "do014-tree-en",
        r#"@lang en;
#include<memory.eh>
struct Tree { integer value; Pointer<Tree> left; Pointer<Tree> right; }
function main() {
    define Pointer<Tree> root = MemoryAllocate<Tree>(1);
    if (root == null) { return 1; }
    define Pointer<Tree> left = MemoryAllocate<Tree>(1);
    if (left == null) { MemoryFree(root); return 1; }
    PointerValue(root).value = 2;
    PointerValue(root).left = left;
    PointerValue(root).right = null;
    PointerValue(left).value = 1;
    PointerValue(left).left = null;
    PointerValue(left).right = null;
    display PointerValue(root).value;
    display PointerValue(PointerValue(root).left).value;
    MemoryFree(left);
    MemoryFree(root);
    return 0;
}
"#,
    );
    assert_stdout(&english, "2\n1\n");

    let french = run_source(
        "do014-mutual-fr",
        r#"@lang fr;
#inclure<memoire.eh>
structure Parent { entier valeur; Pointeur<Enfant> enfant; }
structure Enfant { entier valeur; Pointeur<Parent> parent; }
fonction principal() {
    definir Parent parent = Parent { valeur: 5, enfant: nul };
    definir Enfant enfant = Enfant { valeur: 6, parent: PointeurAdresse(parent) };
    parent.enfant = PointeurAdresse(enfant);
    afficher parent.valeur;
    afficher PointeurValeur(parent.enfant).valeur;
    afficher PointeurValeur(PointeurValeur(parent.enfant).parent).valeur;
    returner 0;
}
"#,
    );
    assert_stdout(&french, "5\n6\n5\n");
}

#[test]
fn linked_list_empty_and_single_node_cleanup_are_safe() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do014-list-empty-single",
        r#"@lang en;
#include<memory.eh>
struct Node { integer value; Pointer<Node> next; }
function Pointer<Node> createNode(integer value) {
    define Pointer<Node> ptr = MemoryAllocate<Node>(1);
    if (ptr != null) {
        PointerValue(ptr).value = value;
        PointerValue(ptr).next = null;
    }
    return ptr;
}
function void freeList(Pointer<Node> head) {
    define Pointer<Node> current = head;
    while (current != null) {
        define Pointer<Node> next = PointerValue(current).next;
        MemoryFree(current);
        current = next;
    }
}
function main() {
    freeList(null);
    define Pointer<Node> single = createNode(42);
    if (single == null) { return 1; }
    display PointerValue(single).value;
    freeList(single);
    return 0;
}
"#,
    );
    assert_stdout(&output, "42\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn pointer_containing_aggregates_cross_function_boundaries_by_value() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do014-aggregate-boundary",
        r#"@lang en;
#include<memory.eh>
struct Reference { Pointer<integer> ptr; }
function Reference wrap(Pointer<integer> value) {
    return Reference { ptr: value };
}
function Reference copy(Reference value) {
    return value;
}
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return 1; }
    PointerValue(value) = 33;
    define Reference first = wrap(value);
    define Reference second = copy(first);
    display PointerValue(second.ptr);
    MemoryFree(value);
    value = null;
    first.ptr = null;
    second.ptr = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "33\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn checked_heap_pointer_indexing_reads_writes_and_addresses_bilingually() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "do015-index-en",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(5);
    if (numbers == null) { return 1; }
    loop (from 0 to 4) { numbers[counter] = counter * 10; }
    loop (from 0 to 4) { display numbers[counter]; }
    define Pointer<integer> element = PointerAddress(numbers[1]);
    PointerValue(element) = 15;
    display numbers[1];
    element = null;
    MemoryFree(numbers);
    numbers = null;
    return 0;
}
"#,
    );
    assert_stdout(&english, "0\n10\n20\n30\n40\n15\n");

    let french = run_source(
        "do015-index-fr",
        r#"@lang fr;
#inclure<memoire.eh>
fonction principal() {
    definir Pointeur<entier> nombres = MemoireAllouer<entier>(5);
    si (nombres == nul) { returner 1; }
    boucle (de 0 a 4) { nombres[compter] = compter * 10; }
    boucle (de 0 a 4) { afficher nombres[compter]; }
    definir Pointeur<entier> element = PointeurAdresse(nombres[1]);
    PointeurValeur(element) = 15;
    afficher nombres[1];
    element = nul;
    MemoireLiberer(nombres);
    nombres = nul;
    returner 0;
}
"#,
    );
    assert_stdout(&french, "0\n10\n20\n30\n40\n15\n");
}

#[test]
fn checked_heap_pointer_indexing_rejects_invalid_runtime_conditions() {
    if !ensure_native() {
        return;
    }
    let cases = [
        (
            "do015-index-null",
            r#"@lang en;
#include<memory.eh>
function main() { define Pointer<integer> p = null; display p[0]; return 0; }
"#,
            "E-R0012",
        ),
        (
            "do015-index-negative",
            r#"@lang en;
#include<memory.eh>
function main() { define Pointer<integer> p = MemoryAllocate<integer>(2); if (p == null) { return 1; } display p[-1]; return 0; }
"#,
            "E-R0010",
        ),
        (
            "do015-index-oob",
            r#"@lang en;
#include<memory.eh>
function main() { define Pointer<integer> p = MemoryAllocate<integer>(2); if (p == null) { return 1; } display p[2]; return 0; }
"#,
            "E-R0010",
        ),
        (
            "do015-index-huge",
            r#"@lang en;
#include<memory.eh>
function main() { define Pointer<integer> p = MemoryAllocate<integer>(2); if (p == null) { return 1; } display p[2147483647]; return 0; }
"#,
            "E-R0010",
        ),
        (
            "do015-index-interior",
            r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> p = MemoryAllocate<integer>(2);
    if (p == null) { return 1; }
    define Pointer<integer> q = PointerAddress(p[1]);
    display q[0];
    return 0;
}
"#,
            "E-R0017",
        ),
        (
            "do015-index-unregistered",
            r#"@lang en;
#include<memory.eh>
function integer firstValue(Pointer<integer> value) { return value[0]; }
function main() { define integer local = 1; return firstValue(PointerAddress(local)); }
"#,
            "E-R0017",
        ),
        (
            "do015-index-zero-allocation",
            r#"@lang en;
#include<memory.eh>
function main() { define Pointer<integer> p = MemoryAllocate<integer>(0); display p[0]; return 0; }
"#,
            "E-R0012",
        ),
    ];
    for (label, source, code) in cases {
        let output = run_source(label, source);
        assert_eq!(output.status.code(), Some(1), "{label}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{label}: {stderr}");
    }
}

#[test]
fn checked_heap_pointer_indexing_preserves_evaluation_order() {
    if !ensure_native() {
        return;
    }
    let ordered = run_source(
        "do015-index-order",
        r#"@lang en;
#include<memory.eh>
function Pointer<integer> base(Pointer<integer> value) { display "base"; return value; }
function integer index() { display "index"; return 1; }
function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(3);
    if (values == null) { return 1; }
    values[0] = 7;
    values[1] = 8;
    display base(values)[index()];
    MemoryFree(values);
    return 0;
}
"#,
    );
    assert_stdout(&ordered, "base\nindex\n8\n");

    let destination = run_source(
        "do015-index-destination-first",
        r#"@lang en;
#include<memory.eh>
function integer sideEffect() { display "rhs"; return 1; }
function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    values[2] = sideEffect();
    return 0;
}
"#,
    );
    assert_eq!(destination.status.code(), Some(1));
    assert!(
        !String::from_utf8_lossy(&destination.stdout).contains("rhs"),
        "right-hand side ran before destination validation"
    );
    assert!(String::from_utf8_lossy(&destination.stderr).contains("E-R0010"));
}

#[test]
fn checked_heap_pointer_indexing_tracks_growth_shrink_and_failed_reallocation() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do015-index-realloc",
        r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    values[0] = 5;
    values[1] = 6;

    define Pointer<integer> grown = MemoryReallocate<integer>(values, 4);
    if (grown == null) { MemoryFree(values); return 1; }
    values = grown;
    values[3] = 9;
    display values[0];
    display values[3];

    define Pointer<integer> shrunk = MemoryReallocate<integer>(values, 1);
    if (shrunk == null) { MemoryFree(values); return 1; }
    values = shrunk;
    display values[0];

    define long huge = 2305843009213693951;
    define Pointer<integer> failed = MemoryReallocate<integer>(values, huge);
    if (failed == null) { display values[0]; }
    MemoryFree(values);
    values = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "5\n9\n5\n5\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn fixed_pointer_arrays_copy_shallowly_and_validate_bounds() {
    if !ensure_native() {
        return;
    }
    let english = run_source(
        "do015-pointer-array-en",
        r#"@lang en;
function main() {
    define integer first = 10;
    define integer second = 20;
    define Pointer<integer> references[3] = {
        PointerAddress(first), PointerAddress(second), null
    };
    define Pointer<integer> copy[3] = references;
    PointerValue(copy[0]) = 100;
    display first;
    display PointerValue(references[1]);
    if (references[2] == null) { display "Empty reference"; }
    copy[0] = null;
    display first;
    return 0;
}
"#,
    );
    assert_stdout(&english, "100\n20\nEmpty reference\n100\n");

    let french = run_source(
        "do015-pointer-array-fr",
        r#"@lang fr;
fonction principal() {
    definir entier premier = 10;
    definir entier deuxieme = 20;
    definir Pointeur<entier> references[3] = {
        PointeurAdresse(premier), PointeurAdresse(deuxieme), nul
    };
    PointeurValeur(references[0]) = 100;
    afficher premier;
    afficher PointeurValeur(references[1]);
    si (references[2] == nul) { afficher "Reference vide"; }
    returner 0;
}
"#,
    );
    assert_stdout(&french, "100\n20\nReference vide\n");

    let null_element = run_source(
        "do015-pointer-array-null",
        r#"@lang en;
function main() {
    define Pointer<integer> refs[2] = { null, null };
    display PointerValue(refs[0]);
    return 0;
}
"#,
    );
    assert_eq!(null_element.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&null_element.stderr).contains("E-R0012"));

    let out_of_bounds = run_source(
        "do015-pointer-array-oob",
        r#"@lang en;
function integer outOfBounds() { return 2; }
function main() {
    define Pointer<integer> refs[2] = { null, null };
    display PointerValue(refs[outOfBounds()]);
    return 0;
}
"#,
    );
    assert_eq!(out_of_bounds.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out_of_bounds.stderr).contains("E-R0010"));
}

#[test]
fn checked_heap_indexing_supports_allocated_structure_elements() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do015-index-struct",
        r#"@lang en;
#include<memory.eh>
struct Pair { integer first; integer second; }
function main() {
    define Pointer<Pair> pairs = MemoryAllocate<Pair>(2);
    if (pairs == null) { return 1; }
    pairs[0].first = 1;
    pairs[0].second = 2;
    pairs[1].first = 7;
    pairs[1].second = 8;
    display pairs[1].first;
    display pairs[1].second;
    display PointerValue(PointerAddress(pairs[0].second));
    MemoryFree(pairs);
    pairs = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "7\n8\n2\n");
}

#[test]
fn pointer_arrays_cross_function_boundaries_and_nest() {
    if !ensure_native() {
        return;
    }
    let output = run_source(
        "do015-pointer-array-boundary",
        r#"@lang en;
#include<memory.eh>
function Pointer<integer>[2] wrap(Pointer<integer> value) {
    define Pointer<integer> refs[2] = { value, null };
    return refs;
}
function void showFirst(Pointer<integer> refs[2]) {
    display PointerValue(refs[0]);
}
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return 1; }
    PointerValue(value) = 44;
    define Pointer<integer> refs[2] = wrap(value);
    showFirst(refs);
    define integer first = 1;
    define integer second = 2;
    define Pointer<integer> nested[2][2] = {
        { PointerAddress(first), PointerAddress(second) },
        { null, null }
    };
    display PointerValue(nested[0][1]);
    MemoryFree(value);
    value = null;
    refs[0] = null;
    return 0;
}
"#,
    );
    assert_stdout(&output, "44\n2\n");
}

#[test]
fn do015_reference_programs_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let cases = [
        ("examples/en/heap_array.e", "0\n10\n20\n30\n40\n"),
        ("examples/fr/heap_array.e", "0\n10\n20\n30\n40\n"),
        ("examples/en/pointer_array.e", "100\n20\nEmpty reference\n"),
        ("examples/fr/pointer_array.e", "100\n20\nReference vide\n"),
        ("examples/en/indexed_element_address.e", "50\n"),
        ("examples/fr/indexed_element_address.e", "50\n"),
        ("examples/en/pointer_array_copy.e", "99\n99\n"),
        ("examples/fr/pointer_array_copy.e", "99\n99\n"),
    ];
    for (relative, expected) in cases {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run DO015 reference program");
        assert_stdout(&output, expected);
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn checked_indexing_and_pointer_arrays_have_debug_release_parity() {
    if !ensure_native() {
        return;
    }
    let source = r#"@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(3);
    if (numbers == null) { return 1; }
    numbers[0] = 3;
    numbers[2] = 5;
    display numbers[0] + numbers[2];
    define Pointer<integer> refs[2] = { PointerAddress(numbers[1]), null };
    numbers[1] = 4;
    display PointerValue(refs[0]);
    MemoryFree(numbers);
    numbers = null;
    refs[0] = null;
    return 0;
}
"#;
    let debug = run_source_with_profile("do015-parity-debug", source, "--debug");
    let release = run_source_with_profile("do015-parity-release", source, "--release");
    assert_stdout(&debug, "8\n4\n");
    assert_stdout(&release, "8\n4\n");
}

#[test]
fn modular_reference_projects_execute_bilingually() {
    if !ensure_native() {
        return;
    }
    let cases = [
        ("examples/modular/fr/calcul/principal.e", "25\n27\n"),
        ("examples/modular/en/calculation/main.e", "25\n27\n"),
        ("examples/modular/mixed/french_library/main.e", "25\n"),
        ("examples/modular/mixed/english_library/principal.e", "36\n"),
        (
            "examples/modular/fr/stockage/principal.e",
            "10\n20\n30\n40\n",
        ),
        ("examples/modular/en/storage/main.e", "10\n20\n30\n40\n"),
        ("examples/modular/en/project/main.e", "7\n16\n25\n"),
    ];
    for (relative, expected) in cases {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run modular reference project");
        assert_stdout(&output, expected);
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn modular_cross_module_memory_operations_share_one_registry() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "modular-cross-memory",
        "main.e",
        &[
            (
                "storage.eh",
                "@lang en;\nfunction Pointer<integer> create(integer size);\nfunction Pointer<integer> resize(Pointer<integer> values, integer size);\n",
            ),
            (
                "storage.e",
                "@lang en;\n#include \"storage.eh\"\n#include<memory.eh>\nfunction Pointer<integer> create(integer size) { return MemoryAllocate<integer>(size); }\nfunction Pointer<integer> resize(Pointer<integer> values, integer size) { return MemoryReallocate<integer>(values, size); }\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"storage.eh\"\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = create(2);\n if (values == null) { return 1; }\n values[0] = 10; values[1] = 20;\n define Pointer<integer> grown = resize(values, 4);\n if (grown == null) { MemoryFree(values); return 1; }\n values = grown; values[3] = 40;\n display values[0]; display values[3];\n MemoryFree(values); values = null;\n return 0;\n}\n",
            ),
        ],
    );
    assert_stdout(&output, "10\n40\n");
    assert!(
        String::from_utf8_lossy(&output.stderr).is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn modular_project_diagnostics_reject_cycles_missing_definitions_and_conflicts() {
    if !ensure_native() {
        return;
    }
    let cases = [
        (
            "modular-cycle",
            "main.e",
            vec![
                ("a.eh", "@lang en;\n#include \"b.eh\"\n"),
                ("b.eh", "@lang en;\n#include \"a.eh\"\n"),
                ("main.e", "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n"),
            ],
            "E-M0010",
        ),
        (
            "modular-missing-definition",
            "main.e",
            vec![
                ("library.eh", "@lang en;\nfunction integer missing(integer value);\n"),
                (
                    "main.e",
                    "@lang en;\n#include \"library.eh\"\nfunction main() { display missing(1); return 0; }\n",
                ),
            ],
            "E-M0005",
        ),
        (
            "modular-conflict",
            "main.e",
            vec![
                ("library.eh", "@lang en;\nfunction integer value(integer number);\n"),
                (
                    "library.e",
                    "@lang en;\n#include \"library.eh\"\nfunction integer value(long number) { return 1; }\n",
                ),
                (
                    "main.e",
                    "@lang en;\n#include \"library.eh\"\nfunction main() { display value(1); return 0; }\n",
                ),
            ],
            "E-M0003",
        ),
        (
            "modular-ambiguous",
            "main.e",
            vec![
                ("a.eh", "@lang en;\nfunction integer value();\n"),
                ("a.e", "@lang en;\nfunction integer value() { return 1; }\n"),
                ("b.eh", "@lang en;\nfunction integer value();\n"),
                ("b.e", "@lang en;\nfunction integer value() { return 2; }\n"),
                (
                    "main.e",
                    "@lang en;\n#include \"a.eh\"\n#include \"b.eh\"\nfunction main() { display value(); return 0; }\n",
                ),
            ],
            "E-M0006",
        ),
        (
            "modular-path-escape",
            "project/main.e",
            vec![
                ("outside.eh", "@lang en;\nfunction integer outside();\n"),
                (
                    "project/main.e",
                    "@lang en;\n#include \"../outside.eh\"\nfunction main() { return 0; }\n",
                ),
            ],
            "E-M0012",
        ),
        (
            "modular-missing-header",
            "main.e",
            vec![(
                "main.e",
                "@lang en;\n#include \"missing.eh\"\nfunction main() { return 0; }\n",
            )],
            "E-M0013",
        ),
        (
            "modular-multiple-entry",
            "main.e",
            vec![
                ("a.eh", "@lang en;\nfunction integer a();\n"),
                ("a.e", "@lang en;\n#include \"a.eh\"\nfunction integer a() { return 1; }\nfunction main() { return 0; }\n"),
                ("b.eh", "@lang en;\nfunction integer b();\n"),
                ("b.e", "@lang en;\n#include \"b.eh\"\nfunction integer b() { return 2; }\nfunction main() { return 0; }\n"),
                ("main.e", "@lang en;\n#include \"a.eh\"\n#include \"b.eh\"\nfunction main() { return 0; }\n"),
            ],
            "E-M0007",
        ),
    ];
    for (label, root, files, code) in cases {
        let output = run_project_files(label, root, &files);
        assert_eq!(output.status.code(), Some(1), "{label}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{label}: {stderr}");
    }
}

#[test]
fn modular_imports_resolve_paths_with_spaces_and_unicode() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "modular-spaces",
        "main.e",
        &[
            (
                "espace café/calcul.eh",
                "@lang fr;\nfonction entier carre(entier nombre);\n",
            ),
            (
                "espace café/calcul.e",
                "@lang fr;\n#inclure \"calcul.eh\"\nfonction entier carre(entier nombre) { returner nombre * nombre; }\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"espace café/calcul.eh\"\nfunction main() { display carre(5); return 0; }\n",
            ),
        ],
    );
    assert_stdout(&output, "25\n");
}

#[test]
fn modular_translation_preserves_per_file_source_mapping() {
    if !ensure_native() {
        return;
    }
    let temp = TempDir::new("modular-translate");
    let header = temp.path().join("calculation.eh");
    let implementation = temp.path().join("calculation.e");
    let main = temp.path().join("main.e");
    fs::write(
        &header,
        "@lang en;\nfunction integer square(integer number);\n",
    )
    .expect("header");
    fs::write(
        &implementation,
        "@lang en;\n#include \"calculation.eh\"\nfunction integer square(integer number) { return number * number; }\n",
    )
    .expect("implementation");
    fs::write(
        &main,
        "@lang en;\n#include \"calculation.eh\"\nfunction main() { display square(5); return 0; }\n",
    )
    .expect("main");
    let translate = ec()
        .arg("translate")
        .arg(&main)
        .arg("--to")
        .arg("c")
        .output()
        .expect("translate modular project");
    assert!(
        translate.status.success(),
        "translate failed: {}",
        String::from_utf8_lossy(&translate.stderr)
    );
    let c = String::from_utf8_lossy(&translate.stdout);
    assert!(
        c.contains("calculation.e"),
        "missing implementation source mapping"
    );
    assert!(c.contains("main.e"), "missing root source mapping");
}

#[test]
fn modular_projects_execute_in_debug_and_release() {
    if !ensure_native() {
        return;
    }
    for profile in ["--debug", "--release"] {
        let output = ec()
            .arg("run")
            .arg(fixture("examples/modular/en/project/main.e"))
            .arg(profile)
            .output()
            .expect("run modular profile");
        assert_stdout(&output, "7\n16\n25\n");
    }
}

#[test]
fn modular_public_structure_reference_projects_execute() {
    if !ensure_native() {
        return;
    }
    let cases = [
        ("examples/modular/fr/point/principal.e", "30\n"),
        ("examples/modular/en/point/main.e", "30\n"),
        ("examples/modular/mixed/french_point/main.e", "30\n"),
        ("examples/modular/mixed/english_point/principal.e", "30\n"),
    ];
    for (relative, expected) in cases {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run modular public-structure project");
        assert_stdout(&output, expected);
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn modular_recursive_public_structure_shares_type_identity() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "modular-public-node",
        "main.e",
        &[
            (
                "node.eh",
                "@lang en;\nstruct Node { integer value; Pointer<Node> next; }\nfunction Pointer<Node> makeNode(integer value);\nfunction integer sumList(Pointer<Node> head);\n",
            ),
            (
                "node.e",
                "@lang en;\n#include \"node.eh\"\n#include<memory.eh>\nfunction Pointer<Node> makeNode(integer value) {\n define Pointer<Node> node = MemoryAllocate<Node>(1);\n if (node == null) { return null; }\n node[0].value = value;\n node[0].next = null;\n return node;\n}\nfunction integer sumList(Pointer<Node> head) {\n define integer total = 0;\n define Pointer<Node> current = head;\n while (current != null) {\n  total = total + current[0].value;\n  current = current[0].next;\n }\n return total;\n}\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"node.eh\"\n#include<memory.eh>\nfunction main() {\n define Pointer<Node> first = makeNode(10);\n define Pointer<Node> second = makeNode(20);\n if (first == null || second == null) { return 1; }\n first[0].next = second;\n display sumList(first);\n MemoryFree(second);\n MemoryFree(first);\n return 0;\n}\n",
            ),
        ],
    );
    assert_stdout(&output, "30\n");
}

#[test]
fn modular_public_structures_support_arrays_and_typed_reallocation() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "modular-public-arrays",
        "main.e",
        &[
            (
                "geometry.eh",
                "@lang en;\nstruct Point { integer x; integer y; }\nstruct Buffer { Point points[2]; integer count; }\nfunction Buffer makeBuffer();\nfunction Pointer<Point> grow(Pointer<Point> points, integer count);\n",
            ),
            (
                "geometry.e",
                "@lang en;\n#include \"geometry.eh\"\n#include<memory.eh>\nfunction Buffer makeBuffer() {\n return Buffer { points: { Point { x: 1, y: 2 }, Point { x: 3, y: 4 } }, count: 2 };\n}\nfunction Pointer<Point> grow(Pointer<Point> points, integer count) {\n return MemoryReallocate<Point>(points, count);\n}\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"geometry.eh\"\n#include<memory.eh>\nfunction main() {\n define Buffer buffer = makeBuffer();\n display buffer.points[0].x + buffer.points[1].y + buffer.count;\n define Pointer<Point> points = MemoryAllocate<Point>(1);\n if (points == null) { return 1; }\n points[0].x = 7;\n define Pointer<Point> grown = grow(points, 2);\n if (grown == null) { MemoryFree(points); return 1; }\n points = grown;\n points[1].y = 9;\n display points[0].x + points[1].y;\n MemoryFree(points);\n return 0;\n}\n",
            ),
        ],
    );
    assert_stdout(&output, "7\n16\n");
}

#[test]
fn dynamic_array_reference_programs_execute() {
    if !ensure_native() {
        return;
    }
    for relative in ["examples/en/dynamic_array.e", "examples/fr/dynamic_array.e"] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run dynamic-array reference");
        assert_stdout(&output, "10\n20\n30\n");
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn modular_dynamic_array_reference_projects_execute() {
    if !ensure_native() {
        return;
    }
    let cases = [
        (
            "examples/modular/en/dynamic_array/main.e",
            "3\n4\n60\n5\n7\n74\n",
        ),
        (
            "examples/modular/fr/dynamic_array/principal.e",
            "3\n4\n60\n5\n7\n74\n",
        ),
        (
            "examples/modular/mixed/french_dynamic_array/main.e",
            "2\n30\n",
        ),
        (
            "examples/modular/mixed/english_dynamic_array/principal.e",
            "2\n30\n",
        ),
    ];
    for (relative, expected) in cases {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run modular dynamic-array project");
        assert_stdout(&output, expected);
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn dynamic_array_growth_across_many_capacity_boundaries() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "dynamic-array-growth",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> values = ArrayCreate<integer>(0);\n define integer i = 0;\n while (i < 1000) {\n  if (not ArrayAppend(PointerAddress(values), i)) { ArrayFree(PointerAddress(values)); return 1; }\n  i = i + 1;\n }\n display ArrayLength(values);\n display values[0];\n display values[999];\n define integer total = 0;\n define long j = 0;\n while (j < ArrayLength(values)) { total = total + values[j]; j = j + 1; }\n display total;\n ArrayFree(PointerAddress(values));\n return 0;\n}\n",
        )],
    );
    assert_stdout(&output, "1000\n0\n999\n499500\n");
}

#[test]
fn dynamic_array_runtime_bounds_are_mandatory() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "dynamic-array-bounds",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> values = ArrayCreate<integer>(0);\n if (not ArrayAppend(PointerAddress(values), 1)) { return 1; }\n display values[1];\n return 0;\n}\n",
        )],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("E-R0010"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn dynamic_array_struct_and_string_elements_execute() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "dynamic-array-elements",
        "main.e",
        &[
            (
                "types.eh",
                "@lang en;\nstruct Pair { integer left; integer right; }\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"types.eh\"\n#include<collection.eh>\nfunction main() {\n define DynamicArray<string> words = ArrayCreate<string>(0);\n if (not ArrayAppend(PointerAddress(words), \"hello\")) { return 1; }\n display words[0];\n ArrayFree(PointerAddress(words));\n define DynamicArray<Pair> pairs = ArrayCreate<Pair>(0);\n if (not ArrayAppend(PointerAddress(pairs), Pair { left: 1, right: 2 })) { return 2; }\n pairs[0].left = 10;\n display pairs[0].left + pairs[0].right;\n ArrayFree(PointerAddress(pairs));\n return 0;\n}\n",
            ),
        ],
    );
    assert_stdout(&output, "hello\n12\n");
}

#[test]
fn dynamic_array_debug_and_release_profiles_match() {
    if !ensure_native() {
        return;
    }
    for profile in ["--debug", "--release"] {
        let output = ec()
            .arg("run")
            .arg(fixture("examples/modular/en/dynamic_array/main.e"))
            .arg(profile)
            .output()
            .expect("run dynamic-array profile");
        assert_stdout(&output, "3\n4\n60\n5\n7\n74\n");
    }
}

#[test]
fn dynamic_array_negative_indices_are_bounds_checked() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "dynamic-array-negative",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> values = ArrayCreate<integer>(0);\n if (not ArrayAppend(PointerAddress(values), 1)) { return 1; }\n display values[-1];\n return 0;\n}\n",
        )],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("E-R0010"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn extended_memory_reference_programs_execute() {
    if !ensure_native() {
        return;
    }
    for relative in [
        "examples/en/extended_memory.e",
        "examples/fr/extended_memory.e",
    ] {
        let output = ec()
            .arg("run")
            .arg(fixture(relative))
            .output()
            .expect("run extended-memory reference");
        assert_stdout(&output, "16\n5\n5\n10\n5\n");
        assert!(
            String::from_utf8_lossy(&output.stderr).is_empty(),
            "{relative}: unexpected stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn extended_memory_operations_cross_module_boundaries() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "extended-memory-modular",
        "main.e",
        &[
            (
                "memory_ops.eh",
                "@lang en;\n#include<memory.eh>\nfunction void fillValues(Pointer<integer> values, long count, integer value);\nfunction void copyValues(Pointer<integer> destination, long destinationOffset, Pointer<integer> source, long sourceOffset, long count);\nfunction void moveValues(Pointer<integer> destination, long destinationOffset, Pointer<integer> source, long sourceOffset, long count);\nfunction long sizeOf(Pointer<integer> values);\n",
            ),
            (
                "memory_ops.e",
                "@lang en;\n#include \"memory_ops.eh\"\n#include<memory.eh>\nfunction void fillValues(Pointer<integer> values, long count, integer value) { MemoryFill(values, 0, count, value); }\nfunction void copyValues(Pointer<integer> destination, long destinationOffset, Pointer<integer> source, long sourceOffset, long count) { MemoryCopy(destination, destinationOffset, source, sourceOffset, count); }\nfunction void moveValues(Pointer<integer> destination, long destinationOffset, Pointer<integer> source, long sourceOffset, long count) { MemoryMove(destination, destinationOffset, source, sourceOffset, count); }\nfunction long sizeOf(Pointer<integer> values) { return MemorySize(values); }\n",
            ),
            (
                "main.e",
                "@lang en;\n#include \"memory_ops.eh\"\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> source = MemoryAllocate<integer>(4);\n if (source == null) { return 1; }\n define Pointer<integer> destination = MemoryAllocate<integer>(4);\n if (destination == null) { MemoryFree(source); return 1; }\n fillValues(source, 4, 5);\n source[1] = 10;\n copyValues(destination, 0, source, 0, 4);\n moveValues(destination, 1, destination, 0, 3);\n display sizeOf(destination);\n display destination[0];\n display destination[1];\n display destination[2];\n display destination[3];\n display sizeOf(source);\n MemoryFree(destination);\n MemoryFree(source);\n return 0;\n}\n",
            ),
        ],
    );
    assert_stdout(&output, "16\n5\n5\n10\n5\n16\n");
}

#[test]
fn extended_memory_runtime_rejects_overlap_and_invalid_ranges() {
    if !ensure_native() {
        return;
    }
    let overlap = run_project_files(
        "extended-memory-overlap",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(4);\n if (values == null) { return 1; }\n MemoryCopy(values, 1, values, 0, 3);\n MemoryFree(values);\n return 0;\n}\n",
        )],
    );
    assert_eq!(overlap.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&overlap.stderr).contains("E-R0024"),
        "{}",
        String::from_utf8_lossy(&overlap.stderr)
    );

    let range = run_project_files(
        "extended-memory-range",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(2);\n if (values == null) { return 1; }\n MemoryFill(values, 1, 2, 7);\n MemoryFree(values);\n return 0;\n}\n",
        )],
    );
    assert_eq!(range.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&range.stderr).contains("E-R0023"),
        "{}",
        String::from_utf8_lossy(&range.stderr)
    );

    let interior = run_project_files(
        "extended-memory-interior",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(2);\n if (values == null) { return 1; }\n display MemorySize(PointerAddress(values[1]));\n MemoryFree(values);\n return 0;\n}\n",
        )],
    );
    assert_eq!(interior.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&interior.stderr).contains("E-R0021"),
        "{}",
        String::from_utf8_lossy(&interior.stderr)
    );
}

#[test]
fn extended_memory_typed_fill_supports_floats_booleans_and_characters() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "extended-memory-typed-fill",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<decimal> decimals = MemoryAllocate<decimal>(2);\n if (decimals == null) { return 1; }\n MemoryFill(decimals, 0, 2, 1.5);\n display decimals[0] + decimals[1];\n MemoryFree(decimals);\n define Pointer<boolean> flags = MemoryAllocate<boolean>(2);\n if (flags == null) { return 2; }\n MemoryFill(flags, 0, 2, true);\n display flags[1];\n MemoryFree(flags);\n define Pointer<character> characters = MemoryAllocate<character>(2);\n if (characters == null) { return 3; }\n MemoryFill(characters, 0, 2, 'A');\n display characters[1];\n MemoryFree(characters);\n return 0;\n}\n",
        )],
    );
    assert_stdout(&output, "3\ntrue\nA\n");
}

#[test]
fn documentation_dynamic_array_example_executes_bilingually() {
    if !ensure_native() {
        return;
    }
    let cases = [
        (
            "documentation-fr",
            "@lang fr;\n#inclure<collection.eh>\n\nfonction principal() {\n    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);\n    definir entier i = 0;\n    tantque (i < 3) {\n        si (non TableauAjouter(PointeurAdresse(nombres), i * 10)) {\n            TableauLiberer(PointeurAdresse(nombres));\n            returner 1;\n        }\n        i = i + 1;\n    }\n    definir long position = 0;\n    tantque (position < TableauTaille(nombres)) {\n        afficher nombres[position];\n        position = position + 1;\n    }\n    TableauLiberer(PointeurAdresse(nombres));\n    returner 0;\n}\n",
        ),
        (
            "documentation-en",
            "@lang en;\n#include<collection.eh>\n\nfunction main() {\n    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n    define integer i = 0;\n    while (i < 3) {\n        if (not ArrayAppend(PointerAddress(numbers), i * 10)) {\n            ArrayFree(PointerAddress(numbers));\n            return 1;\n        }\n        i = i + 1;\n    }\n    define long position = 0;\n    while (position < ArrayLength(numbers)) {\n        display numbers[position];\n        position = position + 1;\n    }\n    ArrayFree(PointerAddress(numbers));\n    return 0;\n}\n",
        ),
    ];
    for (label, source) in cases {
        let output = run_project_files(label, "main.e", &[("main.e", source)]);
        assert_stdout(&output, "0\n10\n20\n");
    }
}

#[test]
fn collection_release_is_repeatable_and_the_descriptor_is_reusable() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "collection-release-reuse",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<collection.eh>\nfunction main() {\n define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n if (not ArrayAppend(PointerAddress(numbers), 1)) { return 1; }\n ArrayFree(PointerAddress(numbers));\n display ArrayLength(numbers);\n display ArrayCapacity(numbers);\n ArrayFree(PointerAddress(numbers));\n if (not ArrayAppend(PointerAddress(numbers), 2)) { return 2; }\n display ArrayLength(numbers);\n display numbers[0];\n ArrayFree(PointerAddress(numbers));\n return 0;\n}\n",
        )],
    );
    assert_stdout(&output, "0\n0\n1\n2\n");
}

#[test]
fn collection_resize_evaluates_fill_exactly_once_even_without_growth() {
    if !ensure_native() {
        return;
    }
    let output = run_project_files(
        "collection-fill-once",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<collection.eh>\nfunction integer nextFill(Pointer<integer> counter) {\n PointerValue(counter) = PointerValue(counter) + 1;\n return 100;\n}\nfunction main() {\n define DynamicArray<integer> numbers = ArrayCreate<integer>(0);\n define integer count = 0;\n if (not ArrayResize(PointerAddress(numbers), 3, nextFill(PointerAddress(count)))) { return 1; }\n display count;\n display numbers[2];\n if (not ArrayResize(PointerAddress(numbers), 2, nextFill(PointerAddress(count)))) { return 2; }\n display count;\n display numbers[1];\n ArrayFree(PointerAddress(numbers));\n return 0;\n}\n",
        )],
    );
    assert_stdout(&output, "1\n100\n2\n100\n");
}

#[test]
fn extended_memory_zero_count_and_null_free_contracts_hold() {
    if !ensure_native() {
        return;
    }
    let success = run_project_files(
        "extended-memory-zero",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(2);\n if (values == null) { return 1; }\n MemoryFill(values, 0, 2, 7);\n MemoryCopy(values, 2, values, 0, 0);\n MemoryMove(values, 0, values, 2, 0);\n display values[0];\n display values[1];\n MemoryFree(values);\n define Pointer<integer> empty = null;\n MemoryFree(empty);\n return 0;\n}\n",
        )],
    );
    assert_stdout(&success, "7\n7\n");

    let failure = run_project_files(
        "extended-memory-zero-range",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(2);\n if (values == null) { return 1; }\n MemoryCopy(values, 3, values, 0, 0);\n MemoryFree(values);\n return 0;\n}\n",
        )],
    );
    assert_eq!(failure.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&failure.stderr).contains("E-R0023"),
        "{}",
        String::from_utf8_lossy(&failure.stderr)
    );

    let maximum = run_project_files(
        "extended-memory-max-count",
        "main.e",
        &[(
            "main.e",
            "@lang en;\n#include<memory.eh>\nfunction main() {\n define Pointer<integer> values = MemoryAllocate<integer>(1);\n if (values == null) { return 1; }\n MemoryFill(values, 0, 9223372036854775807, 1);\n MemoryFree(values);\n return 0;\n}\n",
        )],
    );
    assert_eq!(maximum.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&maximum.stderr).contains("E-R0023"),
        "{}",
        String::from_utf8_lossy(&maximum.stderr)
    );
}
