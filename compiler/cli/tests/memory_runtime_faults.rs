//! Deterministic memory-runtime fault injection and hash-registry tests.
//!
//! These tests compile the generated runtime with the internal
//! `EC_MEMORY_TEST_FAULTS` macro. The macro is never enabled for ordinary
//! generated programs and does not expose a public E Language API.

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
            "ec-memory-faults-{label}-{}-{stamp}",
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
fn memory_registry_fault_injection_and_hash_behaviour() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found");
        }
        eprintln!("skipping memory fault test: no C17 compiler found");
        return;
    };
    let temp = TempDir::new("runtime");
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
#include <stdint.h>
#include <stdio.h>

static void *synthetic(uintptr_t value) {
    return (void *)value;
}

static size_t collision_bits(void) {
    size_t capacity = ec_memory_test_capacity();
    if (capacity == 0) return 0;
    return capacity - 1;
}

int main(void) {
    assert(ec_memory_test_length() == 0);

    /* Empty registry and transactional rehash failure. */
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(ec_memory_test_rehash(16) == 0);
    assert(ec_memory_test_capacity() == 0);
    assert(ec_memory_test_rehash(16) == 1);
    assert(ec_memory_test_capacity() == 16);

    /* Explicit collisions: two synthetic bases sharing hash low bits. */
    size_t mask = collision_bits();
    uintptr_t first = 0x1000u;
    size_t wanted = ec_memory_test_hash(synthetic(first)) & mask;
    uintptr_t second = 0;
    for (uintptr_t candidate = 0x2000u; candidate < 0x100000u; candidate += 8u) {
        if ((ec_memory_test_hash(synthetic(candidate)) & mask) == wanted) {
            second = candidate;
            break;
        }
    }
    assert(second != 0);
    assert(ec_memory_test_insert(synthetic(first), UINT64_C(11), "first") == 1);
    assert(ec_memory_test_insert(synthetic(second), UINT64_C(12), "second") == 1);
    assert(ec_memory_test_lookup(synthetic(first)) == 1);
    assert(ec_memory_test_lookup(synthetic(second)) == 1);
    assert(ec_memory_test_remove(synthetic(first)) == 1);
    assert(ec_memory_test_lookup(synthetic(first)) == 0);
    assert(ec_memory_test_lookup(synthetic(second)) == 1);
    assert(ec_memory_test_remove(synthetic(second)) == 1);
    assert(ec_memory_test_length() == 0);

    /* Checked total accounting reports overflow instead of wrapping. */
    assert(ec_memory_test_insert_sized(synthetic(0x7000u), SIZE_MAX,
                                       UINT64_C(15), "huge") == 1);
    assert(ec_memory_test_insert(synthetic(0x7008u), UINT64_C(16), "one") == 1);
    size_t total = 0;
    assert(ec_memory_test_total(&total) == 0);
    assert(ec_memory_test_remove(synthetic(0x7000u)) == 1);
    assert(ec_memory_test_total(&total) == 1);
    assert(total == 1);
    assert(ec_memory_test_remove(synthetic(0x7008u)) == 1);

    /* Deleted-slot reuse after removal. */
    assert(ec_memory_test_insert(synthetic(0x3000u), UINT64_C(13), "reuse") == 1);
    assert(ec_memory_test_remove(synthetic(0x3000u)) == 1);
    assert(ec_memory_test_insert(synthetic(0x4000u), UINT64_C(14), "reuse2") == 1);
    assert(ec_memory_test_lookup(synthetic(0x4000u)) == 1);
    assert(ec_memory_test_remove(synthetic(0x4000u)) == 1);

    /* Registry growth failure keeps existing records and capacity intact. */
    for (uintptr_t value = 0x5000u; value < 0x5000u + 12u * 8u; value += 8u) {
        assert(ec_memory_test_insert(synthetic(value), UINT64_C(20), "growth") == 1);
    }
    assert(ec_memory_test_length() == 12);
    size_t capacity_before = ec_memory_test_capacity();
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(ec_memory_test_reserve(1) == 0);
    assert(ec_memory_test_capacity() == capacity_before);
    assert(ec_memory_test_length() == 12);
    assert(ec_memory_test_lookup(synthetic(0x5000u)) == 1);
    assert(ec_memory_test_insert(synthetic(0x6000u), UINT64_C(21), "growth-ok") == 1);
    assert(ec_memory_test_capacity() > capacity_before);
    for (uintptr_t value = 0x5000u; value < 0x5000u + 12u * 8u; value += 8u) {
        assert(ec_memory_test_remove(synthetic(value)) == 1);
    }
    assert(ec_memory_test_remove(synthetic(0x6000u)) == 1);
    assert(ec_memory_test_length() == 0);

    /* User allocation failure: null, no live record. */
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_ALLOC, 1);
    assert(ec_memory_allocate(1, 4, 4, UINT64_C(30), "integer", "test", 1) == NULL);
    assert(ec_memory_test_length() == 0);

    /* Zero count: null, no user allocation or live record. */
    assert(ec_memory_allocate(0, 4, 4, UINT64_C(30), "integer", "test", 1) == NULL);
    assert(ec_memory_test_length() == 0);

    /* User reallocation failure preserves pointer, contents and record. */
    void *original = ec_memory_allocate(1, 4, 4, UINT64_C(31), "integer", "test", 1);
    assert(original != NULL);
    *(int32_t *)original = 42;
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_REALLOC, 1);
    assert(ec_memory_reallocate(original, 2, 4, 4, UINT64_C(31),
                                "integer", "test", 1) == NULL);
    assert(*(int32_t *)original == 42);
    assert(ec_memory_test_lookup(original) == 1);
    assert(ec_memory_test_size(original) == 4);
    assert(ec_memory_test_count(original) == 1);
    assert(ec_memory_test_identity(original) == UINT64_C(31));
    ec_memory_free(original, UINT64_C(31), "test", 1);
    assert(ec_memory_test_length() == 0);

    /* Successful reallocation that may move storage preserves contents. */
    void *moved = ec_memory_allocate(1, 4, 4, UINT64_C(32), "integer", "test", 1);
    assert(moved != NULL);
    *(int32_t *)moved = 7;
    void *grown = ec_memory_reallocate(moved, 4096, 4, 4, UINT64_C(32),
                                       "integer", "test", 1);
    assert(grown != NULL);
    assert(*(int32_t *)grown == 7);
    assert(ec_memory_test_lookup(grown) == 1);
    assert(ec_memory_test_size(grown) == 4096u * 4u);
    assert(ec_memory_test_count(grown) == 4096);
    assert(ec_memory_test_identity(grown) == UINT64_C(32));
    ec_memory_free(grown, UINT64_C(32), "test", 1);
    assert(ec_memory_test_length() == 0);

    /* Thousands of live allocations exercise growth, collisions and removal. */
    enum { COUNT = 5000 };
    static void *live[COUNT];
    for (size_t index = 0; index < COUNT; index++) {
        live[index] = ec_memory_allocate(1, 1, 1, UINT64_C(40), "byte", "test", 1);
        assert(live[index] != NULL);
        assert(ec_memory_test_lookup(live[index]) == 1);
    }
    assert(ec_memory_test_length() == COUNT);
    for (size_t index = 0; index < COUNT; index++) {
        ec_memory_free(live[index], UINT64_C(40), "test", 1);
    }
    assert(ec_memory_test_length() == 0);

    puts("memory fault tests passed");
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
    let output = Command::new(&executable).output().expect("execute harness");
    assert!(
        output.status.success(),
        "harness failed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("memory fault tests passed"),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}
