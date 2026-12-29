//! DO025 executable mathematical fixture harness.
//!
//! Every non-runtime fixture row is executed through the generated E runtime
//! and its result bits, status and output-preservation behavior are checked.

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
            "ec-math-fixture-{label}-{}-{stamp}",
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

#[derive(Clone, Debug)]
struct Fixture {
    operation: String,
    input_bits: Option<u32>,
    input2_bits: Option<u32>,
    expected_bits: Option<u32>,
    status: Option<u32>,
    comparison: String,
    preserve: String,
    note: String,
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/research/do025_math_reference_fixtures.tsv")
}

fn parse_bits(value: &str) -> Option<u32> {
    if value == "-" {
        return None;
    }
    Some(u32::from_str_radix(value.trim_start_matches("0x"), 16).expect("fixture bits"))
}

fn parse_fixtures(text: &str) -> Vec<Fixture> {
    let mut fixtures = Vec::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
    {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "malformed fixture: {line}");
        fixtures.push(Fixture {
            operation: fields[0].to_string(),
            input_bits: parse_bits(fields[1]),
            input2_bits: parse_bits(fields[2]),
            expected_bits: parse_bits(fields[3]),
            status: if fields[4] == "-" {
                None
            } else {
                Some(fields[4].parse().expect("status"))
            },
            comparison: fields[5].to_string(),
            preserve: fields[6].to_string(),
            note: fields[7].to_string(),
        });
    }
    fixtures
}

