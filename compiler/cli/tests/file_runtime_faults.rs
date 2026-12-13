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
            .arg("-DEC_FILE_TEST_FAULTS=1")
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
static int write_raw(const char *directory, const char *name,
                     const unsigned char *data, size_t length) {
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", directory, name);
    FILE *file = fopen(path, "wb");
    if (file == NULL) return 0;
    size_t written = fwrite(data, 1, length, file);
    int closed = fclose(file) == 0;
    return written == length && closed;
}
static int write_path(const char *directory, const char *name, ec_string content) {
    char path[512];
    snprintf(path, sizeof(path), "%s/%s", directory, name);
    return ec_file_write_text(text(path), content, "harness", 1);
}
static void make_path(char *path, size_t capacity, const char *directory, const char *name) {
    snprintf(path, capacity, "%s/%s", directory, name);
}
static ec_file_status open_path(ec_file *file, const char *directory, const char *name,
                                ec_file_mode mode) {
    char path[512];
    make_path(path, sizeof(path), directory, name);
    return ec_file_open(file, text(path), mode, "harness", 1);
}
static ec_file_status write_file(ec_file *file, const char *value, int64_t *completed) {
    return ec_file_write(file, text(value), completed, "harness", 1);
}
int main(int argc, char **argv) {
    assert(argc == 2 || argc == 3);
    const char *dir = argv[1];
    ec_file_test_reset();
    {
        size_t converted = 0;
        assert(ec_size_from_i64(0, &converted) && converted == 0);
        assert(!ec_size_from_i64(-1, &converted));
        assert(ec_size_from_i64(INT64_MAX, &converted) ==
               (sizeof(size_t) >= sizeof(int64_t)));
        if (sizeof(size_t) >= sizeof(int64_t)) {
            assert(converted == (size_t)INT64_MAX);
        }
    }
    if (argc == 3) {
        ec_file file = ec_file_init();
        if (strcmp(argv[2], "magic") == 0) {
            file.magic = 0;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "reset-identity") == 0) {
            file.identity = 1;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "reset-mode") == 0) {
            file.mode = EC_FILE_MODE_WRITE;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "state") == 0) {
            file.state = 99;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "slot") == 0) {
            assert(open_path(&file, dir, "slot-fatal.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            file.slot = 9999;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "identity-mismatch") == 0) {
            assert(open_path(&file, dir, "identity-fatal.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            file.identity = 0;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "mode-mismatch") == 0) {
            assert(open_path(&file, dir, "mode-fatal.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            file.mode = EC_FILE_MODE_READ;
            (void)ec_file_close(&file, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "stale") == 0) {
            ec_file stale;
            ec_file other = ec_file_init();
            assert(open_path(&file, dir, "stale-a.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            stale = file;
            assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(open_path(&other, dir, "stale-b.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            (void)ec_file_close(&stale, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "null") == 0) {
            (void)ec_file_close(NULL, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "read-progress") == 0) {
            static const unsigned char valid[] = { 'a', 'b', 'c' };
            int64_t completed = 0;
            ec_dynamic_string text = ec_string_create();
            assert(write_raw(dir, "read-progress.bin", valid, sizeof(valid)));
            assert(open_path(&file, dir, "read-progress.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_impossible_read_next();
            (void)ec_file_read(&file, &text, 4096, &completed, "h", 1);
            return 0;
        }
        if (strcmp(argv[2], "progress") == 0) {
            int64_t completed = 0;
            assert(open_path(&file, dir, "progress-fatal.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_impossible_progress_next();
            (void)ec_file_write(&file, text("abc"), &completed, "h", 1);
            return 0;
        }
        return 2;
    }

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

    ec_file_test_reset();
    {
        ec_file file = ec_file_init();
        int64_t bytes = 0;
        ec_file_status status;
        assert(file.magic == EC_FILE_MAGIC);
        assert(file.state == EC_FILE_STATE_CLOSED);
        assert(file.identity == 0);
        assert(file.slot == -1);
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);

        status = open_path(&file, dir, "advanced.txt", EC_FILE_MODE_WRITE);
        assert(status == EC_FILE_STATUS_SUCCESS);
        assert(ec_file_test_active_count() == 1);
        assert(write_file(&file, "Bonjour", &bytes) == EC_FILE_STATUS_SUCCESS);
        assert(bytes == 7);
        assert(write_file(&file, " Easy C", &bytes) == EC_FILE_STATUS_SUCCESS);
        assert(bytes == 7);
        {
            int64_t size = -1;
            assert(ec_file_size(&file, &size, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(size == 14);
        }
        assert(write_file(&file, "!", &bytes) == EC_FILE_STATUS_SUCCESS);
        assert(bytes == 1);
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
        assert(ec_file_test_active_count() == 0);
        assert(file_equals_in(dir, "advanced.txt", "Bonjour Easy C!", 15));

        assert(open_path(&file, dir, "advanced.txt", EC_FILE_MODE_APPEND) ==
               EC_FILE_STATUS_SUCCESS);
        assert(write_file(&file, "?", &bytes) == EC_FILE_STATUS_SUCCESS);
        assert(bytes == 1);
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
        assert(file_equals_in(dir, "advanced.txt", "Bonjour Easy C!?", 16));

        assert(open_path(&file, dir, "advanced.txt", EC_FILE_MODE_READ) ==
               EC_FILE_STATUS_SUCCESS);
        assert(write_file(&file, "x", &bytes) == EC_FILE_STATUS_UNSUPPORTED_OPERATION);
        assert(bytes == 0);
        {
            int64_t size = 0;
            assert(ec_file_size(&file, &size, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(size == 16);
        }
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
        assert(open_path(&file, dir, "does-not-exist.txt", EC_FILE_MODE_READ) ==
               EC_FILE_STATUS_NOT_FOUND);

        assert(open_path(&file, dir, "advanced.txt", (ec_file_mode)99) ==
               EC_FILE_STATUS_UNSUPPORTED_OPERATION);
        assert(open_path(&file, dir, "advanced.txt", EC_FILE_MODE_WRITE) ==
               EC_FILE_STATUS_SUCCESS);
        assert(ec_file_write(&file, text("x"), NULL, "h", 1) ==
               EC_FILE_STATUS_UNSUPPORTED_OPERATION);
        assert(ec_file_size(&file, NULL, "h", 1) ==
               EC_FILE_STATUS_UNSUPPORTED_OPERATION);
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);

        {
            bool exists = true;
            char path[512];
            make_path(path, sizeof(path), dir, "advanced.txt");
            assert(ec_file_exists(text(path), &exists, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(exists);
            make_path(path, sizeof(path), dir, "missing-exists.txt");
            exists = true;
            assert(ec_file_exists(text(path), &exists, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(!exists);
            assert(ec_file_exists(text(path), NULL, "h", 1) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            make_path(path, sizeof(path), dir, ".");
            exists = false;
            assert(ec_file_exists(text(path), &exists, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(exists);
#if defined(_WIN32)
            {
                char path[512];
                bool exists_after = true;
                make_path(path, sizeof(path), dir, "advanced.txt");
                ec_file_test_fail_exists_close_next();
                assert(ec_file_exists(text(path), &exists_after, "h", 1) ==
                       EC_FILE_STATUS_CLOSE_ERROR);
                assert(!exists_after);
            }
#endif
#if !defined(_WIN32)
            {
                ec_file directory = ec_file_init();
                int64_t size = -1;
                assert(ec_file_open(&directory, text(path), EC_FILE_MODE_READ,
                                    "h", 1) == EC_FILE_STATUS_SUCCESS);
                assert(ec_file_size(&directory, &size, "h", 1) ==
                       EC_FILE_STATUS_INVALID_KIND);
                assert(size == 0);
                assert(ec_file_close(&directory, "h", 1) == EC_FILE_STATUS_SUCCESS);
            }
            {
                char link[512];
                char target[512];
                make_path(link, sizeof(link), dir, "advanced-link.txt");
                make_path(target, sizeof(target), dir, "advanced.txt");
                assert(symlink(target, link) == 0);
                exists = false;
                assert(ec_file_exists(text(link), &exists, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(exists);
                make_path(link, sizeof(link), dir, "dangling-link.txt");
                make_path(target, sizeof(target), dir, "absent-target.txt");
                assert(symlink(target, link) == 0);
                exists = true;
                assert(ec_file_exists(text(link), &exists, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(!exists);
            }
#endif
        }

        {
            ec_file first = ec_file_init();
            ec_file second = ec_file_init();
            int64_t old_slot;
            assert(open_path(&first, dir, "generation.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            old_slot = first.slot;
            assert(ec_file_close(&first, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_file_test_exhaust_generation((size_t)old_slot);
            assert(open_path(&second, dir, "generation.txt", EC_FILE_MODE_APPEND) ==
                   EC_FILE_STATUS_SUCCESS);
            assert(second.slot != old_slot);
            assert(ec_file_close(&second, "h", 1) == EC_FILE_STATUS_SUCCESS);
        }

        {
            ec_file files[8];
            for (int index = 0; index < 8; index++) {
                files[index] = ec_file_init();
                char name[64];
                snprintf(name, sizeof(name), "resource-%d.txt", index);
                assert(open_path(&files[index], dir, name, EC_FILE_MODE_WRITE) ==
                       EC_FILE_STATUS_SUCCESS);
            }
            assert(ec_file_test_active_count() == 8);
            assert(ec_file_test_registry_capacity() >= 8);
            for (int index = 0; index < 8; index++) {
                assert(ec_file_close(&files[index], "h", 1) == EC_FILE_STATUS_SUCCESS);
            }
            assert(ec_file_test_active_count() == 0);
        }

        ec_file_test_reset();
        {
            ec_file close_fail = ec_file_init();
            assert(open_path(&close_fail, dir, "close-fail.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_fail_close_next();
            assert(ec_file_close(&close_fail, "h", 1) == EC_FILE_STATUS_CLOSE_ERROR);
            assert(ec_file_test_active_count() == 0);
            assert(ec_file_test_unresolved_close_count() == 0);
            assert(ec_file_close(&close_fail, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(open_path(&close_fail, dir, "close-fail.txt", EC_FILE_MODE_APPEND) ==
                   EC_FILE_STATUS_SUCCESS);
            assert(ec_file_close(&close_fail, "h", 1) == EC_FILE_STATUS_SUCCESS);
        }

        {
            ec_file unresolved = ec_file_init();
            assert(open_path(&unresolved, dir, "unresolved.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_unresolved_close_next();
            assert(ec_file_close(&unresolved, "h", 1) == EC_FILE_STATUS_CLOSE_ERROR);
            assert(ec_file_test_active_count() == 0);
            assert(ec_file_test_unresolved_close_count() == 1);
            assert(ec_file_close(&unresolved, "h", 1) == EC_FILE_STATUS_SUCCESS);
        }

        {
            ec_file already = ec_file_init();
            assert(open_path(&already, dir, "already.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_SUCCESS);
            assert(open_path(&already, dir, "other.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            assert(ec_file_close(&already, "h", 1) == EC_FILE_STATUS_SUCCESS);
        }

        {
            static const unsigned char split[] = {
                0xE4, 0xBD, 0xA0, 0xF0, 0x9F, 0x98, 0x80, 0xC3, 0xA9
            };
            assert(write_raw(dir, "utf8-split.bin", split, sizeof(split)));
            ec_file reader = ec_file_init();
            ec_dynamic_string text = ec_string_create();
            assert(open_path(&reader, dir, "utf8-split.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_read_chunk(1);
            bool end = false;
            int64_t completed = 0;
            while (!end) {
                assert(ec_file_read(&reader, &text, 4096, &completed, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
                if (completed == 0 && !end) break;
            }
            assert(ec_string_length(&text, "h", 1) == (int64_t)sizeof(split));
            assert(memcmp(text.storage, split, sizeof(split)) == 0);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&text, "h", 1);

            static const unsigned char invalid[] = { 0xE4, 0xBD, 0x41 };
            assert(write_raw(dir, "utf8-invalid.bin", invalid, sizeof(invalid)));
            reader = ec_file_init();
            text = ec_string_create();
            assert(open_path(&reader, dir, "utf8-invalid.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_read_chunk(2);
            assert(ec_file_read(&reader, &text, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_INVALID_ENCODING);
            assert(ec_string_length(&text, "h", 1) == 0);
            assert(ec_file_end(&reader, &end, "h", 1) ==
                   EC_FILE_STATUS_INVALID_ENCODING);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&text, "h", 1);

            static const unsigned char valid[] = { 'a', 'b', 'c' };
            assert(write_raw(dir, "utf8-fail.bin", valid, sizeof(valid)));
            reader = ec_file_init();
            text = ec_string_create();
            assert(open_path(&reader, dir, "utf8-fail.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_fail_read_next();
            assert(ec_file_read(&reader, &text, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_IO_ERROR);
            assert(ec_string_length(&text, "h", 1) == 0);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&text, "h", 1);
            ec_file_test_reset();
        }

        {
            static const unsigned char recovery[] = { 'a', 'b', 'c', 'd', 'e', 'f' };
            assert(write_raw(dir, "recovery.bin", recovery, sizeof(recovery)));
            ec_file reader = ec_file_init();
            ec_dynamic_string content = ec_string_create();
            assert(ec_string_append(&content, text("x"), "h", 1));
            assert(open_path(&reader, dir, "recovery.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_read_chunk(2);
            ec_string_test_fail_realloc_next();
            int64_t completed = 0;
            assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_RESOURCE_EXHAUSTED);
            assert(completed == 0);
            assert(ec_string_length(&content, "h", 1) == 1);
            bool end = false;
            assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(!end);
            ec_string_test_fail_realloc_next();
            assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_RESOURCE_EXHAUSTED);
            assert(ec_string_length(&content, "h", 1) == 1);
            while (!end) {
                assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
                if (completed == 0 && !end) break;
            }
            assert(ec_string_length(&content, "h", 1) == 7);
            assert(memcmp(content.storage, "xabcdef", 7) == 0);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&content, "h", 1);

            static const unsigned char partial[] = {
                0xE4, 0xBD, 0xA0, 'x', 'y', 'z'
            };
            assert(write_raw(dir, "partial.bin", partial, sizeof(partial)));
            reader = ec_file_init();
            content = ec_string_create();
            assert(open_path(&reader, dir, "partial.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_read_chunk(1);
            assert(ec_file_read(&reader, &content, 3, &completed, "h", 1) ==
                   EC_FILE_STATUS_SUCCESS);
            assert(completed == 3);
            assert(ec_string_length(&content, "h", 1) == 3);
            ec_file_test_fail_read_next();
            assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_IO_ERROR);
            assert(completed == 0);
            assert(ec_string_length(&content, "h", 1) == 3);
            assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
            assert(!end);
            while (!end) {
                assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
                if (completed == 0 && !end) break;
            }
            assert(ec_string_length(&content, "h", 1) == 6);
            assert(memcmp(content.storage, partial, sizeof(partial)) == 0);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&content, "h", 1);

            reader = ec_file_init();
            content = ec_string_create();
            assert(open_path(&reader, dir, "recovery.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            ec_file_test_set_read_chunk(0);
            ec_file_test_fail_read_buffer_next();
            assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                   EC_FILE_STATUS_RESOURCE_EXHAUSTED);
            assert(ec_string_length(&content, "h", 1) == 0);
            end = false;
            while (!end) {
                assert(ec_file_read(&reader, &content, 4096, &completed, "h", 1) ==
                       EC_FILE_STATUS_SUCCESS);
                assert(ec_file_end(&reader, &end, "h", 1) == EC_FILE_STATUS_SUCCESS);
                if (completed == 0 && !end) break;
            }
            assert(ec_string_length(&content, "h", 1) == 6);
            assert(memcmp(content.storage, "abcdef", 6) == 0);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&content, "h", 1);

            content = ec_string_create();
            size_t opens = ec_file_test_open_count();
            assert(!ec_file_read_path_text(text("missing.txt"), NULL, "h", 1));
            assert(ec_file_test_open_count() == opens);
            assert(ec_file_read_path_text(text("missing.txt"), &content, "h", 1) == 0);
            assert(ec_string_length(&content, "h", 1) == 0);
            ec_string_free(&content, "h", 1);

            reader = ec_file_init();
            content = ec_string_create();
            assert(open_path(&reader, dir, "recovery.bin", EC_FILE_MODE_READ) ==
                   EC_FILE_STATUS_SUCCESS);
            completed = 123;
            assert(ec_file_read(&reader, &content, -1, &completed, "h", 1) ==
                   EC_FILE_STATUS_REQUEST_TOO_SMALL);
            assert(completed == 0);
            assert(ec_string_length(&content, "h", 1) == 0);
            assert(ec_file_read(&reader, &content, 1, NULL, "h", 1) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            assert(ec_file_end(&reader, NULL, "h", 1) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            assert(ec_file_size(&reader, NULL, "h", 1) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            assert(ec_file_exists(text("recovery.bin"), NULL, "h", 1) ==
                   EC_FILE_STATUS_UNSUPPORTED_OPERATION);
            assert(ec_file_close(&reader, "h", 1) == EC_FILE_STATUS_SUCCESS);
            ec_string_free(&content, "h", 1);
            ec_file_test_reset();
        }

        {
            ec_file files[32];
            for (int index = 0; index < 32; index++) {
                char name[64];
                files[index] = ec_file_init();
                snprintf(name, sizeof(name), "growth-%d.txt", index);
                assert(open_path(&files[index], dir, name, EC_FILE_MODE_WRITE) ==
                       EC_FILE_STATUS_SUCCESS);
            }
            assert(ec_file_test_active_count() == 32);
            for (int index = 0; index < 32; index++) {
                assert(ec_file_close(&files[index], "h", 1) == EC_FILE_STATUS_SUCCESS);
            }
            assert(ec_file_test_active_count() == 0);
            ec_file_test_reset_registry();
            ec_file_test_fail_growth_next();
            assert(open_path(&file, dir, "growth-fail.txt", EC_FILE_MODE_WRITE) ==
                   EC_FILE_STATUS_RESOURCE_EXHAUSTED);
            ec_file_test_reset_registry();
        }

        ec_file_test_reset();
        ec_file_test_fail_registry_next();
        assert(open_path(&file, dir, "registry-fail.txt", EC_FILE_MODE_WRITE) ==
               EC_FILE_STATUS_RESOURCE_EXHAUSTED);
        assert(!file_exists_in(dir, "registry-fail.txt"));

        ec_file_test_reset();
        ec_file_test_fail_commit_next();
        assert(open_path(&file, dir, "commit-fail.txt", EC_FILE_MODE_WRITE) ==
               EC_FILE_STATUS_RESOURCE_EXHAUSTED);
        assert(ec_file_test_active_count() == 0);

        ec_file_test_reset();
        assert(open_path(&file, dir, "metadata.txt", EC_FILE_MODE_WRITE) ==
               EC_FILE_STATUS_SUCCESS);
        {
            bool exists = true;
            char path[512];
            make_path(path, sizeof(path), dir, "metadata.txt");
            ec_file_test_fail_metadata_next();
            assert(ec_file_exists(text(path), &exists, "h", 1) ==
                   EC_FILE_STATUS_IO_ERROR);
            ec_file_test_fail_metadata_next();
            {
                int64_t size = -1;
                assert(ec_file_size(&file, &size, "h", 1) ==
                       EC_FILE_STATUS_IO_ERROR);
            }
            ec_file_test_fail_size_overflow_next();
            {
                int64_t size = -1;
                assert(ec_file_size(&file, &size, "h", 1) ==
                       EC_FILE_STATUS_SIZE_OVERFLOW);
                assert(size == 0);
            }
        }
        assert(ec_file_close(&file, "h", 1) == EC_FILE_STATUS_SUCCESS);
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

    for (mode, code) in [
        ("magic", "E-R0026"),
        ("reset-identity", "E-R0026"),
        ("reset-mode", "E-R0026"),
        ("state", "E-R0026"),
        ("slot", "E-R0026"),
        ("identity-mismatch", "E-R0026"),
        ("mode-mismatch", "E-R0028"),
        ("stale", "E-R0027"),
        ("null", "E-R0012"),
        ("progress", "E-R0029"),
        ("read-progress", "E-R0029"),
    ] {
        let output = Command::new(&executable)
            .arg(&temp.path)
            .arg(mode)
            .output()
            .expect("run fatal harness");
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
