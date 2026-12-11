//! Deterministic allocation-failure cleanup tests for the linked-list example.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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
            "ec-linked-list-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn compiler() -> Option<(String, bool)> {
    let value = env::var("EC_CC")
        .or_else(|_| env::var("CC"))
        .unwrap_or_else(|_| "cc".to_string());
    if value.trim().is_empty() {
        return None;
    }
    let name = Path::new(&value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&value)
        .to_ascii_lowercase();
    let msvc = name == "cl" || name == "cl.exe" || name.contains("clang-cl");
    let mut command = Command::new(&value);
    if msvc {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    match command.output() {
        Ok(output) => if msvc {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            text.to_ascii_lowercase().contains("microsoft")
        } else {
            output.status.success()
        }
        .then_some((value, msvc)),
        Err(_) => None,
    }
}

fn compile(compiler: &(String, bool), source: &Path, executable: &Path) -> bool {
    let (program, msvc) = compiler;
    let mut command = Command::new(program);
    if *msvc {
        command
            .arg("/nologo")
            .arg("/std:c17")
            .arg("/W4")
            .arg("/WX")
            .arg("/DEC_MEMORY_TEST_FAULTS=1")
            .arg(format!("/Fe:{}", executable.display()))
            .arg(source);
    } else {
        command
            .arg("-std=c17")
            .arg("-Wall")
            .arg("-Wextra")
            .arg("-Werror")
            .arg("-pedantic")
            .arg("-ffp-contract=off")
            .arg("-O1")
            .arg("-DEC_MEMORY_TEST_FAULTS=1")
            .arg("-o")
            .arg(executable)
            .arg(source);
    }
    match command.output() {
        Ok(output) => {
            if !output.status.success() {
                eprintln!(
                    "C compiler failed:\nstdout={}\nstderr={}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            output.status.success()
        }
        Err(error) => {
            eprintln!("cannot run C compiler: {error}");
            false
        }
    }
}

#[test]
fn linked_list_cleans_up_on_each_allocation_failure() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found");
        }
        eprintln!("skipping linked-list fault test: no C17 compiler found");
        return;
    };
    let temp = TempDir::new("faults");
    let source = repo_root().join("examples/en/linked_list.e");
    let program_c = temp.path.join("program.c");
    let translate = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&program_c)
        .output()
        .expect("translate");
    assert!(
        translate.status.success(),
        "translate failed: {}",
        String::from_utf8_lossy(&translate.stderr)
    );

    let harness = temp.path.join("harness.c");
    fs::write(
        &harness,
        r#"#define main ec_program_main
#include "program.c"
#undef main

#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    long failure = argc > 1 ? strtol(argv[1], NULL, 10) : 0;
    if (failure > 0) {
        ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_ALLOC, (size_t)failure);
    }
    int status = ec_program_main();
    printf("status=%d live=%zu\n", status, ec_memory_test_length());
    return 0;
}
"#,
    )
    .expect("write harness");
    let executable = temp.path.join(if cfg!(windows) {
        "harness.exe"
    } else {
        "harness"
    });
    assert!(
        compile(&compiler, &harness, &executable),
        "harness did not compile"
    );

    for failure in [1, 2, 3] {
        let output = Command::new(&executable)
            .arg(failure.to_string())
            .output()
            .expect("run harness");
        assert!(
            output.status.success(),
            "harness failed for allocation {failure}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.contains("status=1 live=0"),
            "failure at allocation {failure}: {stdout}"
        );
    }

    let success = Command::new(&executable)
        .arg("0")
        .output()
        .expect("run success harness");
    assert!(success.status.success());
    let stdout = String::from_utf8_lossy(&success.stdout);
    assert!(stdout.contains("10\n20\n30\n"), "{stdout}");
    assert!(stdout.contains("status=0 live=0"), "{stdout}");
}