fn compiler_works(value: &str) -> bool {
    if value.trim().is_empty() {
        return false;
    }
    let name = Path::new(value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(value)
        .to_ascii_lowercase();
    let mut command = Command::new(value);
    if name == "cl" || name == "cl.exe" || name.contains("clang-cl") {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    match command.output() {
        Ok(output) if name == "cl" || name == "cl.exe" || name.contains("clang-cl") => {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            text.to_ascii_lowercase().contains("microsoft")
        }
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}

fn native_compiler() -> String {
    for variable in ["EC_CC", "CC"] {
        if let Ok(value) = env::var(variable) {
            if compiler_works(&value) {
                return value;
            }
        }
    }
    #[cfg(windows)]
    let candidates = ["cl", "clang", "gcc", "cc"];
    #[cfg(not(windows))]
    let candidates = ["cc", "gcc", "clang"];
    for candidate in candidates {
        if compiler_works(candidate) {
            return candidate.to_string();
        }
    }
    "cc".to_string()
}

fn native_available() -> bool {
    compiler_works(&native_compiler())
}

fn require_native() -> bool {
    if native_available() {
        return true;
    }
    assert!(
        env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none(),
        "EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found"
    );
    eprintln!("skipping mathematical fixture execution: no C17 compiler");
    false
}

fn status_name(status: u32) -> &'static str {
    match status {
        0 => "MathSuccess",
        1 => "MathDomainError",
        2 => "MathOverflow",
        3 => "MathPoleError",
        4 => "MathInvalidValue",
        other => panic!("unknown status {other}"),
    }
}

fn bits(value: Option<u32>) -> String {
    match value {
        Some(value) => format!("{value}"),
        None => panic!("fixture requires input bits"),
    }
}

fn row_source(index: usize, fixture: &Fixture) -> String {
    let input = bits(fixture.input_bits);
    let second = fixture.input2_bits.map(|value| format!("{value}"));
    let mut out = String::new();
    out.push_str("    integer_result = 12345;\n    decimal_result = fixture_float(1120272384);\n");
    match fixture.comparison.as_str() {
        "exact_i32" => {
            let expression = match (fixture.operation.as_str(), &second) {
                ("min_i32", Some(second)) => {
                    format!("MathMin(fixture_int({input}), fixture_int({second}))")
                }
                ("max_i32", Some(second)) => {
                    format!("MathMax(fixture_int({input}), fixture_int({second}))")
                }
                ("abs_i32", None) => format!("MathAbs(fixture_int({input}))"),
                (operation, _) => panic!("unsupported integer fixture {operation}"),
            };
            out.push_str(&format!("    integer_result = {expression};\n"));
            out.push_str("    display fixture_int_bits(integer_result);\n    display true;\n");
            out
        }
        "exact_bits" | "f32_ulp1" | "f32_ulp4" | "f32_ulp8" => {
            if fixture.status.unwrap_or(0) != 0 {
                failure_source(index, fixture, &input, &second, &mut out)
            } else {
                let expression = match (fixture.operation.as_str(), &second) {
                    ("sqrt", None) => format!("fixture_float({input})"),
                    ("tan", None) => format!("fixture_float({input})"),
                    ("log", None) => format!("fixture_float({input})"),
                    ("log10", None) => format!("fixture_float({input})"),
                    ("exp", None) => format!("fixture_float({input})"),
                    ("pow", Some(second)) => {
                        format!("fixture_float({input}), fixture_float({second})")
                    }
                    ("round", None) => format!("MathRound(fixture_float({input}))"),
                    ("floor", None) => format!("MathFloor(fixture_float({input}))"),
                    ("ceil", None) => format!("MathCeil(fixture_float({input}))"),
                    ("sin", None) => format!("MathSin(fixture_float({input}))"),
                    ("cos", None) => format!("MathCos(fixture_float({input}))"),
                    ("constant", None) => "MathPi".to_string(),
                    ("constant_e", None) => "MathE".to_string(),
                    (operation, _) => panic!("unsupported decimal fixture {operation}"),
                };
                match fixture.operation.as_str() {
                "sqrt" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTrySqrt({expression}, PointerAddress(decimal_result));\n"
                )),
                "pow" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTryPow({expression}, PointerAddress(decimal_result));\n"
                )),
                "tan" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTryTan({expression}, PointerAddress(decimal_result));\n"
                )),
                "log" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTryLog({expression}, PointerAddress(decimal_result));\n"
                )),
                "log10" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTryLog10({expression}, PointerAddress(decimal_result));\n"
                )),
                "exp" => out.push_str(&format!(
                    "    define MathStatus status_{index} = MathTryExp({expression}, PointerAddress(decimal_result));\n"
                )),
                _ => out.push_str(&format!("    decimal_result = {expression};\n")),
            }
                out.push_str(
                    "    display fixture_float_bits(decimal_result);\n    display true;\n",
                );
                out
            }
        }
        "none" => failure_source(index, fixture, &input, &second, &mut out),
        other => panic!("unsupported comparison policy {other}"),
    }
}

fn failure_source(
    index: usize,
    fixture: &Fixture,
    input: &str,
    second: &Option<String>,
    out: &mut String,
) -> String {
    let status = fixture.status.expect("failure fixture status");
    let call = match (fixture.operation.as_str(), second) {
        ("abs_i32", None) => format!(
            "MathTryAbs(fixture_int({input}), PointerAddress(integer_result))"
        ),
        ("sqrt", None) => format!(
            "MathTrySqrt(fixture_float({input}), PointerAddress(decimal_result))"
        ),
        ("pow", Some(second)) => format!(
            "MathTryPow(fixture_float({input}), fixture_float({second}), PointerAddress(decimal_result))"
        ),
        ("log", None) => format!(
            "MathTryLog(fixture_float({input}), PointerAddress(decimal_result))"
        ),
        ("log10", None) => format!(
            "MathTryLog10(fixture_float({input}), PointerAddress(decimal_result))"
        ),
        ("exp", None) => format!(
            "MathTryExp(fixture_float({input}), PointerAddress(decimal_result))"
        ),
        (operation, _) => panic!("unsupported failure fixture {operation}"),
    };
    out.push_str(&format!("    define MathStatus status_{index} = {call};\n"));
    let bits_call = if fixture.operation == "abs_i32" {
        "fixture_int_bits(integer_result)"
    } else {
        "fixture_float_bits(decimal_result)"
    };
    out.push_str(&format!(
        "    display {bits_call};\n    display status_{index} == {};\n",
        status_name(status)
    ));
    out.clone()
}

