//! CLI integration tests for the `ec` binary.

use std::path::PathBuf;
use std::process::Command;

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn version_prints_package_version() {
    let output = ec().arg("--version").output().expect("run ec");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), format!("ec {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_exits_zero_and_mentions_usage() {
    let output = ec().arg("--help").output().expect("run ec");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage"));
}

#[test]
fn check_accepts_french_reference_example() {
    let file = repo_root().join("examples/fr/hello.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("[fr]"));
}

#[test]
fn check_accepts_english_reference_example() {
    let file = repo_root().join("examples/en/hello.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("[en]"));
}

#[test]
fn check_reports_missing_directive() {
    let file = repo_root().join("tests/lexer/fixtures/invalid/missing_directive.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-L0001"));
}

#[test]
fn check_missing_file_exits_two() {
    let output = ec()
        .arg("check")
        .arg("definitely-not-a-real-file.e")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn unknown_command_exits_two() {
    let output = ec().arg("frobnicate").output().expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn no_arguments_exits_two() {
    let output = ec().output().expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}
