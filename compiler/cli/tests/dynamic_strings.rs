//! DO021 bilingual owned dynamic-string integration tests.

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
            "ec-dynamic-strings-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        fs::write(&path, contents).expect("source");
        path
    }

    fn run(&self, profile: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(self.path.join("main.e"))
            .arg(format!("--{profile}"))
            .current_dir(&self.path)
            .output()
            .expect("run ec")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn native_available() -> bool {
    let value = env::var("EC_CC")
        .or_else(|_| env::var("CC"))
        .unwrap_or_else(|_| "cc".to_string());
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

const ENGLISH_BASIC: &str = r#"@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(message), " Easy C")) { return 2; }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    display StringLength(message);
    return 0;
}
"#;

const FRENCH_BASIC: &str = r#"@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour")) { returner 1; }
    si (non TexteAjouter(PointeurAdresse(message), " Easy C")) { returner 2; }
    afficher message;
    afficher TexteLongueur(message);
    TexteLiberer(PointeurAdresse(message));
    afficher TexteLongueur(message);
    returner 0;
}
"#;

#[test]
fn english_and_french_create_append_display_and_release() {
    if !native_available() {
        eprintln!("skipping dynamic-string test: no C17 compiler");
        return;
    }
    for (label, source) in [("en", ENGLISH_BASIC), ("fr", FRENCH_BASIC)] {
        let temp = TempDir::new(label);
        temp.write("main.e", source);
        for profile in ["debug", "release"] {
            let output = temp.run(profile);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{} ({profile}): {}",
                label,
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                "Bonjour Easy C\n14\n0\n"
            );
        }
    }
}

#[test]
fn reserve_clear_compare_release_and_reuse_are_stable() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("reuse");
    temp.write(
        "main.e",
        r#"@lang en;
#include<string.eh>
function main() {
    define DynamicString a = StringCreate();
    define DynamicString b = StringCreate();
    if (not StringReserve(PointerAddress(a), 100)) { return 1; }
    if (StringCapacity(a) < 100) { return 2; }
    if (not StringAppend(PointerAddress(a), "Bonjour")) { return 3; }
    if (not StringAppend(PointerAddress(b), "Bonjour")) { return 4; }
    if (StringCompare(a, b) != 0) { return 5; }
    if (not StringAppend(PointerAddress(b), "x")) { return 6; }
    if (StringCompare(a, b) != -1) { return 7; }
    if (StringCompare(b, a) != 1) { return 8; }
    StringClear(PointerAddress(a));
    display StringLength(a);
    if (StringCapacity(a) < 100) { return 9; }
    if (not StringAppend(PointerAddress(a), "Easy C")) { return 10; }
    display a;
    StringFree(PointerAddress(a));
    StringFree(PointerAddress(a));
    if (StringLength(a) != 0 or StringCapacity(a) != 0) { return 11; }
    if (not StringAppend(PointerAddress(a), "again")) { return 12; }
    display a;
    StringFree(PointerAddress(a));
    StringFree(PointerAddress(b));
    return 0;
}
"#,
    );
    let output = temp.run("debug");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "0\nEasy C\nagain\n"
    );
}

#[test]
fn utf8_byte_lengths_embedded_nul_and_line_endings_are_exact() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("bytes");
    temp.write(
        "main.e",
        r#"@lang en;
#include<string.eh>
function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "café")) { return 1; }
    if (not StringAppend(PointerAddress(message), " 中文")) { return 2; }
    if (not StringAppend(PointerAddress(message), " مرحبا")) { return 3; }
    if (not StringAppend(PointerAddress(message), " 😀")) { return 4; }
    display message;
    display StringLength(message);
    StringClear(PointerAddress(message));
    if (not StringAppend(PointerAddress(message), "A\0B")) { return 5; }
    display message;
    display StringLength(message);
    StringClear(PointerAddress(message));
    if (not StringAppend(PointerAddress(message), "line\nline\r\nend")) { return 6; }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
"#,
    );
    let output = temp.run("debug");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = b"caf\xC3\xA9 \xE4\xB8\xAD\xE6\x96\x87 \xD9\x85\xD8\xB1\xD8\xAD\xD8\xA8\xD8\xA7 \xF0\x9F\x98\x80\n28\nA\x00B\n3\nline\nline\r\nend\n14\n";
    assert_eq!(output.stdout, expected);
}

#[test]
fn empty_created_and_cleared_strings_display_a_single_newline() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("empty");
    temp.write(
        "main.e",
        r#"@lang en;
#include<string.eh>
function main() {
    define DynamicString message = StringCreate();
    display message;
    display StringLength(message);
    if (not StringAppend(PointerAddress(message), "x")) { return 1; }
    StringClear(PointerAddress(message));
    display message;
    display StringCapacity(message);
    StringFree(PointerAddress(message));
    display message;
    return 0;
}
"#,
    );
    let output = temp.run("release");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"\n0\n\n1\n\n");
}

#[test]
fn debug_text_storage_leak_report_is_release_quiet() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("leak");
    temp.write(
        "main.e",
        r#"@lang en;
#include<string.eh>
function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "leak")) { return 1; }
    return 0;
}
"#,
    );
    let debug = temp.run("debug");
    assert_eq!(debug.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&debug.stderr);
    assert!(
        stderr.contains("DynamicString storage"),
        "debug stderr: {stderr}"
    );
    let release = temp.run("release");
    assert_eq!(release.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&release.stderr).is_empty(),
        "release stderr: {}",
        String::from_utf8_lossy(&release.stderr)
    );
}
