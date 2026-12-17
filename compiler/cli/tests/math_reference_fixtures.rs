//! Structural validation for DO025 executable mathematical fixtures.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/research/do025_math_reference_fixtures.tsv")
}

#[test]
fn high_precision_math_fixtures_cover_operations_policies_and_provenance() {
    let text = fs::read_to_string(fixture_path()).expect("fixture file");
    assert!(text.contains("Python decimal precision=80"));
    assert!(text.contains("ROUND_HALF_EVEN"));
    assert!(text.contains("exact-input decoding"));
    assert!(text.contains("not a demonstrated MPFR equivalence"));
    let mut operations = HashSet::new();
    let mut rows = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "malformed fixture row: {line}");
        operations.insert(fields[0]);
        for field in [fields[1], fields[2], fields[3]] {
            if field != "-" {
                assert_eq!(field.len(), 10, "bit field: {line}");
                assert!(field.starts_with("0x"));
            }
        }
        assert!(
            ["0", "1", "2", "3", "4", "-"].contains(&fields[4]),
            "status: {line}"
        );
        assert!(
            [
                "exact_i32",
                "exact_bits",
                "f32_ulp1",
                "f32_ulp4",
                "f32_ulp8",
                "none",
                "runtime"
            ]
            .contains(&fields[5]),
            "comparison policy: {line}"
        );
        assert!(
            ["unchanged", "n/a"].contains(&fields[6]),
            "preservation policy: {line}"
        );
        assert!(!fields[7].trim().is_empty(), "empty provenance: {line}");
        rows += 1;
    }
    assert!(rows >= 30);
    for required in [
        "abs_i32",
        "min_i32",
        "max_i32",
        "round",
        "floor",
        "ceil",
        "sqrt",
        "pow",
        "sin",
        "cos",
        "tan",
        "log",
        "log10",
        "exp",
        "constant",
        "constant_e",
    ] {
        assert!(operations.contains(required), "missing {required}");
    }
    assert!(text.contains("signed-min overflow"));
    assert!(text.contains("log(+0) pole"));
    assert!(text.contains("exp(+infinity) invalid"));
    assert!(text.contains("(-0)^3 -> -0 IEEE"));
    assert!(text.contains("f32_ulp8"));
}
