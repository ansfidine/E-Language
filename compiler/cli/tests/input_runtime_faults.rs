//! DO022 deterministic standard-input runtime fault tests.

use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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
            "ec-input-faults-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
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
            format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .to_ascii_lowercase()
            .contains("microsoft")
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
            .arg("/DEC_INPUT_TEST_FAULTS=1")
            .arg("/D_CRT_SECURE_NO_WARNINGS=1")
            .arg(format!("/Fe:{}", executable.display()))
            .arg(source);
    } else {
        command
            .arg("-std=c17")
            .arg("-Wall")
            .arg("-Wextra")
            .arg("-Werror")
            .arg("-pedantic")
            .arg("-O2")
            .arg("-DEC_INPUT_TEST_FAULTS=1")
            .arg("-o")
            .arg(executable)
            .arg(source);
    }
    match command.output() {
        Ok(output) => {
            if !output.status.success() {
                eprintln!("{}", String::from_utf8_lossy(&output.stderr));
            }
            output.status.success()
        }
        Err(_) => false,
    }
}

#[test]
fn input_runtime_preserves_destinations_and_recovers_after_faults() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("no C17 compiler");
        }
        eprintln!("skipping input runtime test: no C17 compiler");
        return;
    };
    let temp = TempDir::new("runtime");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { return 0; }\n",
    )
    .unwrap();
    let translate = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("translate")
        .arg(&program_e)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&program_c)
        .output()
        .expect("translate");
    assert!(
        translate.status.success(),
        "{}",
        String::from_utf8_lossy(&translate.stderr)
    );

    let harness = temp.path.join("harness.c");
    fs::write(
        &harness,
        r#"#define _POSIX_C_SOURCE 200809L
#define main ec_program_main
#include "program.c"
#undef main
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void expect_text(ec_dynamic_string *value, const char *text,
                        size_t length) {
    assert(value->length == (int64_t)length);
    if (length > 0) {
        assert(memcmp(value->storage, text, length) == 0);
    }
}

int main(void) {
    ec_dynamic_string value = ec_string_create();
    assert(ec_string_append(&value, ec_make_string("keep", 4), "h", 1));
    ec_input_test_reset();

    ec_input_test_fail_line_alloc_next();
    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "keep", 4);

    assert(ec_input_line(&value, "h", 1));
    expect_text(&value, "b", 1);
    assert(ec_string_append(&value, ec_make_string("!", 1), "h", 1));

    ec_input_test_fail_staging_alloc_next();
    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "b!", 2);

    assert(ec_input_line(&value, "h", 1));
    expect_text(&value, "d", 1);

    ec_input_test_fail_native_next();
    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "d", 1);

    assert(ec_input_line(&value, "h", 1));
    expect_text(&value, "e", 1);

    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "e", 1);

    assert(ec_input_line(&value, "h", 1));
    expect_text(&value, "ok", 2);

    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "ok", 2);

    assert(ec_input_line(&value, "h", 1));
    expect_text(&value, "next", 4);

    assert(!ec_input_line(&value, "h", 1));
    expect_text(&value, "next", 4);

    ec_string_free(&value, "h", 1);
    ec_input_test_reset();
    puts("ok");
    return 0;
}
"#,
    )
    .unwrap();
    let executable = temp
        .path
        .join(if compiler.1 { "harness.exe" } else { "harness" });
    if !compile(&compiler, &harness, &executable) {
        panic!("failed to compile input runtime harness");
    }

    let mut stdin = Vec::new();
    stdin.extend_from_slice(b"a\nb\nc\nd\ne\n\xFF\nok\n");
    stdin.extend(std::iter::repeat_n(b'a', 1024 * 1024 + 1));
    stdin.extend_from_slice(b"\nnext\n");
    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn harness");
    let write_result = child.stdin.take().expect("stdin").write_all(&stdin);
    let output = child.wait_with_output().expect("run harness");
    if write_result.is_err() {
        eprintln!(
            "harness closed stdin early: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        "ok\n"
    );
}
