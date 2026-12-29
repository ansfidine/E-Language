//! DO024 scalar native C interoperability integration tests.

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
            "ec-native-interop-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("fixture parent");
        }
        fs::write(&path, contents).expect("fixture");
        path
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
        command.current_dir(&self.path);
        command
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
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

const NATIVE_HEADER: &str = r#"#include <stdint.h>
int32_t doubler(int32_t value);
int64_t add_long(int64_t left, int64_t right);
float half(float value);
_Bool is_positive(int32_t value);
void notify(int32_t value);
"#;

const NATIVE_SOURCE: &str = r#"#include "native.h"
int32_t doubler(int32_t value) { return value * 2; }
int64_t add_long(int64_t left, int64_t right) { return left + right; }
float half(float value) { return value / 2.0f; }
_Bool is_positive(int32_t value) { return value > 0; }
void notify(int32_t value) { (void)value; }
"#;

fn build_and_run(temp: &TempDir, source: &str) -> Output {
    temp.write("main.e", source);
    temp.write("native.h", NATIVE_HEADER);
    temp.write("native.c", NATIVE_SOURCE);
    let build = temp
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    Command::new(executable).output().expect("run program")
}

#[test]
fn scalar_native_calls_execute_in_both_languages() {
    if !require_native() {
        return;
    }
    let english = TempDir::new("en");
    let output = build_and_run(
        &english,
        r#"@lang en;
extern "C" {
    function integer doubler(integer value);
    function long addLong(long left, long right) symbol "add_long";
    function decimal half(decimal value);
    function boolean isPositive(integer value) symbol "is_positive";
    function void notify(integer value);
}
function main() {
    display doubler(21);
    display addLong(40, 2);
    display half(21.0);
    display isPositive(3);
    notify(1);
    return 0;
}
"#,
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "42\n42\n10.5\ntrue\n"
    );

    let french = TempDir::new("fr");
    let output = build_and_run(
        &french,
        r#"@lang fr;
externe "C" {
    fonction entier doubler(entier valeur);
    fonction long ajouterLong(long gauche, long droite) symbole "add_long";
    fonction decimal moitie(decimal valeur) symbole "half";
    fonction booleen estPositif(entier valeur) symbole "is_positive";
    fonction vide notifier(entier valeur) symbole "notify";
}
fonction principal() {
    afficher doubler(21);
    afficher ajouterLong(40, 2);
    afficher moitie(21.0);
    afficher estPositif(3);
    notifier(1);
    returner 0;
}
"#,
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "42\n42\n10.5\nvrai\n"
    );
}

