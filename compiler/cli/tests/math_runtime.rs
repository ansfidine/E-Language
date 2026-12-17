//! DO023 mathematical runtime integration tests.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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
        let path = env::temp_dir().join(format!("ec-math-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }
    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        fs::write(&path, contents).expect("fixture");
        path
    }
    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("run")
            .arg(self.path.join("main.e"))
            .current_dir(&self.path)
            .output()
            .expect("run ec")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn native_available() -> bool {
    let value = env::var("EC_CC")
        .or_else(|_| env::var("CC"))
        .unwrap_or_else(|_| "cc".to_string());
    if value.trim().is_empty() {
        return false;
    }
    let name = Path::new(&value)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&value)
        .to_ascii_lowercase();
    let mut command = Command::new(&value);
    if name == "cl" || name == "cl.exe" || name.contains("clang-cl") {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    command
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn require_native() -> bool {
    if native_available() {
        return true;
    }
    assert!(
        env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none(),
        "EC_REQUIRE_NATIVE_TESTS is set but no C17 compiler was found"
    );
    eprintln!("skipping native test: no C17 compiler");
    false
}

#[test]
fn beginner_math_executes_bilingually() {
    if !require_native() {
        return;
    }
    let english = TempDir::new("en");
    english.write(
        "main.e",
        r#"@lang en;
#include<math.eh>
function main() {
    display MathAbs(-25);
    display MathMin(10, 20);
    display MathMax(10, 20);
    display MathPow(2.0, 3.0);
    display MathSqrt(81.0);
    display MathRound(2.5);
    display MathFloor(-2.7);
    display MathCeil(-2.7);
    display MathSin(0.0);
    display MathCos(0.0);
    display MathTan(0.0);
    display MathLog10(1000.0);
    display MathExp(0.0);
    display MathPi;
    display MathE;
    return 0;
}
"#,
    );
    let output = english.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "25\n10\n20\n8\n9\n3\n-3\n-2\n0\n1\n0\n3\n1\n3.14159274\n2.71828175\n"
    );

    let french = TempDir::new("fr");
    french.write(
        "main.e",
        r#"@lang fr;
#inclure<maths.eh>
fonction principal() {
    afficher MathAbsolu(-25);
    afficher MathMinimum(10, 20);
    afficher MathMaximum(10, 20);
    afficher MathPuissance(2.0, 3.0);
    afficher MathRacine(81.0);
    afficher MathArrondir(2.5);
    afficher MathPlancher(-2.7);
    afficher MathPlafond(-2.7);
    afficher MathSinus(0.0);
    afficher MathCosinus(0.0);
    afficher MathTangente(0.0);
    afficher MathLogarithme10(1000.0);
    afficher MathExponentielle(0.0);
    afficher MathPi;
    afficher MathE;
    returner 0;
}
"#,
    );
    let output = french.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "25\n10\n20\n8\n9\n3\n-3\n-2\n0\n1\n0\n3\n1\n3.14159274\n2.71828175\n"
    );
}

#[test]
fn advanced_math_preserves_output_and_reports_statuses() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("advanced");
    temp.write(
        "main.e",
        r#"@lang en;
#include<math.eh>
function main() {
    define decimal result = 99.0;
    if (MathTrySqrt(-4.0, PointerAddress(result)) != MathDomainError) { return 1; }
    if (result != 99.0) { return 2; }
    if (MathTryLog(0.0, PointerAddress(result)) != MathPoleError) { return 3; }
    if (result != 99.0) { return 4; }
    if (MathTryExp(1000.0, PointerAddress(result)) != MathOverflow) { return 5; }
    if (result != 99.0) { return 6; }
    if (MathTryPow(-2.0, 0.5, PointerAddress(result)) != MathDomainError) { return 7; }
    if (result != 99.0) { return 8; }
    if (MathTrySqrt(81.0, PointerAddress(result)) != MathSuccess) { return 9; }
    if (result != 9.0) { return 10; }
    define integer integer_result = 77;
    if (MathTryAbs(-25, PointerAddress(integer_result)) != MathSuccess) { return 11; }
    if (integer_result != 25) { return 12; }
    display result;
    display integer_result;
    display MathSuccess == MathSuccess;
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "9\n25\ntrue\n");
}

