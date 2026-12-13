//! DO021 deterministic dynamic-string runtime tests.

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
            "ec-string-faults-{label}-{}-{stamp}",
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
            .arg("/DEC_STRING_TEST_FAULTS=1")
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
            .arg("-DEC_STRING_TEST_FAULTS=1")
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
fn string_runtime_is_checked_owned_and_failure_atomic() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("no C17 compiler");
        }
        eprintln!("skipping string runtime test: no C17 compiler");
        return;
    };
    let temp = TempDir::new("runtime");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<string.eh>\nfunction main() { return 0; }\n",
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

static ec_string text(const char *value) {
    return ec_make_string(value, strlen(value));
}
static ec_string bytes(const char *value, size_t length) {
    return ec_make_string(value, length);
}
static void reset(ec_dynamic_string *value) {
    *value = ec_string_create();
}
int main(int argc, char **argv) {
    assert(argc == 2 || argc == 3);
    const char *mode = argc == 3 ? argv[2] : NULL;
    ec_string_test_reset();
    if (mode != NULL) {
        ec_dynamic_string fatal = ec_string_create();
        if (strcmp(mode, "magic") == 0) {
            fatal.magic = 0;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "length") == 0) {
            fatal.length = 5;
            fatal.capacity = 2;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "registry") == 0) {
            fatal.allocation_identity = 999;
            fatal.capacity = 1;
            fatal.storage = (char *)"x";
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "zero-capacity-storage") == 0) {
            fatal.storage = (char *)"x";
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "null") == 0) {
            (void)ec_string_length(NULL, "h", 1);
            return 0;
        }
        if (strcmp(mode, "stale") == 0) {
            ec_dynamic_string stale;
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            stale = fatal;
            ec_string_free(&fatal, "h", 1);
            (void)ec_string_length(&stale, "h", 1);
            return 0;
        }
        if (strcmp(mode, "duplicate-owner") == 0) {
            ec_dynamic_string duplicate;
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            duplicate = fatal;
            (void)ec_string_append(&duplicate, text("x"), "h", 1);
            return 0;
        }
        return 2;
    }

    ec_dynamic_string a;
    ec_dynamic_string b;
    reset(&a);
    reset(&b);
    assert(a.magic == EC_STRING_MAGIC);
    assert(a.length == 0 && a.capacity == 0 && a.storage == NULL);
    assert(ec_string_length(&a, "h", 1) == 0);
    assert(ec_string_capacity(&a, "h", 1) == 0);
    assert(ec_string_append(&a, text(""), "h", 1));
    assert(ec_string_test_active_count() == 0);

    assert(ec_string_append(&a, text("Bonjour"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 7);
    assert(ec_string_capacity(&a, "h", 1) >= 7);
    assert(ec_string_test_active_count() == 1);
    uint64_t first_identity = a.allocation_identity;
    assert(first_identity != 0);

    assert(ec_string_append(&a, text(" Easy C"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 14);
    assert(ec_string_compare(&a, &a, "h", 1) == 0);

    assert(ec_string_reserve(&a, 100, "h", 1));
    assert(ec_string_capacity(&a, "h", 1) >= 100);
    assert(ec_string_length(&a, "h", 1) == 14);
    ec_string_clear(&a, "h", 1);
    assert(ec_string_length(&a, "h", 1) == 0);
    assert(ec_string_capacity(&a, "h", 1) >= 100);
    assert(ec_string_append(&a, text("Easy C"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 6);

    reset(&b);
    assert(ec_string_append(&b, text("Bonjour"), "h", 1));
    assert(ec_string_append(&b, text("x"), "h", 1));
    assert(ec_string_compare(&a, &b, "h", 1) == 1);
    assert(ec_string_compare(&b, &a, "h", 1) == -1);

    ec_string_free(&a, "h", 1);
    assert(ec_string_test_active_count() == 1);
    assert(ec_string_length(&a, "h", 1) == 0);
    assert(ec_string_capacity(&a, "h", 1) == 0);
    ec_string_free(&a, "h", 1);
    assert(ec_string_append(&a, text("again"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 5);
    ec_string_free(&a, "h", 1);
    ec_string_free(&b, "h", 1);
    assert(ec_string_test_active_count() == 0);

    reset(&a);
    assert(ec_string_append(&a, text("abc"), "h", 1));
    int64_t old_length = ec_string_length(&a, "h", 1);
    int64_t old_capacity = ec_string_capacity(&a, "h", 1);
    uint64_t old_identity = a.allocation_identity;
    ec_string_test_reset();
    ec_string_test_fail_realloc_next();
    assert(!ec_string_append(&a, text("def"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == old_length);
    assert(ec_string_capacity(&a, "h", 1) == old_capacity);
    assert(a.allocation_identity == old_identity);
    assert(memcmp(a.storage, "abc", 3) == 0);
    assert(ec_string_append(&a, text("def"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 6);

    ec_string_test_reset();
    ec_string_test_fail_realloc_next();
    assert(!ec_string_append(&a, text("ghi"), "h", 1));
    assert(ec_string_length(&a, "h", 1) == 6);
    assert(memcmp(a.storage, "abcdef", 6) == 0);
    assert(ec_string_append(&a, text("ghi"), "h", 1));

    reset(&b);
    ec_string_test_reset();
    ec_string_test_fail_alloc_next();
    assert(!ec_string_append(&b, text("x"), "h", 1));
    assert(ec_string_length(&b, "h", 1) == 0);
    assert(ec_string_capacity(&b, "h", 1) == 0);
    ec_string_test_reset();
    ec_string_test_fail_registry_next();
    assert(!ec_string_append(&b, text("x"), "h", 1));
    assert(ec_string_length(&b, "h", 1) == 0);
    assert(ec_string_capacity(&b, "h", 1) == 0);

    ec_string_test_reset();
    ec_string_test_capacity_overflow_next();
    assert(!ec_string_reserve(&a, 1000000, "h", 1));
    assert(ec_string_length(&a, "h", 1) == 9);

    reset(&b);
    assert(!ec_string_append(&b, bytes("\xFF", 1), "h", 1));
    assert(ec_string_length(&b, "h", 1) == 0);
    assert(ec_string_capacity(&b, "h", 1) == 0);

    {
        const char logical[] = { 'a', 0, 'b' };
        assert(ec_string_append(&a, bytes(logical, 3), "h", 1));
        assert(ec_string_length(&a, "h", 1) == 12);
        assert(ec_string_compare(&a, &a, "h", 1) == 0);
        assert(ec_string_append(&b, bytes(logical, 3), "h", 1));
        assert(ec_string_compare(&b, &b, "h", 1) == 0);
    }

    ec_string_free(&a, "h", 1);
    ec_string_free(&b, "h", 1);
    assert(ec_string_test_active_count() == 0);

    return 0;
}
"#,
    )
    .expect("harness");

    let executable = temp.path.join("string-runtime");
    assert!(compile(&compiler, &harness, &executable));
    let output = Command::new(&executable)
        .arg("run")
        .output()
        .expect("run harness");
    assert!(
        output.status.success(),
        "status={}\nstderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    for (mode, code) in [
        ("magic", "E-R0030"),
        ("length", "E-R0033"),
        ("registry", "E-R0031"),
        ("zero-capacity-storage", "E-R0033"),
        ("null", "E-R0012"),
        ("stale", "E-R0031"),
        ("duplicate-owner", "E-R0032"),
    ] {
        let output = Command::new(&executable)
            .arg("run")
            .arg(mode)
            .output()
            .expect("run fatal string harness");
        assert!(
            !output.status.success(),
            "{mode}: fatal invariant was not reported"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(code),
            "{mode}: expected {code}, got {stderr}"
        );
    }
}
