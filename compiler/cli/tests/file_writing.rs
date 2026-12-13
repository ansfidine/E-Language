//! DO019 bilingual path-based file writing tests.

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
            "ec-file-writing-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(&path, contents).expect("source");
        path
    }
    fn run(&self, root: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(root)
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
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[test]
fn french_and_english_file_writing_programs_match_bytes() {
    if !native_available() {
        eprintln!("skipping file-writing test: no C17 compiler");
        return;
    }
    let french = TempDir::new("fr");
    let french_source = "@lang fr;\n#inclure<fichier.eh>\n\nfonction principal() {\n    definir texte contenu = \"Bonjour le monde !\\n\";\n    si (non ecrire(\"rapport.txt\", contenu)) {\n        afficher \"Erreur d'ecriture.\";\n        returner 1;\n    }\n    afficher \"Fichier enregistre.\";\n    returner 0;\n}\n";
    french.write("main.e", french_source);
    let output = french.run("main.e");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Fichier enregistre.\n"
    );
    assert_eq!(
        fs::read(french.path.join("rapport.txt")).unwrap(),
        "Bonjour le monde !\n".as_bytes()
    );

    let english = TempDir::new("en");
    let english_source = "@lang en;\n#include<file.eh>\n\nfunction main() {\n    define string content = \"Hello, World!\\n\";\n    if (not write(\"report.txt\", content)) {\n        display \"Unable to write the file.\";\n        return 1;\n    }\n    display \"File saved.\";\n    return 0;\n}\n";
    english.write("main.e", english_source);
    let output = english.run("main.e");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "File saved.\n");
    assert_eq!(
        fs::read(english.path.join("report.txt")).unwrap(),
        "Hello, World!\n".as_bytes()
    );
}

#[test]
fn file_writing_truncates_empty_content_and_never_adds_a_newline() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("truncate");
    fs::write(temp.path.join("empty.txt"), "old").unwrap();
    fs::write(temp.path.join("exact.txt"), "old").unwrap();
    let source = "@lang en;\n#include<file.eh>\nfunction main() {\n if (not write(\"empty.txt\", \"\")) { return 1; }\n if (not write(\"exact.txt\", \"abc\")) { return 2; }\n return 0;\n}\n";
    temp.write("main.e", source);
    let output = temp.run("main.e");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(temp.path.join("empty.txt")).unwrap(), b"");
    assert_eq!(fs::read(temp.path.join("exact.txt")).unwrap(), b"abc");
}

#[test]
fn file_writing_preserves_utf8_paths_and_content() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("utf8");
    let source = "@lang en;\n#include<file.eh>\nfunction main() {\n if (not write(\"café 文件.txt\", \"héllo 😀\")) { return 1; }\n return 0;\n}\n";
    temp.write("main.e", source);
    let output = temp.run("main.e");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read(temp.path.join("café 文件.txt")).unwrap(),
        "héllo 😀".as_bytes()
    );
}

#[test]
fn file_writing_failures_are_recoverable_and_isolated() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("failures");
    let source = "@lang en;\n#include<file.eh>\nfunction main() {\n if (write(\"missing/child.txt\", \"x\")) { return 1; }\n display \"failed\";\n return 0;\n}\n";
    temp.write("main.e", source);
    let output = temp.run("main.e");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "failed\n");
    assert!(!temp.path.join("missing/child.txt").exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let directory = temp.path.join("readonly");
        fs::create_dir(&directory).unwrap();
        let mut permissions = fs::metadata(&directory).unwrap().permissions();
        permissions.set_mode(0o555);
        fs::set_permissions(&directory, permissions).unwrap();
        let source = "@lang en;\n#include<file.eh>\nfunction main() {\n if (write(\"readonly/file.txt\", \"x\")) { return 1; }\n return 0;\n}\n";
        temp.write("main.e", source);
        let output = temp.run("main.e");
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!directory.join("file.txt").exists());
        let mut permissions = fs::metadata(&directory).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&directory, permissions).unwrap();
    }
}

#[test]
fn file_writing_uses_application_working_directory_and_debug_release_parity() {
    if !native_available() {
        return;
    }
    let temp = TempDir::new("profiles");
    let absolute = temp.path.join("absolute.txt");
    let absolute_text = absolute.display().to_string().replace('\\', "/");
    let source = format!(
        "@lang en;\n#include<file.eh>\nfunction main() {{\n if (not write(\"relative.txt\", \"relative\")) {{ return 1; }}\n define string absolute = \"{absolute_text}\";\n if (not write(absolute, \"absolute\")) {{ return 2; }}\n return 0;\n}}\n"
    );
    temp.write("main.e", &source);
    let _ = fs::remove_file(&absolute);
    for profile in ["--debug", "--release"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg("main.e")
            .arg(profile)
            .current_dir(&temp.path)
            .output()
            .expect("run profile");
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read(temp.path.join("relative.txt")).unwrap(),
            b"relative"
        );
        assert_eq!(fs::read(&absolute).unwrap(), b"absolute");
    }
    let _ = fs::remove_file(absolute);
}
