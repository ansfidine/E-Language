//! DO020 explicit native file-resource integration tests.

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
            "ec-file-resources-{label}-{}-{stamp}",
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

const ENGLISH_PROGRAM: &str = r#"@lang en;
#include<file.eh>

function FileStatus writeSegment(Pointer<File> file, string text, Pointer<long> bytes) {
    return FileWrite(file, text, bytes);
}

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long total = 0;
    define long size = 0;
    define boolean exists = false;

    if (FileOpen(PointerAddress(file), "advanced.txt", WriteMode) != FileSuccess) { return 1; }
    if (writeSegment(PointerAddress(file), "Bonjour", PointerAddress(bytes)) != FileSuccess) { return 2; }
    total = total + bytes;
    if (writeSegment(PointerAddress(file), " Easy C", PointerAddress(bytes)) != FileSuccess) { return 3; }
    total = total + bytes;
    if (total != 14) { return 4; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 5; }
    if (size != 14) { return 6; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 7; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 8; }
    if (FileExists("advanced.txt", PointerAddress(exists)) != FileSuccess) { return 9; }
    if (not exists) { return 10; }
    if (FileOpen(PointerAddress(file), "advanced.txt", AppendMode) != FileSuccess) { return 11; }
    if (writeSegment(PointerAddress(file), "!", PointerAddress(bytes)) != FileSuccess) { return 12; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 13; }
    if (FileOpen(PointerAddress(file), "advanced.txt", ReadMode) != FileSuccess) { return 14; }
    if (FileWrite(PointerAddress(file), "x", PointerAddress(bytes)) != FileUnsupportedOperation) { return 15; }
    if (bytes != 0) { return 16; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 17; }
    if (size != 15) { return 18; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 19; }
    display size;
    return 0;
}
"#;

const FRENCH_PROGRAM: &str = r#"@lang fr;
#inclure<fichier.eh>

fonction StatutFichier ecrireSegment(Pointeur<Fichier> fichier, texte contenu, Pointeur<long> octets) {
    returner FichierEcrire(fichier, contenu, octets);
}

fonction principal() {
    definir Fichier fichier = FichierInitialiser();
    definir long octets = 0;
    definir long total = 0;
    definir long taille = 0;
    definir booleen existe = faux;

    si (FichierOuvrir(PointeurAdresse(fichier), "avance.txt", ModeEcriture) != FichierSucces) { returner 1; }
    si (ecrireSegment(PointeurAdresse(fichier), "Bonjour", PointeurAdresse(octets)) != FichierSucces) { returner 2; }
    total = total + octets;
    si (ecrireSegment(PointeurAdresse(fichier), " Easy C", PointeurAdresse(octets)) != FichierSucces) { returner 3; }
    total = total + octets;
    si (total != 14) { returner 4; }
    si (FichierTaille(PointeurAdresse(fichier), PointeurAdresse(taille)) != FichierSucces) { returner 5; }
    si (taille != 14) { returner 6; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 7; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 8; }
    si (FichierExiste("avance.txt", PointeurAdresse(existe)) != FichierSucces) { returner 9; }
    si (non existe) { returner 10; }
    si (FichierOuvrir(PointeurAdresse(fichier), "avance.txt", ModeAjout) != FichierSucces) { returner 11; }
    si (ecrireSegment(PointeurAdresse(fichier), "!", PointeurAdresse(octets)) != FichierSucces) { returner 12; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 13; }
    si (FichierOuvrir(PointeurAdresse(fichier), "avance.txt", ModeLecture) != FichierSucces) { returner 14; }
    si (FichierEcrire(PointeurAdresse(fichier), "x", PointeurAdresse(octets)) != FichierOperationNonSupportee) { returner 15; }
    si (octets != 0) { returner 16; }
    si (FichierTaille(PointeurAdresse(fichier), PointeurAdresse(taille)) != FichierSucces) { returner 17; }
    si (taille != 15) { returner 18; }
    si (FichierFermer(PointeurAdresse(fichier)) != FichierSucces) { returner 19; }
    afficher taille;
    returner 0;
}
"#;

