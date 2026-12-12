//! CLI integration tests for the `ec` binary.

use std::path::PathBuf;
use std::process::Command;

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn fixture(relative: &str) -> PathBuf {
    repo_root().join(relative)
}

#[test]
fn version_prints_package_version() {
    let output = ec().arg("--version").output().expect("run ec");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), format!("ec {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_exits_zero_and_mentions_usage_and_diag_lang() {
    let output = ec().arg("--help").output().expect("run ec");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage"));
    assert!(stdout.contains("--diag-lang"));
    assert!(stdout.contains("EC (Easy C)"));
}

#[test]
fn check_accepts_french_reference_example() {
    let file = fixture("examples/fr/hello.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("[fr]"));
    assert!(stdout.contains("syntax"));
}

#[test]
fn check_accepts_english_reference_example() {
    let file = fixture("examples/en/hello.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("[en]"));
}

#[test]
fn check_reports_missing_directive_in_english_by_default() {
    let file = fixture("tests/lexer/fixtures/invalid/missing_directive.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-L0001"));
    assert!(stderr.contains("missing language directive"));
}

#[test]
fn diag_lang_option_localizes_missing_directive() {
    let file = fixture("tests/lexer/fixtures/invalid/missing_directive.e");
    let output = ec()
        .arg("check")
        .arg(file)
        .args(["--diag-lang", "fr"])
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-L0001"));
    assert!(stderr.contains("directive de langue manquante"));
}

#[test]
fn french_sources_report_french_diagnostics() {
    let file = fixture("tests/lexer/fixtures/invalid/unknown_character_fr.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-L0100"));
    assert!(stderr.contains("caractère inattendu"));
}

#[test]
fn english_sources_report_english_diagnostics() {
    let file = fixture("tests/lexer/fixtures/invalid/unknown_character_en.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-L0100"));
    assert!(stderr.contains("unexpected character"));
}

#[test]
fn equivalent_invalid_programs_have_the_same_exit_status_and_code() {
    let french = ec()
        .arg("check")
        .arg(fixture(
            "tests/lexer/fixtures/invalid/unknown_character_fr.e",
        ))
        .output()
        .expect("run ec");
    let english = ec()
        .arg("check")
        .arg(fixture(
            "tests/lexer/fixtures/invalid/unknown_character_en.e",
        ))
        .output()
        .expect("run ec");
    assert_eq!(french.status.code(), english.status.code());
    assert_eq!(french.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&french.stderr).contains("E-L0100"));
    assert!(String::from_utf8_lossy(&english.stderr).contains("E-L0100"));
}

#[test]
fn invalid_utf8_source_is_a_source_error() {
    let file = fixture("tests/lexer/fixtures/invalid/invalid_utf8.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-L0004"));
    assert!(stderr.contains("UTF-8"));
    assert!(!stderr.contains("cannot read"));
}

#[test]
fn invalid_utf8_source_uses_explicit_diagnostic_locale() {
    let file = fixture("tests/lexer/fixtures/invalid/invalid_utf8.e");
    let output = ec()
        .arg("check")
        .arg(file)
        .args(["--diag-lang", "fr"])
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8 valide"));
}

#[test]
fn invalid_diag_lang_option_exits_two() {
    let file = fixture("examples/fr/hello.e");
    let output = ec()
        .arg("check")
        .arg(file)
        .args(["--diag-lang", "de"])
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid diagnostic language"));
}

#[test]
fn check_reports_parser_error_in_french() {
    let file = fixture("tests/parser/fixtures/invalid/missing_semicolon_fr.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-P0001"));
    assert!(stderr.contains("attendu `;`"));
}

#[test]
fn check_reports_parser_error_in_english() {
    let file = fixture("tests/parser/fixtures/invalid/missing_semicolon_en.e");
    let output = ec().arg("check").arg(file).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-P0001"));
    assert!(stderr.contains("expected `;`"));
}

