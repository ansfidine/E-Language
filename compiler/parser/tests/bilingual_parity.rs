//! Bilingual parser parity tests driven by shared fixtures.
//!
//! Equivalent French and English fixtures must produce identical canonical
//! ASTs (spans and keyword spellings excluded) and equivalent diagnostics.

use std::fs;
use std::path::{Path, PathBuf};

use ec_diagnostics::SourceFile;
use ec_lexer::lex;
use ec_parser::{parse, ParseOutput};

fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/parser/fixtures")
}

fn parse_file(relative: &str) -> ParseOutput {
    let path = fixtures_root().join(relative);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let source = SourceFile::new(path.display().to_string(), text);
    let lexed = lex(&source);
    assert!(
        lexed.diagnostics.is_empty(),
        "unexpected lexical diagnostics for {}: {:?}",
        path.display(),
        lexed.diagnostics
    );
    parse(
        source.text(),
        lexed.tokens,
        lexed.mode,
        lexed.diagnostic_locale,
    )
}

fn assert_pair_parity(name: &str) {
    let french = parse_file(&format!("fr/{name}"));
    let english = parse_file(&format!("en/{name}"));
    assert!(
        french.diagnostics.is_empty(),
        "French parser diagnostics for {name}: {:?}",
        french.diagnostics
    );
    assert!(
        english.diagnostics.is_empty(),
        "English parser diagnostics for {name}: {:?}",
        english.diagnostics
    );
    assert_eq!(
        french.program.canonical(),
        english.program.canonical(),
        "fixture `{name}` does not have a bilingual-parity AST"
    );
}

fn codes(output: &ParseOutput) -> Vec<&'static str> {
    output.diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn hello_fixtures_have_identical_ast() {
    assert_pair_parity("hello.e");
}

#[test]
fn feature_fixtures_have_identical_ast() {
    assert_pair_parity("features.e");
}

#[test]
fn pointer_fixtures_have_identical_ast() {
    assert_pair_parity("pointers.e");
}

#[test]
fn control_flow_fixtures_have_identical_ast() {
    assert_pair_parity("control_flow.e");
}

#[test]
fn aggregate_fixtures_have_identical_ast() {
    assert_pair_parity("aggregates.e");
}

#[test]
fn simplified_loop_fixtures_have_identical_ast() {
    assert_pair_parity("simplified_loops.e");
}

#[test]
fn aggregate_abi_fixtures_have_identical_ast() {
    assert_pair_parity("aggregate_abi.e");
}

#[test]
fn header_free_hello_has_no_include_and_identical_ast() {
    let french = parse_file("fr/header_free_hello.e");
    let english = parse_file("en/header_free_hello.e");
    assert!(french.diagnostics.is_empty());
    assert!(english.diagnostics.is_empty());
    assert_eq!(french.program.canonical(), english.program.canonical());
    assert!(!french.program.canonical().contains("(include"));
    assert!(!english.program.canonical().contains("(include"));
}

#[test]
fn invalid_pairs_have_equivalent_diagnostics() {
    let french = parse_file("invalid/missing_semicolon_fr.e");
    let english = parse_file("invalid/missing_semicolon_en.e");
    assert_eq!(codes(&french), codes(&english));
    assert_eq!(codes(&french), vec!["E-P0001"]);
    assert!(!french.program.canonical().is_empty());
    assert!(!english.program.canonical().is_empty());
}
