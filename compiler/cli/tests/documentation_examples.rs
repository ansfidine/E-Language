//! Executable documentation manifest verification.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

#[derive(Debug)]
struct Example {
    id: String,
    documentation: String,
    classification: String,
    mode: String,
    root: String,
    stdout: String,
    error: String,
    c17: String,
    profiles: Vec<String>,
}

fn parse_manifest() -> Vec<Example> {
    let text = fs::read_to_string(repo_root().join("tests/documentation/examples.tsv"))
        .expect("read documentation manifest");
    let mut examples = Vec::new();
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 9, "manifest fields: {line}");
        examples.push(Example {
            id: fields[0].to_string(),
            documentation: fields[1].to_string(),
            classification: fields[2].to_string(),
            mode: fields[3].to_string(),
            root: fields[4].to_string(),
            stdout: fields[5].replace("\\n", "\n"),
            error: fields[6].to_string(),
            c17: fields[7].to_string(),
            profiles: if fields[8].is_empty() {
                Vec::new()
            } else {
                fields[8].split(',').map(str::to_string).collect()
            },
        });
    }
    assert!(!examples.is_empty());
    examples
}

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn run_example(example: &Example, profile: &str) -> Output {
    ec().arg("run")
        .arg(repo_root().join(&example.root))
        .arg(format!("--{profile}"))
        .output()
        .unwrap_or_else(|error| panic!("{} run {profile}: {error}", example.id))
}

#[test]
fn documented_complete_examples_execute_and_match_output() {
    let examples = parse_manifest();
    for example in &examples {
        assert!(
            repo_root().join(&example.documentation).exists(),
            "{} documentation path is missing",
            example.id
        );
        assert!(
            !example.c17.is_empty(),
            "{} C17 relationship missing",
            example.id
        );
        assert!(matches!(example.mode.as_str(), "fr" | "en"));
        assert!(
            matches!(
                example.classification.as_str(),
                "runnable" | "multi-file" | "compile-only" | "diagnostic"
            ),
            "{} unknown classification",
            example.id
        );
        if example.classification == "runnable" || example.classification == "multi-file" {
            for profile in &example.profiles {
                let output = run_example(example, profile);
                assert!(
                    output.status.success(),
                    "{} ({profile}) failed:\n{}",
                    example.id,
                    String::from_utf8_lossy(&output.stderr)
                );
                let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
                assert_eq!(stdout, example.stdout, "{} ({profile}) output", example.id);
                assert!(
                    output.stderr.is_empty(),
                    "{} ({profile}) stderr: {}",
                    example.id,
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        } else if example.classification == "compile-only" {
            let output = ec()
                .arg("check")
                .arg(repo_root().join(&example.root))
                .output()
                .expect("check documentation example");
            assert!(
                output.status.success(),
                "{} compile-only failed",
                example.id
            );
        } else {
            let output = ec()
                .arg("check")
                .arg(repo_root().join(&example.root))
                .output()
                .expect("check diagnostic example");
            assert!(
                !output.status.success(),
                "{} diagnostic succeeded",
                example.id
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(&example.error),
                "{} expected {}",
                example.id,
                example.error
            );
        }
    }
}