#[test]
fn equivalent_parser_errors_share_code_and_exit_status() {
    let french = ec()
        .arg("check")
        .arg(fixture(
            "tests/parser/fixtures/invalid/missing_semicolon_fr.e",
        ))
        .output()
        .expect("run ec");
    let english = ec()
        .arg("check")
        .arg(fixture(
            "tests/parser/fixtures/invalid/missing_semicolon_en.e",
        ))
        .output()
        .expect("run ec");
    assert_eq!(french.status.code(), Some(1));
    assert_eq!(french.status.code(), english.status.code());
    assert!(String::from_utf8_lossy(&french.stderr).contains("E-P0001"));
    assert!(String::from_utf8_lossy(&english.stderr).contains("E-P0001"));
}

#[test]
fn file_writing_is_rejected_with_localized_diagnostic() {
    let french = ec()
        .arg("check")
        .arg(fixture("tests/parser/fixtures/invalid/file_write_fr.e"))
        .output()
        .expect("run ec");
    assert_eq!(french.status.code(), Some(1));
    let french_stderr = String::from_utf8_lossy(&french.stderr);
    assert!(french_stderr.contains("E-P0109"));
    assert!(french_stderr.contains("écriture de fichiers"));
    assert!(french_stderr.contains("ecrire"));

    let english = ec()
        .arg("check")
        .arg(fixture("tests/parser/fixtures/invalid/file_write_en.e"))
        .output()
        .expect("run ec");
    assert_eq!(english.status.code(), Some(1));
    let english_stderr = String::from_utf8_lossy(&english.stderr);
    assert!(english_stderr.contains("E-P0109"));
    assert!(english_stderr.contains("file writing"));
    assert!(english_stderr.contains("write"));
}

#[test]
fn semantic_undefined_identifier_is_localized() {
    let french = ec()
        .arg("check")
        .arg(fixture("tests/semantic/fixtures/invalid/undefined_fr.e"))
        .output()
        .expect("run ec");
    assert_eq!(french.status.code(), Some(1));
    let french_stderr = String::from_utf8_lossy(&french.stderr);
    assert!(french_stderr.contains("E-S0002"));
    assert!(french_stderr.contains("non défini"));

    let english = ec()
        .arg("check")
        .arg(fixture("tests/semantic/fixtures/invalid/undefined_en.e"))
        .output()
        .expect("run ec");
    assert_eq!(english.status.code(), Some(1));
    let english_stderr = String::from_utf8_lossy(&english.stderr);
    assert!(english_stderr.contains("E-S0002"));
    assert!(english_stderr.contains("undefined identifier"));
}

#[test]
fn semantic_duplicate_declaration_is_reported() {
    let output = ec()
        .arg("check")
        .arg(fixture("tests/semantic/fixtures/invalid/duplicate_en.e"))
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("E-S0001"));
    assert!(stderr.contains("duplicate variable"));
}

#[test]
fn semantic_type_errors_are_localized() {
    let french = ec()
        .arg("check")
        .arg(fixture("tests/semantic/fixtures/invalid/type_error_fr.e"))
        .output()
        .expect("run ec");
    assert_eq!(french.status.code(), Some(1));
    let french_stderr = String::from_utf8_lossy(&french.stderr);
    assert!(french_stderr.contains("E-T0002"));
    assert!(french_stderr.contains("impossible d'utiliser"));

    let english = ec()
        .arg("check")
        .arg(fixture("tests/semantic/fixtures/invalid/type_error_en.e"))
        .output()
        .expect("run ec");
    assert_eq!(english.status.code(), Some(1));
    let english_stderr = String::from_utf8_lossy(&english.stderr);
    assert!(english_stderr.contains("E-T0002"));
    assert!(english_stderr.contains("cannot use a value"));
}

