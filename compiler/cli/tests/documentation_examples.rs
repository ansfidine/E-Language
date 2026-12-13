//! Executable documentation manifest validation and execution.
//!
//! The manifest is authoritative: documentation markers, canonical source
//! containment, expected process output and filesystem artifacts are validated
//! before an example can be considered documented.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ArtifactExpectation {
    Exact(Vec<u8>),
    Empty,
    Absent,
    Length(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InputFixture {
    source: String,
    target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Artifact {
    path: String,
    expected: ArtifactExpectation,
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
    artifacts: Vec<Artifact>,
    inputs: Vec<InputFixture>,
}

#[derive(Debug)]
struct WorkingDirectory {
    path: PathBuf,
}

impl WorkingDirectory {
    fn new(example: &Example, profile: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "ec-doc-{}-{}-{profile}",
            example.id,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("documentation working directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for WorkingDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const CLASSIFICATIONS: &[&str] = &["runnable", "multi-file", "compile-only", "diagnostic"];
const DOCUMENTATION_SCAN_EXCLUSIONS: &[&str] = &["target", ".git", "node_modules", "vendor"];

fn parse_hex(text: &str, example: &str) -> Result<Vec<u8>, String> {
    if text.len() % 2 != 0 {
        return Err(format!("{example}: artifact hex has an odd length"));
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    let characters: Vec<char> = text.chars().collect();
    for pair in characters.chunks_exact(2) {
        let high = pair[0]
            .to_digit(16)
            .ok_or_else(|| format!("{example}: invalid artifact hex digit `{}`", pair[0]))?;
        let low = pair[1]
            .to_digit(16)
            .ok_or_else(|| format!("{example}: invalid artifact hex digit `{}`", pair[1]))?;
        bytes.push((high * 16 + low) as u8);
    }
    Ok(bytes)
}

fn parse_artifacts(field: &str, example: &str) -> Result<Vec<Artifact>, String> {
    if field.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut artifacts = Vec::new();
    let mut paths = HashSet::new();
    for spec in field.split(';') {
        let (path, contract) = spec
            .split_once('=')
            .ok_or_else(|| format!("{example}: malformed artifact specification `{spec}`"))?;
        if path.is_empty() {
            return Err(format!("{example}: artifact path is empty"));
        }
        if !paths.insert(path.to_string()) {
            return Err(format!("{example}: duplicate artifact path `{path}`"));
        }
        let expected = if contract == "empty" {
            ArtifactExpectation::Empty
        } else if contract == "absent" {
            ArtifactExpectation::Absent
        } else if let Some(length) = contract.strip_prefix("length:") {
            let length = length
                .parse::<u64>()
                .map_err(|_| format!("{example}: invalid artifact length `{length}`"))?;
            ArtifactExpectation::Length(length)
        } else if let Some(bytes) = contract.strip_prefix("bytes:") {
            ArtifactExpectation::Exact(parse_hex(bytes, example)?)
        } else {
            return Err(format!(
                "{example}: unsupported artifact contract `{contract}`"
            ));
        };
        validate_relative_components(path)
            .map_err(|error| format!("{example}: artifact `{path}`: {error}"))?;
        artifacts.push(Artifact {
            path: path.to_string(),
            expected,
        });
    }
    Ok(artifacts)
}

fn decode_manifest_escapes(value: &str) -> Result<String, String> {
    let mut output = String::new();
    let mut characters = value.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            output.push(character);
            continue;
        }
        let escaped = characters
            .next()
            .ok_or_else(|| "trailing escape in manifest text".to_string())?;
        match escaped {
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            '0' => output.push('\0'),
            '\\' => output.push('\\'),
            other => return Err(format!("unsupported manifest escape `\\{other}`")),
        }
    }
    Ok(output)
}

fn parse_inputs(field: &str, example: &str) -> Result<Vec<InputFixture>, String> {
    if field.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut inputs = Vec::new();
    let mut targets = HashSet::new();
    for spec in field.split(';') {
        let (source, target) = spec
            .split_once('=')
            .ok_or_else(|| format!("{example}: malformed input fixture `{spec}`"))?;
        if source.is_empty() || target.is_empty() {
            return Err(format!("{example}: input fixture source/target is empty"));
        }
        validate_relative_components(source)
            .map_err(|error| format!("{example}: input source `{source}`: {error}"))?;
        validate_relative_components(target)
            .map_err(|error| format!("{example}: input target `{target}`: {error}"))?;
        if !targets.insert(target.to_string()) {
            return Err(format!("{example}: duplicate input target `{target}`"));
        }
        inputs.push(InputFixture {
            source: source.to_string(),
            target: target.to_string(),
        });
    }
    Ok(inputs)
}

fn parse_manifest_text(text: &str) -> Result<Vec<Example>, String> {
    let mut examples = Vec::new();
    let mut identities = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 13 {
            return Err(format!(
                "line {}: expected 13 fields, found {}",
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
            stdout: decode_manifest_escapes(fields[6])?,
            error: fields[7].to_string(),
            c17: fields[8].to_string(),
            c17_reason: fields[9].to_string(),
            profiles,
            artifacts: parse_artifacts(fields[11], fields[0])?,
            inputs: parse_inputs(fields[12], fields[0])?,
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

fn is_within(root: &Path, candidate: &Path) -> bool {
    let mut root_components = root.components();
    let mut candidate_components = candidate.components();
    loop {
        match (root_components.next(), candidate_components.next()) {
            (None, None) => return true,
            (None, Some(_)) => return true,
            (Some(left), Some(right)) if left == right => {}
            _ => return false,
        }
    }
}

fn validate_relative_components(value: &str) -> Result<PathBuf, String> {
    if value.is_empty() {
        return Err("path is empty".to_string());
    }
    if value.contains('\\') {
        return Err("backslashes are not allowed in repository-relative paths".to_string());
    }
    if value.starts_with("//") {
        return Err("UNC paths are not allowed".to_string());
    }
    let bytes = value.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err("drive-qualified paths are not allowed".to_string());
    }
    let path = Path::new(value);
    if path.is_absolute() {
        return Err("absolute paths are not allowed".to_string());
    }
    for component in path.components() {
        match component {
            Component::Normal(name) if !name.is_empty() => {}
            _ => {
                return Err(format!(
                    "invalid path component in `{value}` (`.`/`..` and roots are not allowed)"
                ))
            }
        }
    }
    Ok(path.to_path_buf())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExpectedKind {
    File,
    Directory,
    FileOrDirectory,
}

fn canonical_contained(root: &Path, value: &str, kind: ExpectedKind) -> Result<PathBuf, String> {
    let relative = validate_relative_components(value)?;
    let candidate = root.join(&relative);
    let canonical = fs::canonicalize(&candidate)
        .map_err(|error| format!("cannot resolve `{value}`: {error}"))?;
    if !is_within(root, &canonical) {
        return Err(format!("`{value}` escapes the repository root"));
    }
    let metadata =
        fs::metadata(&canonical).map_err(|error| format!("cannot inspect `{value}`: {error}"))?;
    let valid = match kind {
        ExpectedKind::File => metadata.is_file(),
        ExpectedKind::Directory => metadata.is_dir(),
        ExpectedKind::FileOrDirectory => metadata.is_file() || metadata.is_dir(),
    };
    if !valid {
        return Err(format!("`{value}` has the wrong file kind"));
    }
    if kind == ExpectedKind::File && canonical == root {
        return Err(format!("`{value}` resolves to the repository root"));
    }
    Ok(canonical)
}

fn validate_artifact_path(working: &Path, value: &str) -> Result<PathBuf, String> {
    let relative = validate_relative_components(value)?;
    let candidate = working.join(&relative);
    if let Some(parent) = candidate.parent() {
        if parent.exists() {
            let canonical_parent = fs::canonicalize(parent)
                .map_err(|error| format!("cannot resolve artifact parent: {error}"))?;
            if !is_within(working, &canonical_parent) {
                return Err(format!(
                    "artifact `{value}` escapes the temporary directory"
                ));
            }
        }
    }
    Ok(candidate)
}

fn verify_artifacts(example: &Example, working: &Path) -> Result<(), String> {
    let canonical_working = fs::canonicalize(working)
        .map_err(|error| format!("cannot resolve temporary directory: {error}"))?;
    for artifact in &example.artifacts {
        let path = validate_artifact_path(&canonical_working, &artifact.path)?;
        let metadata = fs::symlink_metadata(&path);
        match &artifact.expected {
            ArtifactExpectation::Absent => {
                if metadata.is_ok() {
                    return Err(format!(
                        "{}: expected artifact `{}` to be absent",
                        example.id, artifact.path
                    ));
                }
            }
            ArtifactExpectation::Empty => {
                let metadata = metadata.map_err(|error| {
                    format!(
                        "{}: artifact `{}` is missing: {error}",
                        example.id, artifact.path
                    )
                })?;
                if !metadata.file_type().is_file() {
                    return Err(format!(
                        "{}: artifact `{}` is not a regular file",
                        example.id, artifact.path
                    ));
                }
                let canonical = fs::canonicalize(&path)
                    .map_err(|error| format!("{}: artifact resolve: {error}", example.id))?;
                if !is_within(&canonical_working, &canonical) {
                    return Err(format!(
                        "{}: artifact `{}` escapes the temporary directory",
                        example.id, artifact.path
                    ));
                }
                if metadata.len() != 0 {
                    return Err(format!(
                        "{}: artifact `{}` is not empty ({} bytes)",
                        example.id,
                        artifact.path,
                        metadata.len()
                    ));
                }
            }
            ArtifactExpectation::Length(expected) => {
                let metadata = metadata.map_err(|error| {
                    format!(
                        "{}: artifact `{}` is missing: {error}",
                        example.id, artifact.path
                    )
                })?;
                if !metadata.file_type().is_file() {
                    return Err(format!(
                        "{}: artifact `{}` is not a regular file",
                        example.id, artifact.path
                    ));
                }
                let canonical = fs::canonicalize(&path)
                    .map_err(|error| format!("{}: artifact resolve: {error}", example.id))?;
                if !is_within(&canonical_working, &canonical) {
                    return Err(format!(
                        "{}: artifact `{}` escapes the temporary directory",
                        example.id, artifact.path
                    ));
                }
                if metadata.len() != *expected {
                    return Err(format!(
                        "{}: artifact `{}` has {} bytes, expected {}",
                        example.id,
                        artifact.path,
                        metadata.len(),
                        expected
                    ));
                }
            }
            ArtifactExpectation::Exact(expected) => {
                let metadata = metadata.map_err(|error| {
                    format!(
                        "{}: artifact `{}` is missing: {error}",
                        example.id, artifact.path
                    )
                })?;
                if !metadata.file_type().is_file() {
                    return Err(format!(
                        "{}: artifact `{}` is not a regular file",
                        example.id, artifact.path
                    ));
                }
                let canonical = fs::canonicalize(&path)
                    .map_err(|error| format!("{}: artifact resolve: {error}", example.id))?;
                if !is_within(&canonical_working, &canonical) {
                    return Err(format!(
                        "{}: artifact `{}` escapes the temporary directory",
                        example.id, artifact.path
                    ));
                }
                let actual = fs::read(&path)
                    .map_err(|error| format!("{}: read artifact: {error}", example.id))?;
                if actual != *expected {
                    return Err(format!(
                        "{}: artifact `{}` has wrong bytes (got {} bytes, expected {})",
                        example.id,
                        artifact.path,
                        actual.len(),
                        expected.len()
                    ));
                }
            }
        }
    }
    Ok(())
}

fn validate_example(example: &Example, root: &Path) -> Result<(), String> {
    let canonical_root = fs::canonicalize(root)
        .map_err(|error| format!("cannot resolve repository root: {error}"))?;
    if example.classification == "diagnostic" && !example.error.starts_with("E-") {
        return Err(format!(
            "{}: diagnostic example needs an E- code",
            example.id
        ));
    }
    if example.documentation.is_empty() || example.root.is_empty() {
        return Err(format!("{}: empty documentation or root", example.id));
    }
    if !example.documentation.starts_with("docs/") || !example.documentation.ends_with(".md") {
        return Err(format!(
            "{}: documentation must be a Markdown file under docs/",
            example.id
        ));
    }
    let documentation =
        canonical_contained(&canonical_root, &example.documentation, ExpectedKind::File)?;
    if !documentation.starts_with(canonical_root.join("docs")) {
        return Err(format!(
            "{}: documentation is outside the docs tree",
            example.id
        ));
    }
    if example.files.is_empty() {
        return Err(format!("{}: no canonical files", example.id));
    }
    let mut unique_files = HashSet::new();
    for file in &example.files {
        if !unique_files.insert(file.clone()) {
            return Err(format!("{}: duplicate canonical file `{file}`", example.id));
        }
    }
    let root_source = canonical_contained(&canonical_root, &example.root, ExpectedKind::File)
        .map_err(|error| {
            format!(
                "{}: missing source file `{}`: {error}",
                example.id, example.root
            )
        })?;
    if root_source == canonical_root {
        return Err(format!(
            "{}: root resolves to the repository root",
            example.id
        ));
    }
    if !example.files.contains(&example.root) {
        return Err(format!(
            "{}: root is not listed in project files",
            example.id
        ));
    }
    let mut root_modes = Vec::new();
    for file in &example.files {
        let path = canonical_contained(&canonical_root, file, ExpectedKind::File)
            .map_err(|error| format!("{}: missing source file `{file}`: {error}", example.id))?;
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
    if !matches!(example.classification.as_str(), "runnable" | "multi-file")
        && !example.artifacts.is_empty()
    {
        return Err(format!(
            "{}: artifacts require a runnable example",
            example.id
        ));
    }
    if !matches!(example.classification.as_str(), "runnable" | "multi-file")
        && !example.inputs.is_empty()
    {
        return Err(format!(
            "{}: input fixtures require a runnable example",
            example.id
        ));
    }
    for input in &example.inputs {
        canonical_contained(&canonical_root, &input.source, ExpectedKind::File)
            .map_err(|error| format!("{}: input fixture: {error}", example.id))?;
    }
    if example.c17.is_empty() {
        if example.c17_reason.is_empty() || example.c17_reason == "-" {
            return Err(format!("{}: missing C17 reference reason", example.id));
        }
    } else {
        canonical_contained(&canonical_root, &example.c17, ExpectedKind::FileOrDirectory)
            .map_err(|error| format!("{}: C17 reference: {error}", example.id))?;
    }
    Ok(())
}

fn scan_documentation_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    fn collect(directory: &Path, output: &mut Vec<PathBuf>) -> Result<(), String> {
        let entries = fs::read_dir(directory)
            .map_err(|error| format!("read documentation directory: {error}"))?;
        for entry in entries {
            let entry = entry.map_err(|error| format!("read documentation entry: {error}"))?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if DOCUMENTATION_SCAN_EXCLUSIONS.contains(&name.as_ref()) {
                continue;
            }
            let path = entry.path();
            let file_type = entry
                .file_type()
                .map_err(|error| format!("documentation file type: {error}"))?;
            if file_type.is_dir() {
                collect(&path, output)?;
            } else if file_type.is_file()
                && path.extension().and_then(|ext| ext.to_str()) == Some("md")
            {
                output.push(path);
            }
        }
        Ok(())
    }

    let mut files = Vec::new();
    collect(&root.join("docs"), &mut files)?;
    let readme = root.join("README.md");
    if readme.is_file() {
        files.push(readme);
    }
    files.sort();
    Ok(files)
}

fn relative_to_root(root: &Path, path: &Path) -> Result<String, String> {
    path.strip_prefix(root)
        .map_err(|_| format!("`{}` is outside the repository", path.display()))
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
}

fn validate_marker_sources(
    sources: &[(String, String)],
    examples: &[Example],
) -> Result<(), String> {
    let mut owners: BTreeMap<&str, &str> = BTreeMap::new();
    let mut document_to_ids: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for example in examples {
        if owners
            .insert(example.id.as_str(), example.documentation.as_str())
            .is_some()
        {
            return Err(format!("duplicate example id `{}`", example.id));
        }
    }
    for (document, text) in sources {
        let mut in_fence = false;
        for (line_number, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if in_fence {
                continue;
            }
            if !trimmed.starts_with("<!-- verified-example") {
                continue;
            }
            let Some(rest) = trimmed.strip_prefix("<!-- verified-example: ") else {
                return Err(format!(
                    "{document}:{}: malformed verified-example marker",
                    line_number + 1
                ));
            };
            let Some(id) = rest.strip_suffix(" -->") else {
                return Err(format!(
                    "{document}:{}: malformed verified-example marker",
                    line_number + 1
                ));
            };
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                return Err(format!(
                    "{document}:{}: invalid verified-example identity `{id}`",
                    line_number + 1
                ));
            }
            if document_to_ids
                .get(document.as_str())
                .map(|ids| ids.contains(&id))
                .unwrap_or(false)
            {
                return Err(format!(
                    "{document}: duplicate verified-example marker `{id}`"
                ));
            }
            let Some(owner) = owners.get(id) else {
                return Err(format!(
                    "{document}: verified-example `{id}` has no manifest entry"
                ));
            };
            if *owner != document {
                return Err(format!(
                    "{document}: verified-example `{id}` belongs to `{owner}`"
                ));
            }
            document_to_ids
                .entry(document.as_str())
                .or_default()
                .push(id);
        }
    }
    for example in examples {
        if !document_to_ids
            .get(example.documentation.as_str())
            .map(|ids| ids.contains(&example.id.as_str()))
            .unwrap_or(false)
        {
            return Err(format!(
                "{}: documentation is missing `<!-- verified-example: {} -->`",
                example.id, example.id
            ));
        }
    }
    Ok(())
}

fn load_and_validate(root: &Path) -> Result<Vec<Example>, String> {
    let root = fs::canonicalize(root)
        .map_err(|error| format!("cannot resolve repository root: {error}"))?;
    let text = fs::read_to_string(root.join("tests/documentation/examples.tsv"))
        .map_err(|error| format!("read manifest: {error}"))?;
    let examples = parse_manifest_text(&text)?;
    for example in &examples {
        validate_example(example, &root)?;
    }
    let mut sources = Vec::new();
    for path in scan_documentation_files(&root)? {
        let relative = relative_to_root(&root, &path)?;
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("read documentation `{relative}`: {error}"))?;
        sources.push((relative, text));
    }
    validate_marker_sources(&sources, &examples)?;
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

fn run_example(example: &Example, profile: &str) -> (Output, WorkingDirectory) {
    let working = WorkingDirectory::new(example, profile);
    for input in &example.inputs {
        let destination = working.path().join(&input.target);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).expect("input fixture parent");
        }
        fs::copy(repo_root().join(&input.source), destination).expect("input fixture copy");
    }
    let output = ec()
        .arg("run")
        .arg(repo_root().join(&example.root))
        .arg(format!("--{profile}"))
        .current_dir(working.path())
        .output()
        .unwrap_or_else(|error| panic!("{} run {profile}: {error}", example.id));
    (output, working)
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
                let (output, working) = run_example(example, profile);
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
                verify_artifacts(example, working.path())
                    .unwrap_or_else(|error| panic!("{error} ({profile})"));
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
        (
            replace_field(11, "report.txt=bytes:0"),
            "artifact hex has an odd length",
        ),
        (
            replace_field(11, "report.txt=bytes:zz"),
            "invalid artifact hex",
        ),
        (
            replace_field(11, "report.txt=empty;report.txt=absent"),
            "duplicate artifact path",
        ),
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
        "",
        "",
    ]
    .join("\t");
    let error = parse_manifest_text(&diagnostic)
        .and_then(|examples| validate_example(&examples[0], &root))
        .expect_err("diagnostic without code");
    assert!(error.contains("E- code"), "{error}");
}

#[test]
fn documentation_markers_are_validated_bidirectionally() {
    let root = repo_root();
    let examples = parse_manifest_text(
        &fs::read_to_string(root.join("tests/documentation/examples.tsv")).expect("manifest"),
    )
    .expect("parse manifest");
    let mut per_document: BTreeMap<String, String> = BTreeMap::new();
    for example in &examples {
        let entry = per_document
            .entry(example.documentation.clone())
            .or_default();
        entry.push_str(&format!("<!-- verified-example: {} -->\n", example.id));
    }
    let sources: Vec<(String, String)> = per_document.into_iter().collect();
    validate_marker_sources(&sources, &examples).expect("baseline markers");

    let first_id = examples[0].id.clone();
    let first_document = examples[0].documentation.clone();
    let first_index = sources
        .iter()
        .position(|(document, _)| document == &first_document)
        .expect("first document");
    let other_document = sources
        .iter()
        .find(|(document, _)| document != &first_document)
        .map(|(document, _)| document.clone())
        .expect("another document");

    let mut unknown = sources.clone();
    unknown[first_index]
        .1
        .push_str("<!-- verified-example: not-a-real-example -->\n");
    assert!(validate_marker_sources(&unknown, &examples).is_err());

    let mut duplicate = sources.clone();
    duplicate[first_index]
        .1
        .push_str(&format!("<!-- verified-example: {first_id} -->\n"));
    assert!(validate_marker_sources(&duplicate, &examples).is_err());

    let mut missing = sources.clone();
    missing[first_index].1 = missing[first_index]
        .1
        .replace(&format!("<!-- verified-example: {first_id} -->\n"), "");
    assert!(validate_marker_sources(&missing, &examples).is_err());

    let mut malformed = sources.clone();
    malformed[first_index].1 = malformed[first_index].1.replace(
        &format!("<!-- verified-example: {first_id} -->"),
        "<!-- verified-example:{first_id}-->",
    );
    assert!(validate_marker_sources(&malformed, &examples).is_err());

    let mut wrong_document = sources.clone();
    wrong_document[first_index].1 = wrong_document[first_index]
        .1
        .replace(&format!("<!-- verified-example: {first_id} -->\n"), "");
    for (document, text) in &mut wrong_document {
        if document == &other_document {
            text.push_str(&format!("<!-- verified-example: {first_id} -->\n"));
        }
    }
    assert!(validate_marker_sources(&wrong_document, &examples).is_err());
}

#[test]
fn marker_scanning_ignores_fenced_code_samples() {
    let examples = parse_manifest_text(
        &fs::read_to_string(repo_root().join("tests/documentation/examples.tsv"))
            .expect("manifest"),
    )
    .expect("parse manifest");
    let sources = vec![
        (
            examples[0].documentation.clone(),
            format!(
                "<!-- verified-example: {} -->\n```html\n<!-- verified-example: not-a-real-example -->\n```\n",
                examples[0].id
            ),
        ),
        (
            examples[1].documentation.clone(),
            format!("<!-- verified-example: {} -->\n", examples[1].id),
        ),
    ];
    // The synthetic source list does not cover every manifest entry, so add
    // the remaining markers for the same documents.
    let mut all: BTreeMap<String, String> = sources.into_iter().collect();
    for example in &examples {
        let entry = all.entry(example.documentation.clone()).or_default();
        if !entry.contains(&format!("<!-- verified-example: {} -->", example.id)) {
            entry.push_str(&format!("<!-- verified-example: {} -->\n", example.id));
        }
    }
    validate_marker_sources(&all.into_iter().collect::<Vec<_>>(), &examples)
        .expect("fenced marker is not authoritative");
}

#[test]
fn canonical_manifest_containment_rejects_escapes() {
    let root = fs::canonicalize(repo_root()).expect("repository root");
    for value in [
        "../escape.e",
        "/absolute/path.e",
        "C:/windows/path.e",
        "//server/share/path.e",
        "examples\\fr\\hello.e",
        "examples/fr/../en/hello.e",
    ] {
        assert!(
            canonical_contained(&root, value, ExpectedKind::File).is_err(),
            "path escape accepted: {value}"
        );
    }
    assert!(
        canonical_contained(&root, "examples/fr", ExpectedKind::File).is_err(),
        "directory accepted as a file"
    );
    assert!(
        canonical_contained(&root, "examples/fr/hello.e", ExpectedKind::Directory).is_err(),
        "file accepted as a directory"
    );
}

#[cfg(unix)]
#[test]
fn canonical_manifest_containment_rejects_symlink_escapes() {
    use std::os::unix::fs::symlink;

    let temp = std::env::temp_dir().join(format!("ec-doc-containment-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(temp.join("root")).expect("root");
    fs::create_dir_all(temp.join("outside")).expect("outside");
    fs::write(temp.join("outside/secret.e"), "@lang en;\n").expect("secret");
    symlink(temp.join("outside/secret.e"), temp.join("root/link.e")).expect("symlink");
    let root = fs::canonicalize(temp.join("root")).expect("canonical root");
    assert!(
        canonical_contained(&root, "link.e", ExpectedKind::File).is_err(),
        "symlink escape accepted"
    );
    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn artifact_contracts_reject_missing_wrong_and_escaping_outputs() {
    let temp = std::env::temp_dir().join(format!("ec-doc-artifacts-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(&temp).expect("artifact directory");

    let example = |artifacts: Vec<Artifact>| Example {
        id: "artifact-test".to_string(),
        documentation: "docs/test.md".to_string(),
        classification: "runnable".to_string(),
        mode: "en".to_string(),
        root: "examples/en/hello.e".to_string(),
        files: vec!["examples/en/hello.e".to_string()],
        stdout: String::new(),
        error: String::new(),
        c17: String::new(),
        c17_reason: "not required".to_string(),
        profiles: vec!["debug".to_string()],
        artifacts,
        inputs: Vec::new(),
    };

    fs::write(temp.join("exact.txt"), b"Bonjour\n").expect("exact");
    fs::write(temp.join("wrong.txt"), b"Bonjour\r\n").expect("wrong");
    fs::write(temp.join("empty.txt"), b"").expect("empty");
    fs::write(temp.join("data.txt"), b"data").expect("data");
    fs::write(temp.join("utf8.txt"), "café\n".as_bytes()).expect("utf8");

    let exact = example(vec![Artifact {
        path: "exact.txt".to_string(),
        expected: ArtifactExpectation::Exact(b"Bonjour\n".to_vec()),
    }]);
    verify_artifacts(&exact, &temp).expect("exact artifact");

    let wrong = example(vec![Artifact {
        path: "wrong.txt".to_string(),
        expected: ArtifactExpectation::Exact(b"Bonjour\n".to_vec()),
    }]);
    assert!(verify_artifacts(&wrong, &temp).is_err());

    let missing = example(vec![Artifact {
        path: "missing.txt".to_string(),
        expected: ArtifactExpectation::Exact(b"x".to_vec()),
    }]);
    assert!(verify_artifacts(&missing, &temp).is_err());

    let unwanted = example(vec![Artifact {
        path: "data.txt".to_string(),
        expected: ArtifactExpectation::Absent,
    }]);
    assert!(verify_artifacts(&unwanted, &temp).is_err());

    let empty_with_data = example(vec![Artifact {
        path: "data.txt".to_string(),
        expected: ArtifactExpectation::Empty,
    }]);
    assert!(verify_artifacts(&empty_with_data, &temp).is_err());

    let wrong_length = example(vec![Artifact {
        path: "exact.txt".to_string(),
        expected: ArtifactExpectation::Length(3),
    }]);
    assert!(verify_artifacts(&wrong_length, &temp).is_err());

    let changed_utf8 = example(vec![Artifact {
        path: "utf8.txt".to_string(),
        expected: ArtifactExpectation::Exact("cafe\n".as_bytes().to_vec()),
    }]);
    assert!(verify_artifacts(&changed_utf8, &temp).is_err());

    let extra_newline = example(vec![Artifact {
        path: "exact.txt".to_string(),
        expected: ArtifactExpectation::Exact(b"Bonjour\n\n".to_vec()),
    }]);
    assert!(verify_artifacts(&extra_newline, &temp).is_err());

    let escape = example(vec![Artifact {
        path: "../escape.txt".to_string(),
        expected: ArtifactExpectation::Exact(b"x".to_vec()),
    }]);
    assert!(verify_artifacts(&escape, &temp).is_err());

    let _ = fs::remove_dir_all(&temp);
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
            "- [English entry point — main.e](../../examples/modular/en/calculation/main.e)",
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