#[test]
fn native_dependency_and_header_failures_are_controlled() {
    if !require_native() {
        return;
    }
    let missing_header = TempDir::new("missing-header");
    missing_header.write("main.e", "@lang en;\nextern \"C\" { function integer f(integer x); }\nfunction main() { return 0; }\n");
    let output = missing_header
        .command()
        .args([
            "build",
            "main.e",
            "--native-header",
            "missing.h",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert_eq!(output.status.code(), Some(2));

    let conflicting_header = TempDir::new("conflict");
    conflicting_header.write("main.e", "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(2); return 0; }\n");
    conflicting_header.write(
        "native.h",
        "#include <stdint.h>\nint64_t doubler(int64_t value);\n",
    );
    conflicting_header.write(
        "native.c",
        "#include \"native.h\"\nint64_t doubler(int64_t value) { return value; }\n",
    );
    let output = conflicting_header
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert_ne!(output.status.code(), Some(0));

    let missing_symbol = TempDir::new("missing-symbol");
    missing_symbol.write("main.e", "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(2); return 0; }\n");
    missing_symbol.write(
        "native.h",
        "#include <stdint.h>\nint32_t doubler(int32_t value);\n",
    );
    missing_symbol.write(
        "native.c",
        "#include <stdint.h>\nint32_t other(int32_t value) { return value; }\n",
    );
    let output = missing_symbol
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert_ne!(output.status.code(), Some(0));
    assert!(!output.stderr.is_empty());

    let invalid_library = TempDir::new("invalid-library");
    invalid_library.write("main.e", "@lang en;\nfunction main() { return 0; }\n");
    let output = invalid_library
        .command()
        .args([
            "build",
            "main.e",
            "--native-library",
            "-bad",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert_eq!(output.status.code(), Some(2));

    let unsupported_pointer = TempDir::new("pointer");
    unsupported_pointer.write("main.e", "@lang en;\nextern \"C\" { function integer bad(Pointer<integer> value); }\nfunction main() { return 0; }\n");
    let output = unsupported_pointer
        .command()
        .args(["check", "main.e"])
        .output()
        .expect("check");
    assert_ne!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-T0106"));
}

#[test]
fn native_static_library_links_and_runs() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("static-lib");
    temp.write("main.e", "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(21); return 0; }\n");
    temp.write(
        "native.h",
        "#include <stdint.h>\nint32_t doubler(int32_t value);\n",
    );
    let native_c = temp.write(
        "native.c",
        "#include \"native.h\"\nint32_t doubler(int32_t value) { return value * 2; }\n",
    );
    let compiler = native_compiler();
    let name = Path::new(&compiler)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&compiler)
        .to_ascii_lowercase();
    let msvc = name == "cl" || name == "cl.exe" || name.contains("clang-cl");
    if msvc {
        let object = temp.path.join("native.obj");
        let status = Command::new(&compiler)
            .args(["/nologo", "/c"])
            .arg(&native_c)
            .arg(format!("/Fo:{}", object.display()))
            .status()
            .expect("cl");
        assert!(status.success());
        let status = Command::new("lib.exe")
            .args(["/nologo", "/OUT:doubler.lib"])
            .arg(&object)
            .current_dir(&temp.path)
            .status()
            .expect("lib.exe");
        assert!(status.success());
        assert!(temp.path.join("doubler.lib").is_file());
    } else {
        let object = temp.path.join("native.o");
        let status = Command::new(&compiler)
            .args(["-std=c17", "-O2", "-c"])
            .arg(&native_c)
            .arg("-o")
            .arg(&object)
            .status()
            .expect("cc");
        assert!(status.success());
        let status = Command::new("ar")
            .args(["rcs", "libdoubler.a"])
            .arg(&object)
            .current_dir(&temp.path)
            .status()
            .expect("ar");
        assert!(status.success());
    }
    let build = temp
        .command()
        .arg("build")
        .arg("main.e")
        .arg("--native-header")
        .arg("native.h")
        .arg("--native-include")
        .arg(".")
        .arg("--native-library")
        .arg("doubler")
        .arg("--native-library-path")
        .arg(&temp.path)
        .arg("-o")
        .arg("program")
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let output = Command::new(executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}

#[test]
fn external_wrappers_work_across_mixed_language_modules() {
    if !require_native() {
        return;
    }
    let french_module = TempDir::new("mixed-fr-module");
    french_module.write(
        "rapport.eh",
        "@lang fr;\nfonction entier doublerViaC(entier valeur);\n",
    );
    french_module.write(
        "rapport.e",
        "@lang fr;\n#inclure \"rapport.eh\"\nexterne \"C\" { fonction entier doubler(entier valeur); }\nfonction entier doublerViaC(entier valeur) { returner doubler(valeur); }\n",
    );
    french_module.write("main.e", "@lang en;\n#include \"rapport.eh\"\nfunction main() { display doublerViaC(21); return 0; }\n");
    french_module.write("native.h", NATIVE_HEADER);
    french_module.write("native.c", NATIVE_SOURCE);
    let build = french_module
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable = french_module.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let output = Command::new(executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");

    let english_module = TempDir::new("mixed-en-module");
    english_module.write(
        "report.eh",
        "@lang en;\nfunction integer doubleViaC(integer value);\n",
    );
    english_module.write(
        "report.e",
        "@lang en;\n#include \"report.eh\"\nextern \"C\" { function integer doubler(integer value); }\nfunction integer doubleViaC(integer value) { return doubler(value); }\n",
    );
    english_module.write("main.e", "@lang fr;\n#inclure \"report.eh\"\nfonction principal() { afficher doubleViaC(21); returner 0; }\n");
    english_module.write("native.h", NATIVE_HEADER);
    english_module.write("native.c", NATIVE_SOURCE);
    let build = english_module
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable = english_module.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let output = Command::new(executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}

#[test]
fn external_calls_preserve_evaluation_order_and_side_effects() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("semantics");
    temp.write(
        "main.e",
        r#"@lang en;
extern "C" {
    function integer combine(integer left, integer right);
    function void bump();
    function integer total();
    function integer next();
}
function integer first() { display "first"; return 1; }
function integer second() { display "second"; return 2; }
function main() {
    display combine(first(), second());
    bump();
    bump();
    bump();
    display total();
    display next();
    display next();
    return 0;
}
"#,
    );
    temp.write(
        "native.h",
        "#include <stdint.h>\nint32_t combine(int32_t left, int32_t right);\nvoid bump(void);\nint32_t total(void);\nint32_t next(void);\n",
    );
    temp.write(
        "native.c",
        r#"#include "native.h"
static int32_t counter = 0;
static int32_t sequence = 0;
int32_t combine(int32_t left, int32_t right) { return left * 10 + right; }
void bump(void) { counter++; }
int32_t total(void) { return counter; }
int32_t next(void) { sequence++; return sequence; }
"#,
    );
    let build = temp
        .command()
        .args([
            "build",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
            "-o",
            "program",
        ])
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let output = Command::new(executable).output().expect("run");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "first\nsecond\n12\n3\n1\n2\n"
    );
}

#[test]
fn check_and_translate_handle_external_declarations_without_native_builds() {
    let temp = TempDir::new("translate");
    temp.write("main.e", "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(21); return 0; }\n");
    temp.write(
        "native.h",
        "#include <stdint.h>\nint32_t doubler(int32_t value);\n",
    );
    let check = temp
        .command()
        .args(["check", "main.e"])
        .output()
        .expect("check");
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let translate = temp
        .command()
        .args([
            "translate",
            "main.e",
            "--to",
            "c",
            "--native-header",
            "native.h",
        ])
        .output()
        .expect("translate");
    assert!(
        translate.status.success(),
        "{}",
        String::from_utf8_lossy(&translate.stderr)
    );
    let c = String::from_utf8_lossy(&translate.stdout);
    assert!(c.contains("extern int32_t doubler(int32_t);"));
    assert!(c.contains("native.h"));
    let rejected = temp
        .command()
        .args(["translate", "main.e", "--to", "c", "--c-source", "native.c"])
        .output()
        .expect("translate");
    assert_eq!(rejected.status.code(), Some(2));
}

#[test]
fn ec_run_accepts_native_sources_and_headers() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("run");
    temp.write("main.e", "@lang en;\nextern \"C\" { function integer doubler(integer value); }\nfunction main() { display doubler(21); return 0; }\n");
    temp.write(
        "native.h",
        "#include <stdint.h>\nint32_t doubler(int32_t value);\n",
    );
    temp.write(
        "native.c",
        "#include \"native.h\"\nint32_t doubler(int32_t value) { return value * 2; }\n",
    );
    let output = temp
        .command()
        .args([
            "run",
            "main.e",
            "--c-source",
            "native.c",
            "--native-header",
            "native.h",
            "--native-include",
            ".",
        ])
        .output()
        .expect("run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}

fn build_static_library(directory: &Path, name: &str, source: &str) {
    fs::create_dir_all(directory).expect("library directory");
    let compiler = native_compiler();
    let compiler_name = Path::new(&compiler)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&compiler)
        .to_ascii_lowercase();
    let msvc =
        compiler_name == "cl" || compiler_name == "cl.exe" || compiler_name.contains("clang-cl");
    let source_path = directory.join(format!("{name}.c"));
    fs::write(&source_path, source).expect("native library source");
    if msvc {
        let object = directory.join(format!("{name}.obj"));
        let status = Command::new(&compiler)
            .args(["/nologo", "/c"])
            .arg(&source_path)
            .arg(format!("/Fo:{}", object.display()))
            .status()
            .expect("cl");
        assert!(status.success());
        let status = Command::new("lib.exe")
            .args([
                "/nologo",
                &format!("/OUT:{}", directory.join(format!("{name}.lib")).display()),
            ])
            .arg(&object)
            .status()
            .expect("lib.exe");
        assert!(status.success());
    } else {
        let object = directory.join(format!("{name}.o"));
        let status = Command::new(&compiler)
            .args(["-std=c17", "-O2", "-c"])
            .arg(&source_path)
            .arg("-o")
            .arg(&object)
            .status()
            .expect("cc");
        assert!(status.success());
        let status = Command::new("ar")
            .args(["rcs", &format!("lib{name}.a")])
            .arg(&object)
            .current_dir(directory)
            .status()
            .expect("ar");
        assert!(status.success());
    }
}

#[test]
fn multiple_native_libraries_resolve_across_directories() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("multi-lib");
    temp.write(
        "main.e",
        "@lang en;\n\
         extern \"C\" {\n\
             function integer addone(integer value);\n\
             function integer twice(integer value);\n\
         }\n\
         function main() { display addone(20) + twice(11); return 0; }\n",
    );
    let first = temp.path.join("first library \u{00fc}");
    let second = temp.path.join("second library");
    build_static_library(
        &first,
        "addone",
        "int addone(int value) { return value + 1; }\n",
    );
    build_static_library(
        &second,
        "twice",
        "int twice(int value) { return value * 2; }\n",
    );

    for (label, paths, program_name) in [
        ("forward", [&first, &second], "program-forward"),
        ("reverse", [&second, &first], "program-reverse"),
    ] {
        let mut command = temp.command();
        command
            .arg("build")
            .arg("main.e")
            .arg("--native-library")
            .arg("addone")
            .arg("--native-library")
            .arg("twice");
        for path in paths {
            command.arg("--native-library-path").arg(path);
        }
        let output = command
            .arg("-o")
            .arg(program_name)
            .output()
            .expect("multi-library build");
        assert!(
            output.status.success(),
            "{label}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let executable = temp.path.join(if cfg!(windows) {
            format!("{program_name}.exe")
        } else {
            program_name.to_string()
        });
        let run = Command::new(executable).output().expect("run");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "43\n");
    }

    // The same library name in two explicit directories is ambiguous.
    build_static_library(
        &second,
        "addone",
        "int addone(int value) { return value + 100; }\n",
    );
    let duplicate = temp
        .command()
        .arg("build")
        .arg("main.e")
        .arg("--native-library")
        .arg("twice")
        .arg("--native-library")
        .arg("addone")
        .arg("--native-library-path")
        .arg(&first)
        .arg("--native-library-path")
        .arg(&second)
        .arg("-o")
        .arg("program-duplicate")
        .output()
        .expect("duplicate build");
    assert!(!duplicate.status.success());
    let diagnostics = String::from_utf8_lossy(&duplicate.stderr);
    assert!(
        diagnostics.contains("ambiguous native library `addone`"),
        "{diagnostics}"
    );

    // A missing library is a controlled nonzero failure.
    let missing = temp
        .command()
        .arg("build")
        .arg("main.e")
        .arg("--native-library")
        .arg("addone")
        .arg("--native-library")
        .arg("missing_library")
        .arg("--native-library-path")
        .arg(&first)
        .arg("-o")
        .arg("program-missing")
        .output()
        .expect("missing build");
    assert!(!missing.status.success());
}

