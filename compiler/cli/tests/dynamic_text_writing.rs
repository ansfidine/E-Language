//! DO022 dynamic-text writing integration tests.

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
            "ec-dynamic-writing-{label}-{}-{stamp}",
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
    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(self.path.join("main.e"))
            .current_dir(&self.path)
            .output()
            .expect("run ec")
    }
    fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.path.join(name)).expect("output file")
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
fn beginner_and_advanced_writes_use_exact_owned_bytes_without_mutation() {
    if !native_available() {
        eprintln!("skipping dynamic-text writing test: no C17 compiler");
        return;
    }
    let temp = TempDir::new("bytes");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function main() {
    define DynamicString report = StringCreate();
    if (not StringAppend(PointerAddress(report), "café\0ok")) { return 1; }
    if (not write("beginner.txt", report)) { return 2; }
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "advanced.txt", WriteMode) != FileSuccess) { return 3; }
    if (FileWrite(PointerAddress(file), report, PointerAddress(bytes)) != FileSuccess) { return 4; }
    if (bytes != 8) { return 5; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 6; }
    if (StringLength(report) != 8) { return 7; }
    if (not StringAppend(PointerAddress(report), "!")) { return 8; }
    if (not write("again.txt", report)) { return 9; }
    StringFree(PointerAddress(report));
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
    assert_eq!(temp.read("beginner.txt"), "café\0ok".as_bytes());
    assert_eq!(temp.read("advanced.txt"), "café\0ok".as_bytes());
    assert_eq!(temp.read("again.txt"), "café\0ok!".as_bytes());
}

#[test]
fn dynamic_source_evaluation_avoids_stale_storage_and_failures_preserve_source() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("order");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
#include<string.eh>
function string clearAndPath(Pointer<DynamicString> report) {
    StringClear(report);
    return "ordered.txt";
}
function main() {
    define DynamicString report = StringCreate();
    if (not StringAppend(PointerAddress(report), "old")) { return 1; }
    if (not write(clearAndPath(PointerAddress(report)), report)) { return 2; }
    if (StringLength(report) != 0) { return 3; }
    if (not StringAppend(PointerAddress(report), "new")) { return 4; }
    if (not write("after.txt", report)) { return 5; }
    if (write("/missing-directory/report.txt", report)) { return 6; }
    if (StringLength(report) != 3) { return 7; }
    define File file = FileInit();
    if (FileOpen(PointerAddress(file), "after.txt", ReadMode) != FileSuccess) { return 8; }
    define long bytes = 0;
    if (FileWrite(PointerAddress(file), report, PointerAddress(bytes)) != FileUnsupportedOperation) { return 9; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 10; }
    if (StringLength(report) != 3) { return 11; }
    StringFree(PointerAddress(report));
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
    assert!(temp.read("ordered.txt").is_empty());
    assert_eq!(temp.read("after.txt"), b"new");
}

#[test]
fn french_dynamic_text_writing_is_bilingual() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("french");
    temp.write(
        "main.e",
        r#"@lang fr;
#inclure<fichier.eh>
#inclure<texte.eh>
fonction principal() {
    definir TexteDynamique rapport = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(rapport), "Bonjour")) { returner 1; }
    si (non ecrire("rapport.txt", rapport)) { returner 2; }
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    si (FichierOuvrir(PointeurAdresse(fichier), "avance.txt", ModeEcriture) != FichierSucces) { returner 3; }
    si (FichierEcrire(PointeurAdresse(fichier), rapport, PointeurAdresse(octets)) != FichierSucces) { returner 4; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 5; }
    si (TexteLongueur(rapport) != 7) { returner 6; }
    TexteLiberer(PointeurAdresse(rapport));
    returner 0;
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
    assert_eq!(temp.read("rapport.txt"), b"Bonjour");
    assert_eq!(temp.read("avance.txt"), b"Bonjour");
}
