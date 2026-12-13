//! DO022 bilingual standard-input integration tests.

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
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
            "ec-standard-input-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path.join(name);
        fs::write(&path, contents.as_ref()).expect("fixture");
        path
    }
    fn run(&self, stdin: &[u8]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(self.path.join("main.e"))
            .current_dir(&self.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn ec");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(stdin)
            .expect("write stdin");
        child.wait_with_output().expect("run ec")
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

#[test]
fn english_input_replaces_on_success_and_handles_line_endings() {
    if !native_available() {
        eprintln!("skipping standard-input test: no C17 compiler");
        return;
    }
    let temp = TempDir::new("english");
    temp.write(
        "main.e",
        r#"@lang en;
#include<input.eh>
#include<string.eh>
function main() {
    define DynamicString line = StringCreate();
    if (not StringAppend(PointerAddress(line), "old")) { return 1; }
    if (not input(PointerAddress(line))) { return 2; }
    display StringLength(line);
    display line;
    if (not input(PointerAddress(line))) { return 3; }
    display StringLength(line);
    display line;
    if (not input(PointerAddress(line))) { return 4; }
    display StringLength(line);
    display line;
    if (not input(PointerAddress(line))) { return 5; }
    display StringLength(line);
    display line;
    if (input(PointerAddress(line))) { return 6; }
    display StringLength(line);
    StringFree(PointerAddress(line));
    return 0;
}
"#,
    );
    let output = temp.run(b"caf\xc3\xa9\r\n\r\nx\ry\nlast");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "5\ncafé\n0\n\n3\nx\ry\n4\nlast\n4\n"
    );
}

#[test]
fn french_saisir_reads_unicode_and_preserves_on_eof() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("french");
    temp.write(
        "main.e",
        r#"@lang fr;
#inclure<saisie.eh>
#inclure<texte.eh>
fonction principal() {
    definir TexteDynamique ligne = TexteCreer();
    si (non saisir(PointeurAdresse(ligne))) { returner 1; }
    afficher TexteLongueur(ligne);
    afficher ligne;
    si (saisir(PointeurAdresse(ligne))) { returner 2; }
    afficher TexteLongueur(ligne);
    afficher ligne;
    TexteLiberer(PointeurAdresse(ligne));
    returner 0;
}
"#,
    );
    let output = temp.run("Élève\n".as_bytes());
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "7\nÉlève\n7\nÉlève\n"
    );
}

#[test]
fn invalid_utf8_and_oversized_lines_are_discarded_and_recoverable() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("recovery");
    temp.write(
        "main.e",
        r#"@lang en;
#include<input.eh>
#include<string.eh>
function main() {
    define DynamicString line = StringCreate();
    if (not StringAppend(PointerAddress(line), "keep")) { return 1; }
    if (input(PointerAddress(line))) { return 2; }
    display StringLength(line);
    if (not input(PointerAddress(line))) { return 3; }
    display line;
    display StringLength(line);
    if (input(PointerAddress(line))) { return 4; }
    display StringLength(line);
    if (not input(PointerAddress(line))) { return 5; }
    display line;
    display StringLength(line);
    StringFree(PointerAddress(line));
    return 0;
}
"#,
    );
    let mut stdin = Vec::new();
    stdin.extend_from_slice(b"\xFF\nok\n");
    stdin.extend(std::iter::repeat_n(b'a', 1024 * 1024 + 1));
    stdin.extend_from_slice(b"\nnext\n");
    let output = temp.run(&stdin);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "4\nok\n2\n2\nnext\n4\n"
    );
}

#[test]
fn embedded_nul_is_content_and_empty_input_at_eof_is_false() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("nul");
    temp.write(
        "main.e",
        r#"@lang en;
#include<input.eh>
#include<string.eh>
function main() {
    define DynamicString line = StringCreate();
    if (not input(PointerAddress(line))) { return 1; }
    display StringLength(line);
    if (input(PointerAddress(line))) { return 2; }
    StringFree(PointerAddress(line));
    return 0;
}
"#,
    );
    let output = temp.run(b"A\0B\n");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "3\n");
}

#[test]
fn redirected_input_preserves_control_bytes_and_split_crlf() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("bytes");
    temp.write(
        "main.e",
        r#"@lang en;
#include<input.eh>
#include<string.eh>
function main() {
    define DynamicString line = StringCreate();
    if (not input(PointerAddress(line))) { return 1; }
    display StringLength(line);
    display line;
    if (not input(PointerAddress(line))) { return 2; }
    display StringLength(line);
    display line;
    if (input(PointerAddress(line))) { return 3; }
    StringFree(PointerAddress(line));
    return 0;
}
"#,
    );
    let output = temp.run(b"A\x1aB\r\nC\rD\n");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"3\nA\x1aB\n3\nC\rD\n");

    let split = TempDir::new("split");
    split.write(
        "main.e",
        r#"@lang en;
#include<input.eh>
#include<string.eh>
function main() {
    define DynamicString line = StringCreate();
    if (not input(PointerAddress(line))) { return 1; }
    display StringLength(line);
    if (not input(PointerAddress(line))) { return 2; }
    display StringLength(line);
    display line;
    StringFree(PointerAddress(line));
    return 0;
}
"#,
    );
    let mut stdin = vec![b'a'; 4095];
    stdin.extend_from_slice(b"\r\nnext\n");
    let output = split.run(&stdin);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "4095\n4\nnext\n");
}
