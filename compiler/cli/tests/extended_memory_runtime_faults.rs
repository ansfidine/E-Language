//! DO017 Phase D deterministic extended-memory runtime tests.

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
            "ec-extended-memory-{label}-{}-{stamp}",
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

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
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
            .arg("-O2")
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
fn extended_memory_operations_are_typed_and_transactional() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found");
        }
        eprintln!("skipping extended-memory test: no C17 compiler found");
        return;
    };
    let temp = TempDir::new("typed");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<memory.eh>\nfunction main() { return 0; }\n",
    )
    .expect("write E source");
    let translate = ec()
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
        "translate failed: {}",
        String::from_utf8_lossy(&translate.stderr)
    );

    let harness = temp.path.join("harness.c");
    fs::write(
        &harness,
        r#"#define main ec_program_main
#include "program.c"
#undef main

#include <assert.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static const uint64_t INT_TAG = UINT64_C(60);
static const uint64_t FLOAT_TAG = UINT64_C(61);

static void *allocate(int64_t count, size_t size, size_t align, uint64_t tag) {
    return ec_memory_allocate(count, size, align, tag, "test", "f", 1);
}

static int32_t *integers(int64_t count) {
    return (int32_t *)allocate(count, 4, 4, INT_TAG);
}

int main(int argc, char **argv) {
    if (argc > 1) {
        if (strcmp(argv[1], "overlap") == 0) {
            int32_t *values = integers(4);
            assert(values != NULL);
            ec_memory_copy(values, 1, values, 0, 3, 4, 4, INT_TAG, "f", 1);
            return 2;
        }
        if (strcmp(argv[1], "range") == 0) {
            int32_t *values = integers(2);
            assert(values != NULL);
            int32_t fill = 7;
            ec_memory_fill(values, 1, 2, &fill, 4, 4, INT_TAG, "f", 1);
            return 2;
        }
        if (strcmp(argv[1], "size") == 0) {
            int32_t *values = integers(2);
            assert(values != NULL);
            (void)ec_memory_size((void *)(values + 1), INT_TAG, "f", 1);
            return 2;
        }
        if (strcmp(argv[1], "mismatch") == 0) {
            int32_t *values = integers(2);
            assert(values != NULL);
            float other = 1.5f;
            ec_memory_fill(values, 0, 1, &other, 4, 4, FLOAT_TAG, "f", 1);
            return 2;
        }
        return 3;
    }

    int32_t *source = integers(4);
    int32_t *destination = integers(4);
    assert(source != NULL && destination != NULL);

    int32_t fill = 5;
    ec_memory_fill(source, 0, 4, &fill, 4, 4, INT_TAG, "f", 1);
    source[1] = 10;
    assert(ec_memory_size(source, INT_TAG, "f", 1) == 16);

    ec_memory_copy(destination, 0, source, 0, 4, 4, 4, INT_TAG, "f", 1);
    ec_memory_move(destination, 1, destination, 0, 3, 4, 4, INT_TAG, "f", 1);
    assert(destination[0] == 5);
    assert(destination[1] == 5);
    assert(destination[2] == 10);
    assert(destination[3] == 5);

    /* Backward overlap and identical-range moves are allowed. */
    ec_memory_move(destination, 0, destination, 1, 3, 4, 4, INT_TAG, "f", 1);
    assert(destination[0] == 5);
    assert(destination[1] == 10);
    assert(destination[2] == 5);
    assert(destination[3] == 5);
    ec_memory_move(destination, 0, destination, 0, 4, 4, 4, INT_TAG, "f", 1);
    assert(destination[0] == 5);
    assert(destination[1] == 10);

    /* Non-overlapping copy inside one allocation. */
    ec_memory_copy(destination, 2, destination, 0, 2, 4, 4, INT_TAG, "f", 1);
    assert(destination[2] == 5);
    assert(destination[3] == 10);

    /* Zero-count copy validates the ranges but performs no modification. */
    ec_memory_copy(destination, 2, source, 0, 0, 4, 4, INT_TAG, "f", 1);
    assert(destination[2] == 5);

    source = (int32_t *)ec_memory_reallocate(source, 6, 4, 4, INT_TAG,
                                             "integer", "f", 1);
    assert(source != NULL);
    assert(ec_memory_size(source, INT_TAG, "f", 1) == 24);

    float *decimals = (float *)allocate(2, 4, 4, FLOAT_TAG);
    assert(decimals != NULL);
    float decimal_fill = 1.5f;
    ec_memory_fill(decimals, 0, 2, &decimal_fill, 4, 4, FLOAT_TAG, "f", 1);
    assert(decimals[0] == 1.5f && decimals[1] == 1.5f);

    bool *flags = (bool *)allocate(2, 1, 1, UINT64_C(62));
    assert(flags != NULL);
    bool flag_fill = true;
    ec_memory_fill(flags, 0, 2, &flag_fill, 1, 1, UINT64_C(62), "f", 1);
    assert(flags[1]);

    uint32_t *characters = (uint32_t *)allocate(2, 4, 4, UINT64_C(63));
    assert(characters != NULL);
    uint32_t character_fill = (uint32_t)'A';
    ec_memory_fill(characters, 0, 2, &character_fill, 4, 4, UINT64_C(63), "f", 1);
    assert(characters[1] == (uint32_t)'A');

    ec_memory_free(destination, INT_TAG, "f", 1);
    ec_memory_free(source, INT_TAG, "f", 1);
    ec_memory_free(decimals, FLOAT_TAG, "f", 1);
    ec_memory_free(flags, UINT64_C(62), "f", 1);
    ec_memory_free(characters, UINT64_C(63), "f", 1);
    assert(ec_memory_test_length() == 0);
    return 0;
}
"#,
    )
    .expect("write extended-memory harness");
    let executable = temp.path.join("extended-memory");
    assert!(
        compile(&compiler, &harness, &executable),
        "extended-memory harness must compile"
    );

    let success = Command::new(&executable)
        .output()
        .expect("run extended-memory harness");
    assert!(
        success.status.success(),
        "success path failed: {}\nstderr={}",
        success.status,
        String::from_utf8_lossy(&success.stderr)
    );

    for (mode, code) in [
        ("overlap", "E-R0024"),
        ("range", "E-R0023"),
        ("size", "E-R0021"),
        ("mismatch", "E-R0025"),
    ] {
        let output = Command::new(&executable)
            .arg(mode)
            .output()
            .expect("run error path");
        assert_eq!(output.status.code(), Some(1), "{mode}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(code),
            "{mode}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