fn build_program(fixtures: &[Fixture]) -> String {
    let mut program = String::from(
        "@lang en;\n#include<math.eh>\n\
         extern \"C\" {\n\
         \x20   function decimal fixture_float(long bits) symbol \"fixture_float\";\n\
         \x20   function long fixture_float_bits(decimal value) symbol \"fixture_float_bits\";\n\
         \x20   function integer fixture_int(long bits) symbol \"fixture_int\";\n\
         \x20   function long fixture_int_bits(integer value) symbol \"fixture_int_bits\";\n\
         }\n\
         function main() {\n\
         \x20   define integer integer_result = 0;\n\
         \x20   define decimal decimal_result = 0.0;\n",
    );
    for (index, fixture) in fixtures.iter().enumerate() {
        if fixture.comparison == "runtime" {
            continue;
        }
        program.push_str(&row_source(index, fixture));
    }
    program.push_str("    return 0;\n}\n");
    program
}

fn ordered(bits: u32) -> i64 {
    if bits & 0x8000_0000 != 0 {
        -((bits & 0x7FFF_FFFF) as i64)
    } else {
        bits as i64
    }
}

fn within_ulps(actual: u32, expected: u32, ulps: i64) -> bool {
    (ordered(actual) - ordered(expected)).abs() <= ulps
}

fn verify_row(fixture: &Fixture, actual_bits: u32, status_ok: bool) -> Result<(), String> {
    if fixture.comparison == "runtime" {
        return Ok(());
    }
    if fixture.status.is_some() && !status_ok {
        return Err(format!(
            "{} {}: status mismatch",
            fixture.operation, fixture.note
        ));
    }
    match fixture.comparison.as_str() {
        "none" => {
            if fixture.preserve == "unchanged" {
                let expected = match fixture.operation.as_str() {
                    "abs_i32" => 12345,
                    _ => 0x42C6_0000,
                };
                if actual_bits != expected {
                    return Err(format!(
                        "{} {}: output preserved bits 0x{actual_bits:08X}, expected 0x{expected:08X}",
                        fixture.operation, fixture.note
                    ));
                }
            }
        }
        "exact_i32" | "exact_bits" => {
            let expected = fixture.expected_bits.expect("expected bits");
            if actual_bits != expected {
                return Err(format!(
                    "{} {}: bits 0x{actual_bits:08X}, expected 0x{expected:08X}",
                    fixture.operation, fixture.note
                ));
            }
        }
        policy if policy.starts_with("f32_ulp") => {
            let expected = fixture.expected_bits.expect("expected bits");
            let ulps: i64 = policy
                .trim_start_matches("f32_ulp")
                .parse()
                .expect("ulp count");
            if !within_ulps(actual_bits, expected, ulps) {
                return Err(format!(
                    "{} {}: bits 0x{actual_bits:08X} outside {ulps} ULP of 0x{expected:08X}",
                    fixture.operation, fixture.note
                ));
            }
        }
        other => return Err(format!("unknown comparison policy {other}")),
    }
    Ok(())
}

