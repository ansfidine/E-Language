//! DO023 direct C17 mathematical runtime edge-case tests.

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
            "ec-math-faults-{label}-{}-{stamp}",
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
            .arg("/fp:precise")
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
            .arg("-o")
            .arg(executable)
            .arg(source)
            .arg("-lm");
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
fn mathematical_runtime_preserves_ieee_edge_cases_and_outputs() {
    let Some(compiler) = compiler() else {
        if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_some() {
            panic!("no C17 compiler");
        }
        eprintln!("skipping math runtime test: no C17 compiler");
        return;
    };
    let temp = TempDir::new("runtime");
    let program_e = temp.path.join("program.e");
    let program_c = temp.path.join("program.c");
    fs::write(
        &program_e,
        "@lang en;\n#include<math.eh>\nfunction main() { display MathSqrt(4.0); return 0; }\n",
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
#include <math.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    assert(!signbit(ec_math_abs_f32(-0.0f, "h", 1)));
    assert(signbit(ec_math_min_f32(-0.0f, 0.0f, "h", 1)));
    assert(!signbit(ec_math_max_f32(-0.0f, 0.0f, "h", 1)));

    int32_t integer = 5;
    assert(ec_math_try_abs_i32(INT32_MIN, &integer, "h", 1) ==
           EC_MATH_STATUS_OVERFLOW);
    assert(integer == 5);
    int64_t long_integer = 5;
    assert(ec_math_try_abs_i64(INT64_MIN, &long_integer, "h", 1) ==
           EC_MATH_STATUS_OVERFLOW);
    assert(long_integer == 5);

    float value = 5.0f;
    assert(ec_math_try_pow(0.0f, -1.0f, &value, "h", 1) ==
           EC_MATH_STATUS_POLE);
    assert(value == 5.0f);
    assert(ec_math_try_pow(-2.0f, 3.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(value == -8.0f);
    assert(ec_math_try_pow(-0.0f, 3.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(signbit(value));
    assert(ec_math_try_pow(-0.0f, 2.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(!signbit(value));
    assert(ec_math_try_pow(0.0f, 3.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(!signbit(value));
    assert(ec_math_try_pow(-0.0f, -1.0f, &value, "h", 1) ==
           EC_MATH_STATUS_POLE);
    assert(ec_math_try_sqrt(-0.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(signbit(value));
    assert(ec_math_try_sqrt(-4.0f, &value, "h", 1) ==
           EC_MATH_STATUS_DOMAIN);
    assert(ec_math_try_log(0.0f, &value, "h", 1) ==
           EC_MATH_STATUS_POLE);
    assert(ec_math_try_log(-0.0f, &value, "h", 1) ==
           EC_MATH_STATUS_DOMAIN);
    assert(ec_math_try_exp(HUGE_VALF, &value, "h", 1) ==
           EC_MATH_STATUS_INVALID);
    assert(ec_math_try_exp(-200.0f, &value, "h", 1) ==
           EC_MATH_STATUS_SUCCESS);
    assert(value == 0.0f);
    assert(ec_math_sqrt_beginner(144.0f, "h", 1) == 12.0f);
    assert(ec_math_round_beginner(2.5f, "h", 1) == 3.0f);
    assert(ec_math_round_beginner(-2.5f, "h", 1) == -3.0f);
    puts("ok");
    return 0;
}
"#,
    )
    .unwrap();
    let executable = temp
        .path
        .join(if compiler.1 { "harness.exe" } else { "harness" });
    assert!(compile(&compiler, &harness, &executable));
    let output = Command::new(&executable).output().expect("run harness");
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
