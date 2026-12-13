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
            .arg("-O3")
            .arg("-fstrict-aliasing")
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
static void expect_valid_utf8(const char *data, size_t length) {
    ec_dynamic_string value = ec_string_create();
    assert(ec_string_append(&value, bytes(data, length), "utf8", 1));
    assert(ec_string_length(&value, "utf8", 1) == (int64_t)length);
    ec_string_free(&value, "utf8", 1);
}
static void expect_invalid_utf8(const char *data, size_t length) {
    ec_dynamic_string value = ec_string_create();
    assert(ec_string_append(&value, text("keep"), "utf8", 1));
    int64_t old_length = ec_string_length(&value, "utf8", 1);
    int64_t old_capacity = ec_string_capacity(&value, "utf8", 1);
    uint64_t old_identity = value.allocation_identity;
    assert(!ec_string_append(&value, bytes(data, length), "utf8", 1));
    assert(ec_string_length(&value, "utf8", 1) == old_length);
    assert(ec_string_capacity(&value, "utf8", 1) == old_capacity);
    assert(value.allocation_identity == old_identity);
    assert(memcmp(value.storage, "keep", 4) == 0);
    ec_string_free(&value, "utf8", 1);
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
        if (strcmp(mode, "read-copy") == 0) {
            ec_dynamic_string duplicate;
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            duplicate = fatal;
            (void)ec_string_length(&duplicate, "h", 1);
            return 0;
        }
        if (strcmp(mode, "compare-copy") == 0) {
            ec_dynamic_string duplicate;
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            duplicate = fatal;
            (void)ec_string_compare(&duplicate, &fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "inrange-length") == 0) {
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            assert(ec_string_reserve(&fatal, 100, "h", 1));
            fatal.length = 80;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "short-length") == 0) {
            assert(ec_string_append(&fatal, text("abcdef"), "h", 1));
            fatal.length = 2;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "negative-length") == 0) {
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            fatal.length = -1;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "clear-length") == 0) {
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            ec_string_clear(&fatal, "h", 1);
            fatal.length = 1;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "reserve-length") == 0) {
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            assert(ec_string_reserve(&fatal, 100, "h", 1));
            fatal.length = 1;
            (void)ec_string_length(&fatal, "h", 1);
            return 0;
        }
        if (strcmp(mode, "reuse-length") == 0) {
            assert(ec_string_append(&fatal, text("abc"), "h", 1));
            ec_string_free(&fatal, "h", 1);
            assert(ec_string_append(&fatal, text("x"), "h", 1));
            fatal.length = 5;
            (void)ec_string_length(&fatal, "h", 1);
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

    {
        const char ascii[] = { 0x41 };
        const char two[] = { (char)0xC3, (char)0xA9 };
        const char three[] = { (char)0xE4, (char)0xB8, (char)0xAD };
        const char four[] = { (char)0xF0, (char)0x9F, (char)0x98, (char)0x80 };
        const char combining[] = { 'e', (char)0xCC, (char)0x81 };
        const char max_scalar[] = { (char)0xF4, (char)0x8F, (char)0xBF, (char)0xBF };
        const char u007f[] = { 0x7F };
        const char u0080[] = { (char)0xC2, (char)0x80 };
        const char u07ff[] = { (char)0xDF, (char)0xBF };
        const char u0800[] = { (char)0xE0, (char)0xA0, (char)0x80 };
        const char uffff[] = { (char)0xEF, (char)0xBF, (char)0xBF };
        const char u10000[] = { (char)0xF0, (char)0x90, (char)0x80, (char)0x80 };
        expect_valid_utf8(ascii, sizeof(ascii));
        expect_valid_utf8(two, sizeof(two));
        expect_valid_utf8(three, sizeof(three));
        expect_valid_utf8(four, sizeof(four));
        expect_valid_utf8(combining, sizeof(combining));
        expect_valid_utf8(max_scalar, sizeof(max_scalar));
        expect_valid_utf8(u007f, sizeof(u007f));
        expect_valid_utf8(u0080, sizeof(u0080));
        expect_valid_utf8(u07ff, sizeof(u07ff));
        expect_valid_utf8(u0800, sizeof(u0800));
        expect_valid_utf8(uffff, sizeof(uffff));
        expect_valid_utf8(u10000, sizeof(u10000));

        const char isolated[] = { (char)0x80 };
        const char invalid_lead[] = { (char)0xFF };
        const char overlong_ascii[] = { (char)0xC0, (char)0xAF };
        const char overlong_two[] = { (char)0xE0, (char)0x80, (char)0xAF };
        const char overlong_three[] = { (char)0xF0, (char)0x80, (char)0x80, (char)0xAF };
        const char truncated_two[] = { (char)0xC3 };
        const char truncated_three[] = { (char)0xE4, (char)0xBD };
        const char truncated_four[] = { (char)0xF0, (char)0x9F, (char)0x98 };
        const char surrogate[] = { (char)0xED, (char)0xA0, (char)0x80 };
        const char above_max[] = { (char)0xF4, (char)0x90, (char)0x80, (char)0x80 };
        const char five_byte[] = { (char)0xF8, (char)0x88, (char)0x80, (char)0x80, (char)0x80 };
        const char six_byte[] = { (char)0xFC, (char)0x84, (char)0x80, (char)0x80, (char)0x80, (char)0x80 };
        const char bad_middle[] = { (char)0xE4, (char)0xBD, 0x41 };
        expect_invalid_utf8(isolated, sizeof(isolated));
        expect_invalid_utf8(invalid_lead, sizeof(invalid_lead));
        expect_invalid_utf8(overlong_ascii, sizeof(overlong_ascii));
        expect_invalid_utf8(overlong_two, sizeof(overlong_two));
        expect_invalid_utf8(overlong_three, sizeof(overlong_three));
        expect_invalid_utf8(truncated_two, sizeof(truncated_two));
        expect_invalid_utf8(truncated_three, sizeof(truncated_three));
        expect_invalid_utf8(truncated_four, sizeof(truncated_four));
        expect_invalid_utf8(surrogate, sizeof(surrogate));
        expect_invalid_utf8(above_max, sizeof(above_max));
        expect_invalid_utf8(five_byte, sizeof(five_byte));
        expect_invalid_utf8(six_byte, sizeof(six_byte));
        expect_invalid_utf8(bad_middle, sizeof(bad_middle));
    }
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
        ("read-copy", "E-R0032"),
        ("compare-copy", "E-R0032"),
        ("inrange-length", "E-R0033"),
        ("short-length", "E-R0033"),
        ("negative-length", "E-R0033"),
        ("clear-length", "E-R0033"),
        ("reserve-length", "E-R0033"),
        ("reuse-length", "E-R0033"),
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
