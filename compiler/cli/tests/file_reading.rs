//! DO022 bilingual file-reading integration tests.

use std::env;
use std::fs;
use std::io::{Seek, SeekFrom, Write};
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
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = env::temp_dir().join(format!(
            "ec-file-reading-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, contents.as_ref()).expect("fixture");
        path
    }
    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(self.path.join("main.e"))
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
        .and_then(|n| n.to_str())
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
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[test]
fn beginner_read_replaces_destination_and_preserves_on_failure() {
    if !native_available() {
        eprintln!("skipping file-reading test: no C17 compiler");
        return;
    }
    let temp = TempDir::new("beginner");
    temp.write("data.txt", "café 中文 😀\n".as_bytes());
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define DynamicString content = StringCreate();
    if (not StringAppend(PointerAddress(content), "old")) { return 1; }
    if (not read("data.txt", PointerAddress(content))) { return 2; }
    display content;
    display StringLength(content);
    if (not read("missing.txt", PointerAddress(content))) { display "missing"; }
    if (not read("data.txt", PointerAddress(content))) { return 3; }
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "café 中文 😀\n\n18\nmissing\n"
    );

    let french = TempDir::new("beginner-fr");
    french.write("donnees.txt", "Bonjour\n".as_bytes());
    french.write(
        "main.e",
        r#"@lang fr;
#inclure<fichier.eh>
#inclure<texte.eh>
fonction principal() {
    definir TexteDynamique contenu = TexteCreer();
    si (non lire("donnees.txt", PointeurAdresse(contenu))) { returner 1; }
    afficher contenu;
    afficher TexteLongueur(contenu);
    TexteLiberer(PointeurAdresse(contenu));
    returner 0;
}
"#,
    );
    let output = french.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Bonjour\n\n8\n");
}

#[test]
fn advanced_read_handles_eof_zero_requests_and_bounded_chunks() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("advanced");
    temp.write("data.txt", "abcdef".as_bytes());
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define File file = FileInit();
    define DynamicString content = StringCreate();
    define long bytes = 0;
    define boolean end = false;
    if (FileOpen(PointerAddress(file), "data.txt", ReadMode) != FileSuccess) { return 1; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 0, PointerAddress(bytes)) != FileSuccess or bytes != 0) { return 2; }
    if (FileEnd(PointerAddress(file), PointerAddress(end)) != FileSuccess or end) { return 3; }
    while (not end) {
        if (FileRead(PointerAddress(file), PointerAddress(content), 2, PointerAddress(bytes)) != FileSuccess) { return 4; }
        if (FileEnd(PointerAddress(file), PointerAddress(end)) != FileSuccess) { return 5; }
        if (bytes == 0 and not end) { return 6; }
    }
    display content;
    display StringLength(content);
    if (FileRead(PointerAddress(file), PointerAddress(content), 2, PointerAddress(bytes)) != FileSuccess or bytes != 0) { return 7; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 8; }
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "abcdef\n6\n");
}

#[test]
fn invalid_utf8_truncated_and_wrong_mode_are_recoverable() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("invalid");
    temp.write("invalid.bin", [0x41, 0xFF, 0x42]);
    temp.write("truncated.bin", [0xE4, 0xBD]);
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define DynamicString content = StringCreate();
    define File file = FileInit();
    define long bytes = 0;
    define boolean end = false;
    if (not StringAppend(PointerAddress(content), "keep")) { return 1; }
    if (read("invalid.bin", PointerAddress(content))) { return 2; }
    display StringLength(content);
    if (not StringAppend(PointerAddress(content), "!")) { return 3; }
    if (read("truncated.bin", PointerAddress(content))) { return 4; }
    display StringLength(content);
    if (FileOpen(PointerAddress(file), "invalid.bin", ReadMode) != FileSuccess) { return 5; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 4096, PointerAddress(bytes)) != FileInvalidEncoding) { return 6; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 4096, PointerAddress(bytes)) != FileInvalidEncoding) { return 7; }
    if (FileEnd(PointerAddress(file), PointerAddress(end)) != FileInvalidEncoding) { return 8; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 9; }
    if (FileOpen(PointerAddress(file), "invalid.bin", WriteMode) != FileSuccess) { return 10; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 4096, PointerAddress(bytes)) != FileUnsupportedOperation) { return 11; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 12; }
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "4\n5\n");
}

