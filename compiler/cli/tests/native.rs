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