#[test]
fn english_and_french_advanced_resources_match_bytes() {
    if !native_available() {
        eprintln!("skipping advanced file-resource test: no C17 compiler");
        return;
    }
    for (label, source, file, expected) in [
        (
            "en",
            ENGLISH_PROGRAM,
            "advanced.txt",
            "Bonjour Easy C!".as_bytes(),
        ),
        (
            "fr",
            FRENCH_PROGRAM,
            "avance.txt",
            "Bonjour Easy C!".as_bytes(),
        ),
    ] {
        let temp = TempDir::new(label);
        temp.write("main.e", source);
        let output = temp.run("debug");
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}: {}",
            label,
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&output.stdout), "15\n");
        assert_eq!(fs::read(temp.path.join(file)).expect("output"), expected);
    }
}

#[test]
fn recoverable_statuses_and_output_initialization_are_explicit() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("statuses");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long bytes = 99;
    define boolean exists = true;
    if (FileOpen(PointerAddress(file), "missing.txt", ReadMode) != FileNotFound) { return 1; }
    if (FileOpen(PointerAddress(file), "missing-parent/file.txt", WriteMode) != FileNotFound) { return 2; }
    if (FileExists("missing.txt", PointerAddress(exists)) != FileSuccess) { return 3; }
    if (exists) { return 4; }
    if (FileOpen(PointerAddress(file), "", WriteMode) != FileInvalidPath) { return 5; }
    if (FileWrite(PointerAddress(file), "x", PointerAddress(bytes)) != FileUnsupportedOperation) { return 6; }
    if (bytes != 0) { return 7; }
    if (FileSize(PointerAddress(file), PointerAddress(bytes)) != FileUnsupportedOperation) { return 8; }
    if (bytes != 0) { return 9; }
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
}

#[test]
fn empty_files_utf8_paths_and_existing_content_are_preserved() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("utf8");
    temp.write("café 文件.txt", "old content");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long size = -1;
    if (FileOpen(PointerAddress(file), "café 文件.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 2; }
    if (FileOpen(PointerAddress(file), "café 文件.txt", ReadMode) != FileSuccess) { return 3; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 4; }
    if (size != 0) { return 5; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 6; }
    if (FileOpen(PointerAddress(file), "héllo 😀.txt", WriteMode) != FileSuccess) { return 7; }
    if (FileWrite(PointerAddress(file), "héllo 😀", PointerAddress(bytes)) != FileSuccess) { return 8; }
    if (bytes != 11) { return 9; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 10; }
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
    assert_eq!(fs::read(temp.path.join("café 文件.txt")).unwrap(), b"");
    assert_eq!(
        fs::read(temp.path.join("héllo 😀.txt")).unwrap(),
        "héllo 😀".as_bytes()
    );
}

#[test]
fn debug_leak_report_is_not_a_release_failure() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("leaks");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    if (FileOpen(PointerAddress(file), "leak.txt", WriteMode) != FileSuccess) { return 1; }
    return 0;
}
"#,
    );
    let debug = temp.run("debug");
    assert_eq!(debug.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&debug.stderr).contains("file resource(s) still open at exit"),
        "debug stderr: {}",
        String::from_utf8_lossy(&debug.stderr)
    );
    let release = temp.run("release");
    assert_eq!(release.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&release.stderr).is_empty(),
        "release stderr: {}",
        String::from_utf8_lossy(&release.stderr)
    );
}