#[test]
fn unicode_paths_embedded_nul_and_large_files_are_exact() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("bytes");
    let mut large = Vec::new();
    for _ in 0..1000 {
        large.extend_from_slice(b"0123456789");
    }
    temp.write("café 文件.txt", b"A\0B\n");
    temp.write("large.txt", &large);
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define DynamicString content = StringCreate();
    if (not read("café 文件.txt", PointerAddress(content))) { return 1; }
    display StringLength(content);
    StringClear(PointerAddress(content));
    if (not read("large.txt", PointerAddress(content))) { return 2; }
    display StringLength(content);
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "4\n10000\n");
}

#[test]
fn too_small_delivery_limits_preserve_destination_and_pending_scalars() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("too-small");
    temp.write("two.bin", "é".as_bytes());
    temp.write("four.bin", "😀".as_bytes());
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define File file = FileInit();
    define DynamicString content = StringCreate();
    define long bytes = 0;
    define boolean end = false;
    if (not StringAppend(PointerAddress(content), "keep")) { return 1; }
    if (FileOpen(PointerAddress(file), "two.bin", ReadMode) != FileSuccess) { return 2; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 1, PointerAddress(bytes)) != FileRequestTooSmall) { return 3; }
    if (StringLength(content) != 4 or bytes != 0) { return 4; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 2, PointerAddress(bytes)) != FileSuccess or bytes != 2) { return 5; }
    if (FileEnd(PointerAddress(file), PointerAddress(end)) != FileSuccess) { return 6; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 7; }
    if (FileOpen(PointerAddress(file), "four.bin", ReadMode) != FileSuccess) { return 8; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 1, PointerAddress(bytes)) != FileRequestTooSmall) { return 9; }
    if (FileRead(PointerAddress(file), PointerAddress(content), 4, PointerAddress(bytes)) != FileSuccess or bytes != 4) { return 10; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 11; }
    display StringLength(content);
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "10\n");
}

fn sparse_file(path: &Path, length: u64, tail: &[u8]) {
    let mut file = fs::File::create(path).expect("sparse file");
    file.set_len(length).expect("set length");
    if !tail.is_empty() {
        file.seek(SeekFrom::Start(length - tail.len() as u64))
            .expect("seek tail");
        file.write_all(tail).expect("write tail");
    }
}

#[test]
fn beginner_limit_is_enforced_at_exact_and_over_limit_boundaries() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("limit");
    let limit: u64 = 64 * 1024 * 1024;
    temp.write("zero.bin", []);
    temp.write("one.bin", b"a");
    sparse_file(&temp.path.join("minus.bin"), limit - 1, &[]);
    sparse_file(&temp.path.join("exact.bin"), limit, &[]);
    sparse_file(&temp.path.join("exact-multi.bin"), limit, "é".as_bytes());
    sparse_file(&temp.path.join("over.bin"), limit + 1, &[]);
    sparse_file(&temp.path.join("over-multi.bin"), limit + 1, "é".as_bytes());
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define DynamicString content = StringCreate();
    if (not read("zero.bin", PointerAddress(content))) { return 1; }
    if (StringLength(content) != 0) { return 2; }
    if (not read("one.bin", PointerAddress(content))) { return 3; }
    if (StringLength(content) != 1) { return 4; }
    if (not read("minus.bin", PointerAddress(content))) { return 5; }
    if (StringLength(content) != 67108863) { return 6; }
    if (not read("exact.bin", PointerAddress(content))) { return 7; }
    if (StringLength(content) != 67108864) { return 8; }
    if (not read("exact-multi.bin", PointerAddress(content))) { return 9; }
    if (StringLength(content) != 67108864) { return 10; }
    if (read("over.bin", PointerAddress(content))) { return 11; }
    if (StringLength(content) != 67108864) { return 12; }
    if (read("over-multi.bin", PointerAddress(content))) { return 13; }
    if (StringLength(content) != 67108864) { return 14; }
    StringFree(PointerAddress(content));
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