#[test]
fn protected_build_inputs_are_never_overwritten() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("protected");
    temp.write("native.c", "int addone(int value) { return value + 1; }\n");
    let native_source = temp.path.join("native.c");
    let before = fs::read(&native_source).expect("native source");
    temp.write(
        "main.e",
        "@lang en;\n\
         extern \"C\" { function integer addone(integer value); }\n\
         function main() { display addone(1); return 0; }\n",
    );

    let executable_collision = temp
        .command()
        .arg("build")
        .arg("main.e")
        .arg("--c-source")
        .arg("native.c")
        .arg("-o")
        .arg("native.c")
        .output()
        .expect("source collision build");
    assert!(!executable_collision.status.success());
    assert_eq!(
        fs::read(&native_source).expect("native source after"),
        before
    );
    assert!(String::from_utf8_lossy(&executable_collision.stderr)
        .contains("refusing to overwrite build input"));

    // Generated C output must not replace the native source either.
    let generated_collision = temp
        .command()
        .arg("build")
        .arg("main.e")
        .arg("--c-source")
        .arg("native.c")
        .arg("--keep-c")
        .arg("-o")
        .arg("native")
        .output()
        .expect("generated C collision build");
    assert!(!generated_collision.status.success());
    assert_eq!(
        fs::read(&native_source).expect("native source after keep-c"),
        before
    );

    // Imported E headers and implementations are protected too.
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer square(integer value);\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer square(integer value) { return value * value; }\n",
    );
    temp.write(
        "module_main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display square(6); return 0; }\n",
    );
    for destination in ["calc.eh", "calc.e"] {
        let bytes = fs::read(temp.path.join(destination)).expect("module input");
        let build = temp
            .command()
            .arg("build")
            .arg("module_main.e")
            .arg("-o")
            .arg(destination)
            .output()
            .expect("module collision build");
        assert!(!build.status.success(), "{destination} should be protected");
        assert_eq!(
            fs::read(temp.path.join(destination)).expect("module input after"),
            bytes
        );
    }
}

