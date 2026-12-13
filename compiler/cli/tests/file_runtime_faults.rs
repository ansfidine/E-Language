//! DO019 deterministic file-runtime tests using internal fault hooks.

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
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = env::temp_dir().join(format!(
            "ec-file-faults-{label}-{}-{stamp}",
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
        .and_then(|n| n.to_str())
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
            .arg("/DEC_FILE_TEST_FAULTS=1")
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
            .arg("-ffp-contract=off")
            .arg("-O2")
            .arg("-DEC_FILE_TEST_FAULTS=1")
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
fn file_runtime_is_length_aware_partial_safe_and_failure_transactional() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("no C17 compiler");
        }
        eprintln!("skipping file runtime test: no C17 compiler");
        return;
    };
    let temp = TempDir::new("runtime");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<file.eh>\nfunction main() { return 0; }\n",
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
        r#"#define main ec_program_main
#include "program.c"
#undef main
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static ec_string text(const char *value) {
    return ec_make_string(value, strlen(value));
}
static ec_string bytes(const char *value, size_t length) {
    return ec_make_string(value, length);
}
static long file_size(const char *path) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) return -1;
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    fclose(file);
    return size;
}
static int file_equals(const char *path, const char *expected, size_t length);
static int file_equals_in(const char *directory, const char *name,
                          const char *expected, size_t length) {
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", directory, name);
    return file_equals(path, expected, length);
}
static long file_size_in(const char *directory, const char *name) {
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", directory, name);
    return file_size(path);
}
static int file_exists_in(const char *directory, const char *name) {
    return file_size_in(directory, name) >= 0;
}
static int file_equals(const char *path, const char *expected, size_t length) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) return 0;
    char buffer[256];
    size_t read = fread(buffer, 1, sizeof(buffer), file);
    fclose(file);
    return read == length && memcmp(buffer, expected, length) == 0;
}
static int write_path(const char *directory, const char *name, ec_string content) {
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", directory, name);
    return ec_file_write_text(text(path), content, "harness", 1);
}
int main(int argc, char **argv) {
    assert(argc == 2);
    const char *dir = argv[1];
    ec_file_test_reset();

    assert(write_path(dir, "basic.txt", text("Hello")));
    assert(file_equals_in(dir, "basic.txt", "Hello", 5));

    assert(write_path(dir, "basic.txt", text("World")));
    assert(file_equals_in(dir, "basic.txt", "World", 5));
    assert(write_path(dir, "empty.txt", text("")));
    assert(file_size_in(dir, "empty.txt") == 0);

    assert(write_path(dir, "utf8.txt", text("héllo 😀")));
    assert(file_size_in(dir, "utf8.txt") == (long)strlen("héllo 😀"));

    ec_file_test_reset();
    ec_file_test_set_write_chunk(2);
    assert(write_path(dir, "partial.txt", text("abcdef")));
    assert(file_equals_in(dir, "partial.txt", "abcdef", 6));

    ec_file_test_reset();
    ec_file_test_fail_write_after(3);
    assert(!write_path(dir, "failed.txt", text("abcdef")));
    assert(file_equals_in(dir, "failed.txt", "abc", 3));

    ec_file_test_reset();
    ec_file_test_zero_progress_next();
    assert(!write_path(dir, "zero.txt", text("abc")));

    ec_file_test_reset();
    ec_file_test_fail_close_next();
    assert(!write_path(dir, "close.txt", text("abc")));
    assert(file_equals_in(dir, "close.txt", "abc", 3));

    assert(write_path(dir, "existing.txt", text("keep")));
    ec_file_test_reset();
    ec_file_test_fail_open_next();
    assert(!write_path(dir, "existing.txt", text("changed")));
    assert(file_equals_in(dir, "existing.txt", "keep", 4));

    ec_file_test_reset();
    ec_file_test_fail_open_next();
    assert(!write_path(dir, "never.txt", text("abc")));
    assert(!file_exists_in(dir, "never.txt"));

    ec_file_test_reset();
    assert(write_path(dir, "retry.txt", text("retry")));
    assert(file_equals_in(dir, "retry.txt", "retry", 5));

    ec_file_test_reset();
    ec_file_test_fail_path_alloc_next();
    assert(!write_path(dir, "alloc-existing.txt", text("abc")));
    assert(!file_exists_in(dir, "alloc-existing.txt"));
    assert(write_path(dir, "alloc-existing.txt", text("keep")));
    ec_file_test_reset();
    ec_file_test_fail_path_alloc_next();
    assert(!write_path(dir, "alloc-existing.txt", text("changed")));
    assert(file_equals_in(dir, "alloc-existing.txt", "keep", 4));

    ec_file_test_reset();
    {
        char path[512];
        int base = snprintf(path, sizeof(path), "%s/nul", dir);
        path[base] = '/';
        path[base + 1] = 'a';
        path[base + 2] = 0;
        path[base + 3] = 'b';
        assert(!ec_file_write_text(bytes(path, (size_t)base + 4), text("x"), "h", 1));
        const char bad_utf8[] = { (char)0xFF, 0 };
        assert(!ec_file_write_text(bytes(bad_utf8, 1), text("x"), "h", 1));
    }
    return 0;
}
"#,
    )
    .expect("harness");

    let executable = temp.path.join("file-runtime");
    assert!(compile(&compiler, &harness, &executable));
    let output = Command::new(&executable)
        .arg(&temp.path)
        .output()
        .expect("run harness");
    assert!(
        output.status.success(),
        "status={}\nstderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}