#[test]
fn beginner_math_errors_are_controlled_and_localized() {
    if !require_native() {
        return;
    }
    let cases = [
        ("domain", "MathSqrt(-4.0)", "E-R0034"),
        ("overflow", "MathExp(1000.0)", "E-R0035"),
        ("pole", "MathLog(0.0)", "E-R0036"),
    ];
    for (label, expression, code) in cases {
        let temp = TempDir::new(label);
        temp.write(
            "main.e",
            &format!(
                "@lang en;\n#include<math.eh>\nfunction main() {{ display {expression}; return 0; }}\n"
            ),
        );
        let output = temp.run();
        assert_ne!(output.status.code(), Some(0), "{label}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{label}: {stderr}");
    }

    let minimum = TempDir::new("minimum");
    minimum.write(
        "main.e",
        "@lang en;\n#include<math.eh>\nfunction main() { define integer min = -2147483648; display MathAbs(min); return 0; }\n",
    );
    let output = minimum.run();
    assert_ne!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-R0038"));

    let french = TempDir::new("fr-error");
    french.write(
        "main.e",
        "@lang fr;\n#inclure<maths.eh>\nfonction principal() { afficher MathRacine(-4.0); returner 0; }\n",
    );
    let output = french.run();
    assert_ne!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-R0034"));
}

#[test]
fn advanced_math_abs_minimum_overflow_preserves_output() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("abs-overflow");
    temp.write(
        "main.e",
        r#"@lang en;
#include<math.eh>
function main() {
    define integer min = -2147483648;
    define integer result = 77;
    if (MathTryAbs(min, PointerAddress(result)) != MathOverflow) { return 1; }
    if (result != 77) { return 2; }
    display result;
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "77\n");
}

#[test]
fn math_numerical_contracts_and_edge_cases_hold() {
    if !require_native() {
        return;
    }
    let temp = TempDir::new("numerics");
    temp.write(
        "main.e",
        r#"@lang en;
#include<math.eh>
function main() {
    define decimal pi_expected = 3.1415927410125732;
    define decimal e_expected = 2.7182817459106445;
    if (MathPi != pi_expected) { return 1; }
    if (MathE != e_expected) { return 2; }
    if (MathAbs(MathSqrt(2.0) - 1.4142135) > 0.000001) { return 3; }
    if (MathAbs(MathPow(2.0, 10.0) - 1024.0) > 0.0001) { return 4; }
    if (MathAbs(MathSin(MathPi / 4.0) - 0.70710677) > 0.000001) { return 5; }
    if (MathAbs(MathCos(MathPi / 4.0) - 0.70710677) > 0.000001) { return 6; }
    if (MathAbs(MathLog(MathE) - 1.0) > 0.000001) { return 7; }
    if (MathAbs(MathLog10(1000.0) - 3.0) > 0.00001) { return 8; }
    if (MathAbs(MathExp(1.0) - e_expected) > 0.000001) { return 9; }
    if (MathRound(2.5) != 3.0 or MathRound(-2.5) != -3.0) { return 10; }
    if (MathFloor(-2.7) != -3.0 or MathCeil(-2.7) != -2.0) { return 11; }
    if (MathExp(-200.0) != 0.0) { return 12; }
    if (MathPow(2.0, -200.0) != 0.0) { return 13; }
    define decimal subnormal = MathExp(-88.0);
    if (subnormal <= 0.0 or subnormal >= 0.0000001) { return 14; }

    define decimal result = 77.0;
    if (MathTryPow(0.0, 0.0, PointerAddress(result)) != MathSuccess or result != 1.0) { return 15; }
    if (MathTryPow(0.0, -1.0, PointerAddress(result)) != MathPoleError or result != 1.0) { return 16; }
    if (MathTryPow(-2.0, 3.0, PointerAddress(result)) != MathSuccess or result != -8.0) { return 17; }
    if (MathTryPow(-2.0, 0.5, PointerAddress(result)) != MathDomainError or result != -8.0) { return 18; }
    if (MathTryExp(-200.0, PointerAddress(result)) != MathSuccess or result != 0.0) { return 19; }
    if (MathTryLog(-1.0, PointerAddress(result)) != MathDomainError) { return 20; }
    if (MathTryLog(0.0, PointerAddress(result)) != MathPoleError) { return 21; }
    define MathStatus tan_status = MathTryTan(MathPi / 2.0, PointerAddress(result));
    if (tan_status == MathDomainError) { return 22; }
    display "ok";
    return 0;
}
"#,
    );
    let output = temp.run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
}