#[test]
fn native_header_paths_are_platform_aware_and_reproducible() {
    let temp = TempDir::new("header-paths");
    temp.write("main.e", "@lang en;\nextern \"C\" { function void ping(); }\nfunction main() { ping(); return 0; }\n");

    #[cfg(not(windows))]
    {
        let header = "back\\slash.h";
        temp.write(header, "void ping(void);\n");
        let output = temp
            .command()
            .arg("translate")
            .arg("main.e")
            .arg("--to")
            .arg("c")
            .arg("--native-header")
            .arg(header)
            .arg("-o")
            .arg("main.c")
            .output()
            .expect("translate backslash header");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let generated = fs::read_to_string(temp.path.join("main.c")).expect("generated C");
        let expected = fs::canonicalize(temp.path.join(header)).expect("canonical header");
        assert!(
            generated.contains(&format!("#include \"{}\"", expected.display())),
            "backslash filename must be preserved literally; generated:\n{generated}\nexpected: {expected:?}"
        );
    }

    #[cfg(not(windows))]
    {
        let quoted = "with\"quote.h";
        temp.write(quoted, "void ping(void);\n");
        let rejected = temp
            .command()
            .arg("translate")
            .arg("main.e")
            .arg("--to")
            .arg("c")
            .arg("--native-header")
            .arg(quoted)
            .arg("-o")
            .arg("quoted.c")
            .output()
            .expect("translate quoted header");
        assert!(!rejected.status.success());
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("cannot be represented"));
    }
}

