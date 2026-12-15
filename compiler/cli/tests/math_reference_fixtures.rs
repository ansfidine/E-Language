//! Structural validation for DO024 high-precision mathematical fixtures.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/research/do024_math_reference_fixtures.tsv")
}

#[test]
fn high_precision_math_fixtures_cover_required_operations_and_provenance() {
    let text = fs::read_to_string(fixture_path()).expect("fixture file");
    assert!(text.contains("Python decimal precision=80"));
    assert!(text.contains("ROUND_HALF_EVEN"));
    assert!(text.contains("direct binary32 conversion"));
    let mut operations = HashSet::new();
    let mut rows = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 6, "malformed fixture row: {line}");
        operations.insert(fields[0]);
        if fields[3] != "-" {
            assert_eq!(fields[3].len(), 10, "expected bits: {line}");
            assert!(fields[3].starts_with("0x"));
        }
        if fields[1] != "-" {
            assert_eq!(fields[1].len(), 10, "input bits: {line}");
            assert!(fields[1].starts_with("0x"));
        }
        if fields[2] != "-" {
            assert_eq!(fields[2].len(), 10, "second input bits: {line}");
            assert!(fields[2].starts_with("0x"));
        }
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
}