#[test]
fn check_accepts_primitive_type_examples() {
    for relative in ["examples/fr/types.e", "examples/en/types.e"] {
        let output = ec()
            .arg("check")
            .arg(fixture(relative))
            .output()
            .expect("run ec");
        assert!(
            output.status.success(),
            "{} stderr: {}",
            relative,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn check_accepts_function_call_examples() {
    for relative in ["examples/fr/functions.e", "examples/en/functions.e"] {
        let output = ec()
            .arg("check")
            .arg(fixture(relative))
            .output()
            .expect("run ec");
        assert!(
            output.status.success(),
            "{} stderr: {}",
            relative,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn check_accepts_executable_arithmetic_examples() {
    for relative in ["examples/fr/arithmetic.e", "examples/en/arithmetic.e"] {
        let output = ec()
            .arg("check")
            .arg(fixture(relative))
            .output()
            .expect("run ec");
        assert!(
            output.status.success(),
            "{} stderr: {}",
            relative,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn unresolved_includes_make_the_check_explicitly_partial() {
    let output = ec()
        .arg("check")
        .arg(fixture("tests/parser/fixtures/fr/hello.e"))
        .output()
        .expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("include(s) unresolved"));
}

#[test]
fn check_missing_file_exits_two() {
    let output = ec()
        .arg("check")
        .arg("definitely-not-a-real-file.e")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn unknown_command_exits_two() {
    let output = ec().arg("frobnicate").output().expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn no_arguments_exits_two() {
    let output = ec().output().expect("run ec");
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn check_accepts_library_sources_without_an_entry_point() {
    for relative in [
        "tests/semantic/fixtures/valid/library_en.e",
        "tests/semantic/fixtures/valid/library_fr.e",
    ] {
        let output = ec()
            .arg("check")
            .arg(fixture(relative))
            .output()
            .expect("run ec");
        assert!(
            output.status.success(),
            "{} stderr: {}",
            relative,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn translate_requires_c_target_and_emits_c17_for_hello() {
    let missing_target = ec()
        .arg("translate")
        .arg(fixture("examples/en/hello.e"))
        .output()
        .expect("run ec");
    assert_eq!(missing_target.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing_target.stderr).contains("--to c"));

    let wrong_target = ec()
        .arg("translate")
        .arg(fixture("examples/en/hello.e"))
        .arg("--to")
        .arg("rust")
        .output()
        .expect("run ec");
    assert_eq!(wrong_target.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&wrong_target.stderr).contains("unsupported"));

    let output = ec()
        .arg("translate")
        .arg(fixture("examples/en/hello.e"))
        .arg("--to")
        .arg("c")
        .output()
        .expect("run ec");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("int main(void)"));
    assert!(stdout.contains("#line"));
}

#[test]
fn run_rejects_build_only_options() {
    let output = ec()
        .arg("run")
        .arg(fixture("examples/en/hello.e"))
        .arg("--keep-c")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown option"));
}

struct TempWorkspace {
    path: PathBuf,
}

impl TempWorkspace {
    fn new(label: &str) -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("ec-cli-{label}-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create workspace");
        Self { path }
    }

    fn source(&self, name: &str) -> PathBuf {
        let path = self.path.join(name);
        std::fs::write(
            &path,
            "@lang en;\nfunction main() { display \"safe\"; return 0; }\n",
        )
        .expect("write source");
        path
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn translate_refuses_to_overwrite_the_input_source() {
    let workspace = TempWorkspace::new("source-translate");
    let source = workspace.source("hello.e");
    let before = std::fs::read(&source).expect("read source");
    let output = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&source)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refusing to overwrite"));
    assert_eq!(std::fs::read(&source).expect("read source"), before);
}

#[test]
fn build_refuses_to_overwrite_the_input_source() {
    let workspace = TempWorkspace::new("source-build");
    let source = workspace.source("hello.e");
    let before = std::fs::read(&source).expect("read source");
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&source)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("refusing to overwrite"));
    assert_eq!(std::fs::read(&source).expect("read source"), before);
}

#[test]
fn keep_c_refuses_a_generated_c_path_that_is_the_source() {
    let workspace = TempWorkspace::new("source-keep-c");
    let source = workspace.source("program.e");
    let before = std::fs::read(&source).expect("read source");
    // Make the generated C destination an alias of the valid `.e` source.
    // Symbolic-link creation can require privileges on Windows; when it is
    // unavailable, exercise the portable root-extension rejection instead.
    let alias = workspace.path.join("program.c");
    let linked = create_file_symlink(&source, &alias).is_ok();
    let input = if linked { alias } else { source.clone() };
    let output = ec()
        .arg("build")
        .arg(&input)
        .arg("-o")
        .arg(workspace.path.join("program"))
        .arg("--keep-c")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    if linked {
        assert!(stderr.contains("refusing to overwrite"), "{stderr}");
    } else {
        assert!(stderr.contains("must use the `.e` extension"), "{stderr}");
    }
    assert_eq!(std::fs::read(&source).expect("read source"), before);
}

#[cfg(unix)]
fn create_file_symlink(source: &std::path::Path, alias: &std::path::Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(source, alias)
}

#[cfg(windows)]
fn create_file_symlink(source: &std::path::Path, alias: &std::path::Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_file(source, alias)
}

#[test]
fn build_and_translate_reject_directory_outputs() {
    let workspace = TempWorkspace::new("directory-output");
    let source = workspace.source("hello.e");
    let directory = workspace.path.join("output-dir");
    std::fs::create_dir_all(&directory).expect("create output dir");

    let build = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&directory)
        .output()
        .expect("run ec");
    assert_eq!(build.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&build.stderr).contains("is a directory"));

    let translate = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&directory)
        .output()
        .expect("run ec");
    assert_eq!(translate.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&translate.stderr).contains("is a directory"));
}

#[cfg(unix)]
#[test]
fn source_protection_handles_relative_absolute_symlink_and_hardlink_aliases() {
    use std::os::unix::fs::symlink;

    let workspace = TempWorkspace::new("aliases");
    let source = workspace.source("hello.e");
    let before = std::fs::read(&source).expect("read source");

    // Absolute output alias for a relative source argument.
    let absolute = std::fs::canonicalize(&source).expect("canonical source");
    let output = ec()
        .current_dir(&workspace.path)
        .arg("build")
        .arg("hello.e")
        .arg("-o")
        .arg(&absolute)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));

    let symlink_path = workspace.path.join("alias.e");
    symlink(&source, &symlink_path).expect("create symlink");
    let output = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&symlink_path)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));

    let hardlink_path = workspace.path.join("hard.e");
    std::fs::hard_link(&source, &hardlink_path).expect("create hard link");
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&hardlink_path)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));

    assert_eq!(std::fs::read(&source).expect("read source"), before);
}