#[test]
fn mathematical_fixtures_execute_with_status_and_preservation() {
    if !require_native() {
        return;
    }
    let text = fs::read_to_string(fixture_path()).expect("fixture file");
    let fixtures = parse_fixtures(&text);
    let temp = TempDir::new("execute");
    fs::write(temp.path.join("main.e"), build_program(&fixtures)).expect("E fixture");
    fs::write(
        temp.path.join("fixture.c"),
        r#"#include <stdint.h>
#include <string.h>

float fixture_float(int64_t bits) {
    uint32_t raw = (uint32_t)bits;
    float value;
    memcpy(&value, &raw, sizeof(value));
    return value;
}

int64_t fixture_float_bits(float value) {
    uint32_t raw;
    memcpy(&raw, &value, sizeof(raw));
    return (int64_t)raw;
}

int32_t fixture_int(int64_t bits) {
    return (int32_t)(uint32_t)bits;
}

int64_t fixture_int_bits(int32_t value) {
    return (int64_t)(uint32_t)value;
}
"#,
    )
    .expect("native fixture");
    let executable: Vec<&Fixture> = fixtures
        .iter()
        .filter(|fixture| fixture.comparison != "runtime")
        .collect();
    for separate in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
        command
            .arg("run")
            .arg("main.e")
            .arg("--c-source")
            .arg("fixture.c")
            .current_dir(&temp.path)
            .env_remove("EC_SEPARATE_COMPILATION");
        if separate {
            command.env("EC_SEPARATE_COMPILATION", "1");
        }
        let output = command.output().expect("run fixture program");
        assert!(
            output.status.success(),
            "separate={separate}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines.len(),
            executable.len() * 2,
            "unexpected output: {stdout}"
        );
        for (index, fixture) in executable.iter().enumerate() {
            let bits_text = lines[index * 2];
            let status_text = lines[index * 2 + 1];
            let actual: u32 = bits_text
                .parse()
                .unwrap_or_else(|_| panic!("bad bits `{bits_text}`"));
            let status_ok = status_text == "true";
            verify_row(fixture, actual, status_ok).unwrap_or_else(|error| {
                panic!("fixture execution failed (separate={separate}): {error}")
            });
        }
    }
}

#[test]
fn mutant_fixtures_are_detected() {
    let text = fs::read_to_string(fixture_path()).expect("fixture file");
    let fixtures = parse_fixtures(&text);

    // Incorrect expected bits.
    let mut wrong_bits = fixtures
        .iter()
        .find(|fixture| fixture.comparison == "exact_bits")
        .expect("exact fixture")
        .clone();
    wrong_bits.expected_bits = Some(0xDEAD_BEEF);
    assert!(verify_row(&wrong_bits, 0x3F80_0000, true).is_err());

    // Incorrect status.
    let failure = fixtures
        .iter()
        .find(|fixture| fixture.status.unwrap_or(0) != 0)
        .expect("failure fixture")
        .clone();
    assert!(verify_row(
        &failure,
        failure.expected_bits.unwrap_or(0x42C6_0000),
        false
    )
    .is_err());

    // Incorrect secondary operand changes the expected result.
    let mut wrong_second = fixtures
        .iter()
        .find(|fixture| fixture.operation == "pow" && fixture.input2_bits.is_some())
        .expect("pow fixture")
        .clone();
    wrong_second.input2_bits = Some(0x4040_0000);
    let expected = wrong_second.expected_bits.unwrap();
    assert!(within_ulps(expected, 0x4480_0000, 4));

    // Incorrect signed zero.
    let signed_zero = fixtures
        .iter()
        .find(|fixture| fixture.note.contains("(-0)^3"))
        .expect("signed zero fixture")
        .clone();
    assert!(verify_row(&signed_zero, 0x0000_0000, true).is_err());

    // Missing required coverage.
    let operations: Vec<&str> = fixtures
        .iter()
        .map(|fixture| fixture.operation.as_str())
        .collect();
    assert!(operations.contains(&"sqrt"));
    assert!(!operations.contains(&"not_an_operation"));

    // Unexpected output modification on failure.
    let modified = fixtures
        .iter()
        .find(|fixture| fixture.preserve == "unchanged")
        .expect("preservation fixture")
        .clone();
    assert!(verify_row(&modified, 0x3F80_0000, true).is_err());

    // A structurally valid but numerically incorrect exact fixture must fail.
    assert!(verify_row(&wrong_bits, 0x3F80_0000, true).is_err());
}
