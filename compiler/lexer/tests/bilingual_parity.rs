//! Bilingual parity tests driven by shared fixtures.
//!
//! Every fixture exists twice: an `@lang fr;` file under `fixtures/fr/` and an
//! `@lang en;` file under `fixtures/en/` with the same relative name. The
//! token kinds after the language directive must be identical.

use std::fs;
use std::path::{Path, PathBuf};

use ec_diagnostics::SourceFile;
use ec_lexer::{lex, LanguageMode, TokenKind};

fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/lexer/fixtures")
}

fn kinds_of(relative: &str) -> Vec<TokenKind> {
    let path = fixtures_root().join(relative);
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let source = SourceFile::new(path.display().to_string(), text);
    let output = lex(&source);
    assert!(
        output.diagnostics.is_empty(),
        "unexpected diagnostics for {}: {:?}",
        path.display(),
        output.diagnostics
    );
    output.tokens.into_iter().map(|token| token.kind).collect()
}

fn assert_pair_parity(name: &str) {
    let french = kinds_of(&format!("fr/{name}"));
    let english = kinds_of(&format!("en/{name}"));
    assert_eq!(
        french[0],
        TokenKind::LanguageDirective(LanguageMode::French)
    );
    assert_eq!(
        english[0],
        TokenKind::LanguageDirective(LanguageMode::English)
    );
    assert_eq!(
        french.len(),
        english.len(),
        "fixture `{name}` produces a different number of tokens between modes"
    );
    assert_eq!(
        &french[1..],
        &english[1..],
        "fixture `{name}` is not bilingual-parity clean"
    );
}

#[test]
fn hello_fixtures_have_identical_token_kinds() {
    assert_pair_parity("hello.e");
}

#[test]
fn pointer_fixtures_have_identical_token_kinds() {
    assert_pair_parity("pointers.e");
}

#[test]
fn include_directive_paths_match_across_modes() {
    let french = kinds_of("fr/hello.e");
    let english = kinds_of("en/hello.e");
    let french_include = french
        .iter()
        .find(|kind| matches!(kind, TokenKind::IncludeDirective { .. }))
        .expect("french include directive");
    let english_include = english
        .iter()
        .find(|kind| matches!(kind, TokenKind::IncludeDirective { .. }))
        .expect("english include directive");
    assert_eq!(
        french_include,
        &TokenKind::IncludeDirective {
            path: "lib.eh".to_string()
        }
    );
    assert_eq!(french_include, english_include);
}