#[test]
fn separate_native_headers_use_native_include_directories() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("native-include");
    temp.write(
        "include/dependency.h",
        "#include <stdint.h>\nint32_t dependency_add(int32_t value);\n",
    );
    temp.write(
        "native.h",
        "#include <stdint.h>\n#include \"dependency.h\"\nint32_t with_dependency(int32_t value);\n",
    );
    temp.write(
        "native.c",
        "#include \"native.h\"\nint32_t dependency_add(int32_t value) { return value + 1; }\nint32_t with_dependency(int32_t value) { return dependency_add(value) * 2; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\nextern \"C\" { function integer with_dependency(integer value); }\nfunction main() { display with_dependency(20); return 0; }\n",
    );
    for args in [vec![], vec!["--release"]] {
        let executable = temp.path.join(format!(
            "program{}{}",
            args.len(),
            if cfg!(windows) { ".exe" } else { "" }
        ));
        let mut command = temp.command();
        command
            .arg("build")
            .arg("main.e")
            .arg("--c-source")
            .arg("native.c")
            .arg("--native-header")
            .arg("native.h")
            .arg("--native-include")
            .arg("include")
            .args(&args)
            .arg("-o")
            .arg(&executable)
            .env("EC_SEPARATE_COMPILATION", "1");
        let output = command.output().expect("separate native include build");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let run = Command::new(&executable).output().expect("run");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "42\n");
    }
}

#[test]
fn separate_native_sources_compile_into_contained_objects() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("native-objects");
    temp.write("one/lib.c", "int addone(int value) { return value + 1; }\n");
    temp.write("two/lib.c", "int twice(int value) { return value * 2; }\n");
    temp.write(
        "main.e",
        "@lang en;\nextern \"C\" { function integer addone(integer value); function integer twice(integer value); }\nfunction main() { display addone(20) + twice(11); return 0; }\n",
    );
    for profile in [vec![], vec!["--release"]] {
        let executable = temp.path.join(format!(
            "program-native-objects{}{}",
            profile.len(),
            if cfg!(windows) { ".exe" } else { "" }
        ));
        let output = temp
            .command()
            .arg("build")
            .arg("main.e")
            .arg("--c-source")
            .arg("one/lib.c")
            .arg("--c-source")
            .arg("two/lib.c")
            .args(&profile)
            .arg("-o")
            .arg(&executable)
            .env("EC_SEPARATE_COMPILATION", "1")
            .output()
            .expect("native object build");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let run = Command::new(&executable).output().expect("run");
        assert_eq!(String::from_utf8_lossy(&run.stdout), "43\n");
        for directory in ["one", "two"] {
            for extension in ["o", "obj", "pdb"] {
                let leaked = temp.path.join(directory).join(format!("lib.{extension}"));
                assert!(
                    !leaked.exists(),
                    "native artifact escaped staging: {}",
                    leaked.display()
                );
            }
        }
    }
}
