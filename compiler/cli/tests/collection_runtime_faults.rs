//! DO017 Phase C deterministic collection-runtime tests.
//!
//! The generated collection helpers are compiled with the internal
//! `EC_MEMORY_TEST_FAULTS` allocator controls. This test-only switch is never
//! enabled for ordinary generated programs.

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
            "ec-collection-faults-{label}-{}-{stamp}",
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
fn collection_runtime_preserves_state_on_failure_and_growth() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found");
        }
        eprintln!("skipping collection fault test: no C17 compiler found");
        return;
    };
    let temp = TempDir::new("state");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<collection.eh>\nfunction main() { return 0; }\n",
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

static const uint64_t TAG = UINT64_C(60);
static const char *TYPE = "integer";

static int append(ec_dynarray *array, int32_t value) {
    return ec_dyn_append(array, &value, 4, 4, TAG, TYPE, "f", 1);
}

static int resize(ec_dynarray *array, int64_t length, int32_t fill) {
    return ec_dyn_resize(array, length, &fill, 4, 4, TAG, TYPE, "f", 1);
}

int main(void) {
    ec_dynarray array = ec_dyn_create();
    assert(ec_dyn_valid(&array));
    assert(array.data == NULL && array.length == 0 && array.capacity == 0);

    /* Registry preparation failure leaves an empty descriptor untouched. */
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(append(&array, 10) == 0);
    assert(array.data == NULL && array.length == 0 && array.capacity == 0);

    /* Initial allocation failure leaves an empty descriptor untouched. */
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_ALLOC, 1);
    assert(append(&array, 10) == 0);
    assert(array.data == NULL && array.length == 0 && array.capacity == 0);

    assert(append(&array, 10) == 1);
    assert(array.length == 1 && array.capacity == 1);
    assert(*(int32_t *)array.data == 10);

    /* Growth failure preserves length, capacity, data and contents. */
    void *before_data = array.data;
    ec_memory_test_force_rehash_next(16);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(append(&array, 20) == 0);
    assert(array.length == 1 && array.capacity == 1);
    assert(array.data == before_data);
    assert(*(int32_t *)array.data == 10);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_REALLOC, 1);
    assert(append(&array, 20) == 0);
    assert(array.length == 1 && array.capacity == 1);
    assert(array.data == before_data);
    assert(*(int32_t *)array.data == 10);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_FAIL);
    assert(append(&array, 20) == 0);
    assert(array.length == 1 && array.capacity == 1);
    assert(array.data == before_data);
    assert(*(int32_t *)array.data == 10);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);
    ec_memory_test_force_rehash_next(16);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(append(&array, 20) == 0);
    assert(array.length == 1 && array.capacity == 1);
    assert(array.data == before_data);
    assert(*(int32_t *)array.data == 10);

    /* Registry expansion failure after successful preparation attempts. */
    void *dummies[11];
    for (int index = 0; index < 11; index++) {
        dummies[index] = ec_memory_allocate(1, 4, 4, (uint64_t)(70 + index),
                                            "integer", "f", 1);
        assert(dummies[index] != NULL);
    }
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(append(&array, 20) == 0);
    assert(array.length == 1 && array.capacity == 1);
    assert(array.data == before_data);
    assert(*(int32_t *)array.data == 10);
    for (int index = 0; index < 11; index++) {
        ec_memory_free(dummies[index], (uint64_t)(70 + index), "f", 1);
    }

    /* First resize allocation/registry failures preserve an empty descriptor. */
    ec_dynarray fresh = ec_dyn_create();
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_ALLOC, 1);
    assert(resize(&fresh, 4, 3) == 0);
    assert(fresh.data == NULL && fresh.length == 0 && fresh.capacity == 0);
    ec_memory_test_force_rehash_next(16);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_REGISTRY, 1);
    assert(resize(&fresh, 4, 3) == 0);
    assert(fresh.data == NULL && fresh.length == 0 && fresh.capacity == 0);
    assert(resize(&fresh, 2, 3) == 1);
    assert(fresh.length == 2 && ((int32_t *)fresh.data)[1] == 3);
    ec_dyn_free(&fresh, 4, 4, TAG, TYPE, "f", 1);

    /* Moving and same-address simulations both preserve contents. */
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_MOVE);
    assert(append(&array, 20) == 1);
    assert(array.length == 2 && array.capacity == 2);
    assert(((int32_t *)array.data)[0] == 10);
    assert(((int32_t *)array.data)[1] == 20);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_SAME);
    assert(append(&array, 30) == 1);
    assert(array.length == 3 && array.capacity == 4);
    assert(((int32_t *)array.data)[0] == 10);
    assert(((int32_t *)array.data)[2] == 30);
    ec_memory_test_set_realloc_mode(EC_MEMORY_TEST_REALLOC_NORMAL);

    /* Registry rehash during growth remains transactional. */
    ec_memory_test_force_rehash_next(128);
    assert(append(&array, 40) == 1);
    assert(array.length == 4 && array.capacity == 4);
    assert(((int32_t *)array.data)[3] == 40);

    /* Failed resize preserves the complete descriptor. */
    void *resize_data = array.data;
    int64_t resize_length = array.length;
    int64_t resize_capacity = array.capacity;
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_REALLOC, 1);
    assert(resize(&array, 64, 7) == 0);
    assert(array.data == resize_data);
    assert(array.length == resize_length);
    assert(array.capacity == resize_capacity);

    /* Release after a failed resize remains valid. */
    ec_dynarray failed_resize = ec_dyn_create();
    assert(append(&failed_resize, 1) == 1);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_REALLOC, 1);
    assert(resize(&failed_resize, 16, 0) == 0);
    ec_dyn_free(&failed_resize, 4, 4, TAG, TYPE, "f", 1);
    assert(ec_dyn_valid(&failed_resize));

    /* Growth initializes every newly exposed element. */
    assert(resize(&array, 8, 7) == 1);
    assert(array.length == 8 && array.capacity >= 8);
    for (int64_t index = 4; index < 8; index++) {
        assert(((int32_t *)array.data)[index] == 7);
    }
    /* Shrinking does not release capacity or rewrite removed elements. */
    int64_t shrunk_capacity = array.capacity;
    assert(resize(&array, 3, 99) == 1);
    assert(array.length == 3 && array.capacity == shrunk_capacity);
    assert(((int32_t *)array.data)[2] == 30);

    /* Capacity arithmetic overflow fails without touching the descriptor. */
    int64_t saved_length = array.length;
    int64_t saved_capacity = array.capacity;
    array.length = INT64_MAX;
    array.capacity = INT64_MAX;
    assert(append(&array, 50) == 0);
    array.length = saved_length;
    array.capacity = saved_capacity;

    /* Empty release is a valid no-op; normal release resets the descriptor. */
    ec_dynarray empty = ec_dyn_create();
    ec_dyn_free(&empty, 4, 4, TAG, TYPE, "f", 1);
    assert(ec_dyn_valid(&empty));
    ec_dyn_free(&array, 4, 4, TAG, TYPE, "f", 1);
    assert(array.data == NULL && array.length == 0 && array.capacity == 0);

    /* Release after a failed growth remains valid and leak-free. */
    ec_dynarray recovered = ec_dyn_create();
    assert(append(&recovered, 1) == 1);
    ec_memory_test_fail_next(EC_MEMORY_FAULT_USER_REALLOC, 1);
    assert(append(&recovered, 2) == 0);
    ec_dyn_free(&recovered, 4, 4, TAG, TYPE, "f", 1);
    assert(ec_dyn_valid(&recovered));

    /* Repeated successful growth across many boundaries. */
    ec_dynarray many = ec_dyn_create();
    for (int32_t value = 0; value < 1000; value++) {
        assert(append(&many, value) == 1);
    }
    assert(many.length == 1000);
    assert(((int32_t *)many.data)[0] == 0);
    assert(((int32_t *)many.data)[999] == 999);
    ec_dyn_free(&many, 4, 4, TAG, TYPE, "f", 1);

    assert(ec_memory_test_length() == 0);
    return 0;
}
"#,
    )
    .expect("write collection harness");
    let executable = temp.path.join("collection-faults");
    assert!(
        compile(&compiler, &harness, &executable),
        "collection fault harness must compile"
    );
    let status = Command::new(&executable)
        .status()
        .expect("run collection fault harness");
    assert!(
        status.success(),
        "collection fault harness failed: {status}"
    );
}
