//! Executable documentation manifest validation and execution.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

#[derive(Debug, Clone)]
struct Example {
    id: String,
    documentation: String,
    classification: String,
    mode: String,
    root: String,
    files: Vec<String>,
    stdout: String,
    error: String,
    c17: String,
    c17_reason: String,
    profiles: Vec<String>,
}

const CLASSIFICATIONS: &[&str] = &["runnable", "multi-file", "compile-only", "diagnostic"];

fn parse_manifest_text(text: &str) -> Result<Vec<Example>, String> {
    let mut examples = Vec::new();
    let mut identities = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 11 {
            return Err(format!(
                "line {}: expected 11 fields, found {}",
                index + 1,
                fields.len()
            ));
        }
        if !identities.insert(fields[0].to_string()) {
            return Err(format!(
                "line {}: duplicate example id `{}`",
                index + 1,
                fields[0]
            ));
        }
        if !CLASSIFICATIONS.contains(&fields[2]) {
            return Err(format!(
                "line {}: unsupported classification `{}`",
                index + 1,
                fields[2]
            ));
        }
        if !matches!(fields[3], "fr" | "en") {
            return Err(format!("line {}: invalid mode `{}`", index + 1, fields[3]));
        }
        let files: Vec<String> = if fields[5].is_empty() {
            Vec::new()
        } else {
            fields[5].split(',').map(str::to_string).collect()
        };
        let profiles: Vec<String> = if fields[10].is_empty() {
            Vec::new()
        } else {
            fields[10].split(',').map(str::to_string).collect()
        };
        examples.push(Example {
            id: fields[0].to_string(),
            documentation: fields[1].to_string(),
            classification: fields[2].to_string(),
            mode: fields[3].to_string(),
            root: fields[4].to_string(),
            files,
            stdout: fields[6].replace("\\n", "\n"),
            error: fields[7].to_string(),
            c17: fields[8].to_string(),
            c17_reason: fields[9].to_string(),
            profiles,
        });
    }
    if examples.is_empty() {
        return Err("manifest contains no examples".to_string());
    }
    Ok(examples)
}

fn source_mode(path: &Path) -> Result<String, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read `{}`: {error}", path.display()))?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("@lang ") {
            let mode = rest.trim_end_matches(';').trim();
            if matches!(mode, "fr" | "en") {
                return Ok(mode.to_string());
            }
            return Err(format!("invalid @lang directive `{line}`"));
        }
    }
    Err(format!("`{}` has no @lang directive", path.display()))
}