#[cfg(unix)]
#[test]
fn unix_permission_failure_is_reported_not_misclassified_as_missing() {
    use std::os::unix::fs::PermissionsExt;

    if !native_available() {
        return;
    }
    let temp = TempDir::new("permissions");
    let directory = temp.path.join("readonly");
    fs::create_dir(&directory).unwrap();
    let mut permissions = fs::metadata(&directory).unwrap().permissions();
    permissions.set_mode(0o555);
    fs::set_permissions(&directory, permissions).unwrap();
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define FileStatus status = FileOpen(PointerAddress(file), "readonly/file.txt", WriteMode);
    if (status != FileAccessDenied) { return 1; }
    return 0;
}
"#,
    );
    let output = temp.run("debug");
    let mut permissions = fs::metadata(&directory).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&directory, permissions).unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn aliases_close_reopen_and_reject_stale_or_null_operations() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("aliases");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>

function FileStatus closeAlias(Pointer<File> file) {
    return FileClose(file);
}

function FileStatus nullProgress(Pointer<File> file, Pointer<long> bytes) {
    return FileWrite(file, "x", bytes);
}

function FileStatus reassignedNull(Pointer<File> file, Pointer<long> bytes) {
    bytes = null;
    return FileWrite(file, "x", bytes);
}

function main() {
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "alias.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileOpen(PointerAddress(file), "other.txt", WriteMode) != FileUnsupportedOperation) { return 2; }
    if (FileWrite(PointerAddress(file), "before", PointerAddress(bytes)) != FileSuccess) { return 3; }
    if (closeAlias(PointerAddress(file)) != FileSuccess) { return 4; }
    if (FileWrite(PointerAddress(file), "after", PointerAddress(bytes)) != FileUnsupportedOperation) { return 5; }
    if (FileSize(PointerAddress(file), PointerAddress(bytes)) != FileUnsupportedOperation) { return 6; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 7; }
    if (FileOpen(PointerAddress(file), "alias.txt", AppendMode) != FileSuccess) { return 8; }
    if (nullProgress(PointerAddress(file), null) != FileUnsupportedOperation) { return 9; }
    if (reassignedNull(PointerAddress(file), PointerAddress(bytes)) != FileUnsupportedOperation) { return 10; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 11; }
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
    assert_eq!(fs::read(temp.path.join("alias.txt")).unwrap(), b"before");
}

#[cfg(unix)]
#[test]
fn large_sparse_files_report_checked_64_bit_sizes() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("large");
    let large = temp.path.join("large.bin");
    let file = fs::File::create(&large).expect("create sparse file");
    if file.set_len(2_147_483_700).is_err() {
        eprintln!("skipping large sparse-file test: filesystem refuses sparse files");
        return;
    }
    drop(file);
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long size = 0;
    if (FileOpen(PointerAddress(file), "large.bin", ReadMode) != FileSuccess) { return 1; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) { return 2; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    if (size != 2147483700) { return 4; }
    display size;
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
    assert_eq!(String::from_utf8_lossy(&output.stdout), "2147483700\n");
}

#[test]
fn utf8_paths_explicit_line_endings_and_embedded_nul_content_are_exact() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("bytes");
    temp.write(
        "main.e",
        r#"@lang en;
#include<file.eh>
function main() {
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "مورد عربي.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileWrite(PointerAddress(file), "ligne\nligne\r\nfin", PointerAddress(bytes)) != FileSuccess) { return 2; }
    if (bytes != 16) { return 3; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 4; }
    if (FileOpen(PointerAddress(file), "nul-content.bin", WriteMode) != FileSuccess) { return 5; }
    if (FileWrite(PointerAddress(file), "a\0b", PointerAddress(bytes)) != FileSuccess) { return 6; }
    if (bytes != 3) { return 7; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 8; }
    if (FileOpen(PointerAddress(file), "bad\0path.txt", WriteMode) != FileInvalidPath) { return 9; }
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
        fs::read(temp.path.join("مورد عربي.txt")).unwrap(),
        b"ligne\nligne\r\nfin"
    );
    assert_eq!(
        fs::read(temp.path.join("nul-content.bin")).unwrap(),
        b"a\0b"
    );
}
