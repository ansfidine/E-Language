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

int main(int argc, char **argv) {
    if (argc > 1 && argv[1][0] == 'r') {
        void *resized = ec_memory_allocate(1, 4, 4, UINT64_C(80),
                                           "integer", "realloc", 1);
        assert(resized != NULL);
        *(int32_t *)resized = 12;
        if (argv[1][8] == 's') {
            (void)ec_memory_reallocate(resized, 2, 8, 4, UINT64_C(80),
                                       "long", "realloc", 1);
        } else if (argv[1][8] == 'a') {
            (void)ec_memory_reallocate(resized, 2, 4, 8, UINT64_C(80),
                                       "integer", "realloc", 1);
        } else {
            (void)ec_memory_reallocate(resized, 0, 8, 4, UINT64_C(80),
                                       "long", "realloc", 1);
        }
        return 2;
    }
    if (argc > 1 && argv[1][0] == 'i') {
        void *indexed = ec_memory_allocate(1, 4, 4, UINT64_C(70),
                                           "integer", "index", 1);
        assert(indexed != NULL);
        if (argv[1][6] == 't') {
            (void)ec_memory_index(indexed, 0, 4, 4, UINT64_C(71),
                                  "index", 1);
        } else if (argv[1][6] == 'u') {
            (void)ec_memory_index((void *)(uintptr_t)1, 0, 4, 4,
                                  UINT64_C(70), "index", 1);
        } else if (argv[1][6] == 'b') {
            (void)ec_memory_index(indexed, 1, 4, 4, UINT64_C(70),
                                  "index", 1);
        } else {
            (void)ec_memory_index(NULL, 0, 4, 4, UINT64_C(70),
                                  "index", 1);
        }
        return 2;
    }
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

    /* Fill to the combined occupancy limit, then force growth failure. */
    size_t growth_count = 0;
    for (;;) {
        size_t capacity = ec_memory_test_capacity();
        size_t limit = capacity - capacity / 4;
        if (ec_memory_test_length() >= limit) break;
        uintptr_t value = UINT64_C(0x5000) + growth_count * 8u;
        assert(ec_memory_test_insert(synthetic(value), UINT64_C(20), "growth") == 1);
        growth_count++;
    }
    assert(growth_count > 0);
    size_t capacity_before = ec_memory_test_capacity();
    size_t length_before = ec_memory_test_length();
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(ec_memory_test_reserve(1) == 0);
    assert(ec_memory_test_capacity() == capacity_before);
    assert(ec_memory_test_length() == length_before);
    assert(ec_memory_test_lookup(synthetic(UINT64_C(0x5000))) == 1);
    assert(ec_memory_test_consistency() == 1);
    assert(ec_memory_test_insert(synthetic(UINT64_C(0x6000)), UINT64_C(21), "growth-ok") == 1);
    assert(ec_memory_test_capacity() > capacity_before);
    for (size_t index = 0; index < growth_count; index++) {
        uintptr_t value = UINT64_C(0x5000) + index * 8u;
        assert(ec_memory_test_remove(synthetic(value)) == 1);
    }
    assert(ec_memory_test_remove(synthetic(UINT64_C(0x6000))) == 1);
    assert(ec_memory_test_length() == 0);
    assert(ec_memory_test_consistency() == 1);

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
    void *grown_block = ec_memory_allocate(1, 4, 4, UINT64_C(32), "integer", "test", 1);
    assert(grown_block != NULL);
    *(int32_t *)grown_block = 7;
    void *grown = ec_memory_reallocate(grown_block, 4096, 4, 4, UINT64_C(32),
                                       "integer", "test", 1);
    assert(grown != NULL);
    assert(*(int32_t *)grown == 7);
    assert(ec_memory_test_lookup(grown) == 1);
    assert(ec_memory_test_size(grown) == 4096u * 4u);
    assert(ec_memory_test_count(grown) == 4096);
    assert(ec_memory_test_identity(grown) == UINT64_C(32));
    ec_memory_free(grown, UINT64_C(32), "test", 1);
    assert(ec_memory_test_length() == 0);


    /* Deterministic moving reallocation. Snapshot the old address as an
       integer before the call; never evaluate the expired pointer after it. */
    void *moving = ec_memory_allocate(2, 4, 4, UINT64_C(50), "integer", "test", 1);
    assert(moving != NULL);
    ((int32_t *)moving)[0] = 11;
    ((int32_t *)moving)[1] = 12;
    uintptr_t moving_address = (uintptr_t)moving;
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_MOVE);
    void *moved = ec_memory_reallocate(moving, 4, 4, 4, UINT64_C(50),
                                       "integer", "test", 1);
    assert(moved != NULL);
    assert((uintptr_t)moved != moving_address);
    assert(((int32_t *)moved)[0] == 11);
    assert(((int32_t *)moved)[1] == 12);
    assert(ec_memory_test_lookup(moved) == 1);
    assert(ec_memory_test_consistency() == 1);
    ec_memory_free(moved, UINT64_C(50), "test", 1);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);
    assert(ec_memory_test_consistency() == 1);

    /* Deterministic same-address reallocation (same size). */
    void *same = ec_memory_allocate(2, 4, 4, UINT64_C(51), "integer", "test", 1);
    assert(same != NULL);
    ((int32_t *)same)[0] = 21;
    ((int32_t *)same)[1] = 22;
    uintptr_t same_address = (uintptr_t)same;
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_SAME);
    void *resame = ec_memory_reallocate(same, 2, 4, 4, UINT64_C(51),
                                        "integer", "test", 1);
    assert(resame != NULL);
    assert((uintptr_t)resame == same_address);
    assert(((int32_t *)resame)[0] == 21);
    assert(ec_memory_test_consistency() == 1);
    ec_memory_free(resame, UINT64_C(51), "test", 1);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);

    /* Forced native reallocation failure preserves the original record. */
    void *failure = ec_memory_allocate(1, 4, 4, UINT64_C(52), "integer", "test", 1);
    assert(failure != NULL);
    *(int32_t *)failure = 31;
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_FAIL);
    assert(ec_memory_reallocate(failure, 4, 4, 4, UINT64_C(52),
                                "integer", "test", 1) == NULL);
    assert(*(int32_t *)failure == 31);
    assert(ec_memory_test_lookup(failure) == 1);
    assert(ec_memory_test_size(failure) == 4);
    assert(ec_memory_test_count(failure) == 1);
    assert(ec_memory_test_identity(failure) == UINT64_C(52));
    assert(ec_memory_test_consistency() == 1);
    ec_memory_free(failure, UINT64_C(52), "test", 1);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);

    /* Successful reallocation performs no registry metadata allocation when
       capacity is already sufficient. */
    void *stable = ec_memory_allocate(1, 4, 4, UINT64_C(53), "integer", "test", 1);
    assert(stable != NULL);
    *(int32_t *)stable = 41;
    size_t registry_before = ec_memory_test_registry_allocation_count();
    void *stable_grown = ec_memory_reallocate(stable, 4, 4, 4, UINT64_C(53),
                                              "integer", "test", 1);
    assert(stable_grown != NULL);
    assert(ec_memory_test_registry_allocation_count() == registry_before);
    assert(*(int32_t *)stable_grown == 41);
    assert(ec_memory_test_consistency() == 1);
    ec_memory_free(stable_grown, UINT64_C(53), "test", 1);

    /* Force registry compaction during reallocation preparation. The record
       may move to a different slot; the runtime must reacquire it and keep
       unrelated records intact. */
    assert(ec_memory_test_rehash(16) == 1);
    void *relocated = ec_memory_allocate(1, 4, 4, UINT64_C(54), "integer", "test", 1);
    assert(relocated != NULL);
    *(int32_t *)relocated = 51;
    size_t relocated_slot = ec_memory_test_slot(relocated);
    assert(relocated_slot != SIZE_MAX);
    for (uintptr_t value = 0x9000u; value < 0x9000u + 8u * 8u; value += 8u) {
        assert(ec_memory_test_insert(synthetic(value), UINT64_C(55), "tombstone") == 1);
    }
    for (uintptr_t value = 0x9000u; value < 0x9000u + 8u * 8u; value += 8u) {
        assert(ec_memory_test_remove(synthetic(value)) == 1);
    }
    assert(ec_memory_test_tombstones() > 0);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_SAME);
    void *relocated_again = ec_memory_reallocate(relocated, 1, 4, 4, UINT64_C(54),
                                                 "integer", "test", 1);
    assert(relocated_again != NULL);
    assert(*(int32_t *)relocated_again == 51);
    assert(ec_memory_test_lookup(relocated_again) == 1);
    assert(ec_memory_test_tombstones() == 0);
    assert(ec_memory_test_consistency() == 1);
    ec_memory_free(relocated_again, UINT64_C(54), "test", 1);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);


    /* Deterministic registry-record relocation during reallocation
       preparation. Choose a larger power-of-two capacity whose mask changes
       this allocation's slot, then verify the runtime reacquired the record. */
    assert(ec_memory_test_rehash(16) == 1);
    void *target = ec_memory_allocate(1, 4, 4, UINT64_C(56),
                                      "integer", "relocate", 0);
    assert(target != NULL);
    size_t target_hash = ec_memory_test_hash(target);
    size_t target_slot = ec_memory_test_slot(target);
    assert(target_slot == (target_hash & 15u));
    size_t relocation_capacity = 32;
    while (relocation_capacity <= ((size_t)UINT64_C(1) << 20) &&
           (target_hash & (relocation_capacity - 1)) == target_slot) {
        relocation_capacity <<= 1;
    }
    assert(relocation_capacity <= ((size_t)UINT64_C(1) << 20));
    ec_memory_test_force_rehash_next(relocation_capacity);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_SAME);
    void *target_after = ec_memory_reallocate(target, 1, 4, 4, UINT64_C(56),
                                              "integer", "relocate", 1);
    assert(target_after != NULL);
    assert(ec_memory_test_slot(target_after) != target_slot);
    assert(ec_memory_test_slot(target_after) ==
           (ec_memory_test_hash(target_after) & (relocation_capacity - 1)));
    assert(ec_memory_test_consistency() == 1);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);
    ec_memory_free(target_after, UINT64_C(56), "relocate", 1);
    assert(ec_memory_test_consistency() == 1);

    /* Fixed-seed randomized model: allocate, release and reallocate against
       an independent reference table, checking registry invariants after
       every operation. */
    {
        enum { SLOTS = 512, OPS = 4000 };
        struct reference_entry {
            void *base;
            size_t count;
            uint64_t identity;
        } model[SLOTS];
        size_t model_length = 0;
        uint64_t state = UINT64_C(0x9e3779b97f4a7c15);
        for (size_t operation = 0; operation < OPS; operation++) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            unsigned action = (unsigned)(state % 4u);
            if (action == 0 && model_length < SLOTS) {
                size_t count = (size_t)((state >> 8) % 8u) + 1u;
                void *base = ec_memory_allocate((int64_t)count, 4, 4,
                                                UINT64_C(60), "integer",
                                                "random", operation);
                assert(base != NULL);
                model[model_length].base = base;
                model[model_length].count = count;
                model[model_length].identity = UINT64_C(60);
                model_length++;
            } else if (action == 1 && model_length > 0) {
                size_t index = (size_t)((state >> 16) % model_length);
                ec_memory_free(model[index].base, model[index].identity,
                               "random", operation);
                model[index] = model[model_length - 1];
                model_length--;
            } else if (action == 2 && model_length > 0) {
                size_t index = (size_t)((state >> 24) % model_length);
                size_t count = (size_t)((state >> 32) % 8u) + 1u;
                unsigned mode = (unsigned)((state >> 40) % 3u);
                ec_memory_test_set_realloc_mode((int)mode);
                void *resized = ec_memory_reallocate(
                    model[index].base, (int64_t)count, 4, 4,
                    model[index].identity, "integer", "random", operation);
                ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);
                if (resized != NULL) {
                    model[index].base = resized;
                    model[index].count = count;
                }
            } else if (model_length > 0) {
                size_t index = (size_t)((state >> 48) % model_length);
                assert(ec_memory_test_lookup(model[index].base) == 1);
                assert(ec_memory_test_count(model[index].base) ==
                       model[index].count);
                assert(ec_memory_test_size(model[index].base) ==
                       model[index].count * 4u);
                assert(ec_memory_test_identity(model[index].base) ==
                       model[index].identity);
            }
            assert(ec_memory_test_length() == model_length);
            assert(ec_memory_test_consistency() == 1);
        }
        for (size_t index = 0; index < model_length; index++) {
            ec_memory_free(model[index].base, model[index].identity,
                           "random", 0);
        }
        assert(ec_memory_test_length() == 0);
        assert(ec_memory_test_consistency() == 1);
    }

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

    for (mode, code) in [
        ("index-type", "E-R0018"),
        ("index-unregistered", "E-R0017"),
        ("index-bounds", "E-R0010"),
        ("index-null", "E-R0012"),
        ("realloc-size", "E-R0014"),
        ("realloc-align", "E-R0014"),
        ("realloc-zero", "E-R0014"),
    ] {
        let failure = Command::new(&executable)
            .arg(mode)
            .output()
            .expect("execute indexing failure harness");
        assert_eq!(failure.status.code(), Some(1), "{mode}");
        let stderr = String::from_utf8_lossy(&failure.stderr);
        assert!(stderr.contains(code), "{mode}: {stderr}");
    }
}