fn validate_example(example: &Example, root: &Path) -> Result<(), String> {
    if example.classification == "diagnostic" && !example.error.starts_with("E-") {
        return Err(format!(
            "{}: diagnostic example needs an E- code",
            example.id
        ));
    }
    if example.documentation.is_empty() || example.root.is_empty() {
        return Err(format!("{}: empty documentation or root", example.id));
    }
    let documentation = root.join(&example.documentation);
    if !documentation.is_file() {
        return Err(format!("{}: documentation path does not exist", example.id));
    }
    let documented = fs::read_to_string(&documentation)
        .map_err(|error| format!("{}: read documentation: {error}", example.id))?;
    let marker = format!("<!-- verified-example: {} -->", example.id);
    if !documented.contains(&marker) {
        return Err(format!(
            "{}: documentation is missing `{marker}`",
            example.id
        ));
    }
    if example.files.is_empty() {
        return Err(format!("{}: no canonical files", example.id));
    }
    if !root.join(&example.root).is_file() {
        return Err(format!(
            "{}: missing source file `{}`",
            example.id, example.root
        ));
    }
    let mut root_modes = Vec::new();
    for file in &example.files {
        let path = root.join(file);
        if !path.is_file() {
            return Err(format!("{}: missing source file `{file}`", example.id));
        }
        let mode = source_mode(&path)?;
        if file == &example.root {
            root_modes.push(mode);
        }
    }
    if root_modes.first().map(String::as_str) != Some(example.mode.as_str()) {
        return Err(format!(
            "{}: root language directive does not match `{}`",
            example.id, example.mode
        ));
    }
    if !example.files.contains(&example.root) {
        return Err(format!(
            "{}: root is not listed in project files",
            example.id
        ));
    }
    if example.classification == "multi-file" && example.files.len() < 2 {
        return Err(format!(
            "{}: multi-file example has fewer than two files",
            example.id
        ));
    }
    if matches!(example.classification.as_str(), "runnable" | "multi-file")
        && example.profiles.is_empty()
    {
        return Err(format!(
            "{}: runnable example has no execution profiles",
            example.id
        ));
    }
    let mut seen_profiles = HashSet::new();
    for profile in &example.profiles {
        if !matches!(profile.as_str(), "debug" | "release") {
            return Err(format!("{}: unsupported profile `{profile}`", example.id));
        }
        if !seen_profiles.insert(profile) {
            return Err(format!("{}: duplicate profile `{profile}`", example.id));
        }
    }
    if matches!(example.classification.as_str(), "runnable" | "multi-file")
        && example.stdout.is_empty()
    {
        return Err(format!("{}: expected output is empty", example.id));
    }
    if example.classification == "diagnostic" && !example.error.starts_with("E-") {
        return Err(format!(
            "{}: diagnostic example needs an E- code",
            example.id
        ));
    }
    if example.c17.is_empty() {
        if example.c17_reason.is_empty() || example.c17_reason == "-" {
            return Err(format!("{}: missing C17 reference reason", example.id));
        }
    } else if !root.join(&example.c17).exists() {
        return Err(format!("{}: C17 reference does not exist", example.id));
    }
    Ok(())
}

fn load_and_validate(root: &Path) -> Result<Vec<Example>, String> {
    let text = fs::read_to_string(root.join("tests/documentation/examples.tsv"))
        .map_err(|error| format!("read manifest: {error}"))?;
    let examples = parse_manifest_text(&text)?;
    for example in &examples {
        validate_example(example, root)?;
    }
    Ok(examples)
}

