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

fn native_compiler() -> String {
    env::var("EC_CC")
        .or_else(|_| env::var("CC"))
        .unwrap_or_else(|_| {
            if cfg!(windows) {
                "cl".to_string()
            } else {
                "cc".to_string()
            }
        })
}

fn native_available() -> bool {
    let value = native_compiler();
    if value.trim().is_empty() {
        return false;
    }
    let name = Path::new(&value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&value)
        .to_ascii_lowercase();
    let mut command = Command::new(&value);
    if name == "cl" || name == "cl.exe" || name.contains("clang-cl") {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    command
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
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
    if !native_available() {
        eprintln!("skipping native interop test: no C17 compiler");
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
    if !native_available() {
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
    if !native_available() {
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
    if !native_available() {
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
    if !native_available() {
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
    if !native_available() {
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