#[test]
fn keep_c_rejects_executable_and_c_path_collision() {
    let workspace = TempWorkspace::new("keep-c-collision");
    let source = workspace.source("hello.e");
    let destination = workspace.path.join("program.c");
    let output = ec()
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&destination)
        .arg("--keep-c")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(2));
    assert!(!destination.exists());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("collides"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn failed_translation_preserves_an_existing_output_file() {
    let workspace = TempWorkspace::new("translate-preserve");
    let source = workspace.path.join("include.e");
    std::fs::write(
        &source,
        "@lang en;\n#include<missing.eh>\nfunction main() { return 0; }\n",
    )
    .expect("write source");
    let destination = workspace.path.join("existing.c");
    std::fs::write(&destination, b"ORIGINAL-C").expect("seed output");
    let output = ec()
        .arg("translate")
        .arg(&source)
        .arg("--to")
        .arg("c")
        .arg("-o")
        .arg(&destination)
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        std::fs::read(&destination).expect("read output"),
        b"ORIGINAL-C"
    );
}

#[test]
fn check_accepts_control_flow_examples() {
    for relative in [
        "examples/en/factorial.e",
        "examples/fr/factorial.e",
        "examples/en/fibonacci.e",
        "examples/fr/fibonacci.e",
        "examples/en/control_flow.e",
        "examples/fr/control_flow.e",
    ] {
        let output = ec()
            .arg("check")
            .arg(fixture(relative))
            .output()
            .expect("run ec");
        assert!(
            output.status.success(),
            "{} stderr: {}",
            relative,
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn semantic_control_flow_errors_are_localized() {
    let workspace = TempWorkspace::new("control-flow-errors");
    let numeric = workspace.path.join("numeric.e");
    std::fs::write(
        &numeric,
        "@lang en;\nfunction main() { if (19) { display 1; } return 0; }\n",
    )
    .expect("write numeric condition");
    let output = ec().arg("check").arg(&numeric).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-T0020"));

    let outside = workspace.path.join("outside.e");
    std::fs::write(
        &outside,
        "@lang fr;\nfonction principal() { arreter; returner 0; }\n",
    )
    .expect("write loop control");
    let output = ec().arg("check").arg(&outside).output().expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("E-T0021"));
}