fn expected_output(example: &Example, actual: &str) -> Result<(), String> {
    if actual == example.stdout {
        Ok(())
    } else {
        Err(format!(
            "{}: expected {:?}, got {:?}",
            example.id, example.stdout, actual
        ))
    }
}

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn run_example(example: &Example, profile: &str) -> Output {
    let working = std::env::temp_dir().join(format!(
        "ec-doc-{}-{}-{profile}",
        example.id,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&working);
    fs::create_dir_all(&working).expect("documentation working directory");
    let output = ec()
        .arg("run")
        .arg(repo_root().join(&example.root))
        .arg(format!("--{profile}"))
        .current_dir(&working)
        .output()
        .unwrap_or_else(|error| panic!("{} run {profile}: {error}", example.id));
    let _ = fs::remove_dir_all(&working);
    output
}

#[test]
fn manifest_is_valid_and_unique() {
    load_and_validate(&repo_root()).expect("documentation manifest");
}

#[test]
fn documented_complete_examples_execute_and_match_output() {
    let examples = load_and_validate(&repo_root()).expect("documentation manifest");
    for example in &examples {
        if matches!(example.classification.as_str(), "runnable" | "multi-file") {
            for profile in &example.profiles {
                let output = run_example(example, profile);
                assert!(
                    output.status.success(),
                    "{} ({profile}) failed:\n{}",
                    example.id,
                    String::from_utf8_lossy(&output.stderr)
                );
                let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
                expected_output(example, &stdout)
                    .unwrap_or_else(|error| panic!("{error} ({profile})"));
                assert!(
                    output.stderr.is_empty(),
                    "{} ({profile}) stderr: {}",
                    example.id,
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        } else if example.classification == "compile-only" {
            let output = ec()
                .arg("check")
                .arg(repo_root().join(&example.root))
                .output()
                .expect("check documentation example");
            assert!(
                output.status.success(),
                "{} compile-only failed",
                example.id
            );
        } else if example.classification == "diagnostic" {
            let output = ec()
                .arg("check")
                .arg(repo_root().join(&example.root))
                .output()
                .expect("check diagnostic example");
            assert!(
                !output.status.success(),
                "{} diagnostic succeeded",
                example.id
            );
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(&example.error),
                "{} expected {}",
                example.id,
                example.error
            );
        }
    }
}

#[test]
fn malformed_documentation_manifests_are_rejected() {
    let root = repo_root();
    let valid =
        fs::read_to_string(root.join("tests/documentation/examples.tsv")).expect("manifest");
    let first = valid
        .lines()
        .find(|line| line.starts_with("dyn-fr\t"))
        .expect("dyn-fr line");
    let replace_field = |index: usize, value: &str| {
        let mut fields: Vec<String> = first.split('\t').map(str::to_string).collect();
        fields[index] = value.to_string();
        let mut manifest = valid.clone();
        manifest = manifest.replace(first, &fields.join("\t"));
        manifest
    };
    let cases = [
        (format!("{valid}\n{first}\n"), "duplicate example id"),
        (replace_field(10, ""), "no execution profiles"),
        (
            replace_field(4, "examples/fr/missing.e"),
            "missing source file",
        ),
        (replace_field(3, "en"), "language directive"),
        (replace_field(10, "debug,fast"), "unsupported profile"),
        (replace_field(0, "not-marked"), "documentation is missing"),
    ];
    for (index, (manifest, expected)) in cases.into_iter().enumerate() {
        let error = parse_manifest_text(&manifest)
            .and_then(|examples| {
                for example in &examples {
                    validate_example(example, &root)?;
                }
                Ok(())
            })
            .expect_err(&format!("case {index} must fail"));
        assert!(
            error.contains(expected),
            "case {index}: expected `{expected}`, got `{error}`"
        );
    }

    let no_c17_fields: Vec<String> = first.split('\t').map(str::to_string).collect();
    let mut no_c17 = no_c17_fields.clone();
    no_c17[8] = String::new();
    no_c17[9] = String::new();
    let no_c17_manifest = valid.replace(first, &no_c17.join("\t"));
    let error = parse_manifest_text(&no_c17_manifest)
        .and_then(|examples| {
            let example = examples
                .iter()
                .find(|example| example.id == "dyn-fr")
                .ok_or_else(|| "missing dyn-fr manifest entry".to_string())?;
            validate_example(example, &root)
        })
        .expect_err("missing C17 reference");
    assert!(error.contains("C17 reference reason"), "{error}");

    let example = load_and_validate(&root)
        .expect("manifest")
        .into_iter()
        .find(|example| example.id == "dyn-en")
        .expect("dyn-en");
    assert!(expected_output(&example, "wrong\n").is_err());

    let diagnostic = [
        "bad-diagnostic",
        "docs/specification/DYNAMIC_ARRAYS.md",
        "diagnostic",
        "en",
        "examples/en/stabilized_collection.e",
        "examples/en/stabilized_collection.e",
        "",
        "",
        "examples/reference/c17/stabilized_collection.c",
        "Complete C17 equivalent",
        "",
    ]
    .join("\t");
    let error = parse_manifest_text(&diagnostic)
        .and_then(|examples| validate_example(&examples[0], &root))
        .expect_err("diagnostic without code");
    assert!(error.contains("E- code"), "{error}");
}

fn validate_calculation_guide_links(guide: &str, examples: &[Example]) -> Result<(), String> {
    for id in ["calc-fr", "calc-en"] {
        let example = examples
            .iter()
            .find(|example| example.id == id)
            .ok_or_else(|| format!("{id}: missing executable manifest entry"))?;
        if example.documentation != "docs/development/MODULAR_PROGRAMMING.md" {
            return Err(format!("{id}: calculation guide association changed"));
        }
        if example.c17 != "examples/reference/c17/modular/calculation" {
            return Err(format!("{id}: C17 reference association changed"));
        }
        let start = format!("<!-- verified-links: {id} -->");
        let end = format!("<!-- /verified-links: {id} -->");
        let block = guide
            .split_once(&start)
            .ok_or_else(|| format!("{id}: missing verified link section"))?
            .1
            .split_once(&end)
            .ok_or_else(|| format!("{id}: unterminated verified link section"))?
            .0;
        let mut expected: HashSet<String> = example
            .files
            .iter()
            .map(|path| format!("../../{path}"))
            .collect();
        for name in ["calculation.h", "calculation.c", "main.c"] {
            expected.insert(format!("../../{}/{name}", example.c17));
        }
        let mut actual = HashSet::new();
        for line in block.lines().map(str::trim).filter(|line| !line.is_empty()) {
            if !line.starts_with("- [") {
                return Err(format!(
                    "{id}: unexpected content in canonical link section"
                ));
            }
            let (_, target) = line
                .split_once("](")
                .ok_or_else(|| format!("{id}: malformed Markdown source link"))?;
            let target = target
                .strip_suffix(')')
                .ok_or_else(|| format!("{id}: malformed Markdown link target"))?;
            if !expected.contains(target) {
                return Err(format!("{id}: unverified source link: {target}"));
            }
            if !actual.insert(target.to_string()) {
                return Err(format!("{id}: duplicate source link: {target}"));
            }
        }
        if actual != expected {
            return Err(format!("{id}: missing verified source or C17 links"));
        }
    }
    Ok(())
}

#[test]
fn calculation_walkthrough_links_match_executed_files() {
    let root = repo_root();
    let examples = load_and_validate(&root).expect("documentation manifest");
    let guide = fs::read_to_string(root.join("docs/development/MODULAR_PROGRAMMING.md"))
        .expect("modular programming guide");
    validate_calculation_guide_links(&guide, &examples)
        .expect("calculation links must match the exact tested source files");
}

#[test]
fn calculation_walkthrough_link_drift_is_rejected() {
    let root = repo_root();
    let examples = load_and_validate(&root).expect("documentation manifest");
    let guide = fs::read_to_string(root.join("docs/development/MODULAR_PROGRAMMING.md"))
        .expect("modular programming guide");
    validate_calculation_guide_links(&guide, &examples).expect("unmodified guide");

    let english_entry = "../../examples/modular/en/calculation/main.e";
    let french_entry = "../../examples/modular/fr/calcul/principal.e";
    let c17_header = "../../examples/reference/c17/modular/calculation/calculation.h";
    let wrong_c17_header = "../../examples/reference/c17/modular/storage/storage.h";
    let cases = [
        ("wrong existing language source", guide.replacen(english_entry, french_entry, 1)),
        ("missing source link", guide.replacen(
            "- [English entry point — main.e](../../examples/modular/en/calculation/main.e)\n",
            "",
            1,
        )),
        ("wrong existing C17 source", guide.replacen(c17_header, wrong_c17_header, 1)),
        ("missing verified section", guide.replacen(
            "<!-- verified-links: calc-fr -->",
            "",
            1,
        )),
        ("unexpected source link", guide.replacen(
            "<!-- /verified-links: calc-en -->",
            "- [Unverified](../../examples/modular/fr/calcul/principal.e)\n<!-- /verified-links: calc-en -->",
            1,
        )),
    ];
    for (label, changed) in cases {
        assert_ne!(
            changed, guide,
            "{label}: test mutation must change the guide"
        );
        assert!(
            validate_calculation_guide_links(&changed, &examples).is_err(),
            "{label}: documentation link drift was accepted"
        );
    }
}
