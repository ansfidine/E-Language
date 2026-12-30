//! Compiler driver shared by `check`, `build`, `run` and `translate`.
//!
//! Native builds use isolated staging directories and publish artifacts only
//! after the compiler exits successfully and the staged executable has been
//! verified. Existing destinations are kept if compilation fails.

use std::fs;
#[cfg(feature = "test-support")]
use std::fs::OpenOptions;
#[cfg(feature = "test-support")]
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use ec_codegen::{
    generate, generate_separate, sha256_hex, CodegenInput, GeneratedC, PreludeProgram,
};
use ec_diagnostics::{render, Locale, SourceFile};
use ec_semantic::{analyze_project, ModuleInput, SemanticOptions, SemanticOutput};

use crate::project::LoadedProject;

use crate::toolchain;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildProfile {
    Debug,
    Release,
}

impl BuildProfile {
    fn is_debug(self) -> bool {
        self == Self::Debug
    }
}

#[derive(Debug)]
pub struct Failure {
    pub exit: u8,
    pub message: String,
    /// Stable diagnostic code when the failure came from a localized check.
    #[allow(dead_code)]
    pub code: Option<&'static str>,
}

impl Failure {
    pub(crate) fn source() -> Self {
        Self {
            exit: 1,
            message: String::new(),
            code: None,
        }
    }

    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self {
            exit: 2,
            message: message.into(),
            code: None,
        }
    }
}

#[cfg(test)]
pub(crate) const MAX_SOURCE_BYTES: usize = crate::project::MAX_SOURCE_BYTES;

#[cfg(test)]
pub(crate) fn read_source_bounded(path: &str) -> Result<Vec<u8>, Failure> {
    crate::project::read_bounded(Path::new(path))
}

pub struct Checked {
    pub source: SourceFile,
    pub sources: Vec<SourceFile>,
    pub semantic: SemanticOutput,
    /// Resolved module identity to its project source paths.
    pub module_sources: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Default, Clone)]
pub struct NativeOptions {
    pub sources: Vec<PathBuf>,
    pub headers: Vec<String>,
    pub include_dirs: Vec<PathBuf>,
    pub libraries: Vec<String>,
    pub library_dirs: Vec<PathBuf>,
}

/// Validate the bundled Prelude metadata once per compiler invocation.
pub fn initialize() -> Result<(), Failure> {
    ec_semantic::validate_prelude().map_err(|message| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {message}"),
        code: None,
    })
}

/// Load, parse and semantically check one root source and its resolved modules.
pub fn analyze_path(path: &str, diagnostic_locale: Locale) -> Result<Checked, Failure> {
    let project = LoadedProject::load(path, diagnostic_locale)?;
    let modules: Vec<ModuleInput<'_>> = project
        .modules
        .iter()
        .map(|module| ModuleInput {
            id: module.id.clone(),
            header_source_index: module.header_file,
            implementation_source_index: module.implementation_file,
            header: module.header_file.map(|index| &project.programs[index]),
            implementation: module
                .implementation_file
                .map(|index| &project.programs[index]),
            header_dependencies: module.header_dependencies.clone(),
            implementation_dependencies: module.implementation_dependencies.clone(),
            source_paths: module.source_paths.clone(),
            is_root: module.is_root,
        })
        .collect();
    let semantic = analyze_project(&modules, project.root_locale, SemanticOptions::default());
    for diagnostic in semantic.diagnostics.iter() {
        let source_index = diagnostic.source.unwrap_or(project.root_source_index);
        let source = project
            .sources
            .get(source_index)
            .unwrap_or(&project.sources[project.root_source_index]);
        eprint!("{}", render(source, diagnostic));
    }
    if semantic.diagnostics.has_errors() {
        return Err(Failure::source());
    }
    let source = project.sources[project.root_source_index].clone();
    Ok(Checked {
        source,
        sources: project.sources,
        semantic,
        module_sources: project
            .modules
            .iter()
            .map(|module| (module.id.clone(), module.source_paths.clone()))
            .collect(),
    })
}

pub fn check(path: &str, diagnostic_locale: Locale) -> Result<ExitCode, Failure> {
    let checked = analyze_path(path, diagnostic_locale)?;
    let includes = checked.semantic.program.includes.len();
    let mode = checked.semantic.program.language.tag();
    if includes == 0 {
        println!("checked `{path}` [{mode}]: no lexical, syntax or semantic errors");
    } else {
        println!(
            "checked `{path}` [{mode}]: no errors; {includes} include(s) unresolved (semantic check partial)"
        );
    }
    Ok(ExitCode::SUCCESS)
}

pub fn build(
    path: &str,
    output: Option<PathBuf>,
    profile: BuildProfile,
    keep_c: bool,
    diagnostic_locale: Locale,
    native: &NativeOptions,
) -> Result<ExitCode, Failure> {
    let native = normalize_native_options(native);
    validate_native_options(&native, true)?;
    let checked = analyze_path(path, diagnostic_locale)?;
    let requested = normalize_executable(output.unwrap_or_else(|| default_output(path)));
    // Publication and locking must name the same filesystem object. A symlinked
    // destination is therefore resolved once, up front, instead of taking the
    // lock for the link target and then replacing the link itself.
    let executable = resolve_publish_target(&requested)?;
    let source = Path::new(path);

    validate_output_target(source, &executable, "executable")?;
    let protected = protected_build_inputs(&checked, &native);
    reject_protected_collision(&protected, &executable, "executable")?;
    let c_destination = if keep_c {
        let c_path = resolve_publish_target(&generated_c_destination(&executable)?)?;
        validate_output_target(source, &c_path, "generated C file")?;
        reject_protected_collision(&protected, &c_path, "generated C file")?;
        if paths_refer_to_same_file(&executable, &c_path)? {
            return Err(Failure::usage(format!(
                "executable and generated C file would be the same path `{}`",
                c_path.display()
            )));
        }
        Some(c_path)
    } else {
        None
    };

    // The manifest binds the analysed snapshot; the single-unit backend has no
    // manifest, so it pins the same inputs directly before publication.
    verify_source_snapshot(&checked)?;
    let input_fingerprint = native_input_fingerprint(&native)?;

    if separate_enabled() {
        trace_build("backend=separate");
        return build_separate(&checked, &executable, profile, keep_c, &native);
    }
    trace_build("backend=single");

    let generated = generate_for(&checked, &native.headers)?;
    if !generated.has_entry_point {
        return Err(backend_failure(
            "E-C0002",
            "native executable builds require exactly one entry point (`principal`/`main`)",
        ));
    }

    let mut layout = BuildLayout::new(&executable, c_destination.clone())?;
    layout.write_c(&generated.c_source)?;
    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    toolchain::compile(
        &compiler,
        &layout.c_path,
        &layout.executable_path,
        profile.is_debug(),
        layout.staging.path(),
        &generated.link_libraries,
        &native_link_inputs(&native),
    )
    .map_err(native_failure)?;
    verify_native_artifact(&layout.executable_path)?;
    test_pause("EC_TEST_PAUSE_BEFORE_PUBLISH")?;
    verify_build_inputs(&checked, &native, &input_fingerprint)?;
    layout.publish()?;

    println!("built `{}`", requested.display());
    if let Some(c_path) = c_destination {
        eprintln!("kept generated C at `{}`", c_path.display());
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(feature = "test-support")]
fn trace_build(line: &str) {
    let Ok(path) = std::env::var("EC_BUILD_TRACE") else {
        return;
    };
    let path = Path::new(&path);
    if !path.is_absolute() || path.parent().map(|parent| !parent.is_dir()).unwrap_or(true) {
        return;
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}

#[cfg(not(feature = "test-support"))]
fn trace_build(_line: &str) {}

fn separate_enabled() -> bool {
    matches!(
        std::env::var("EC_SEPARATE_COMPILATION").as_deref(),
        Ok("1") | Ok("true")
    )
}

fn manifest_target() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

const MANIFEST_FORMAT: &str = "ec-manifest-v1";
/// Runtime ABI identity embedded in every manifest. Bump only through an
/// approved runtime contract change.
const RUNTIME_ABI_VERSION: &str = "1";

fn file_content_sha256(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}

fn normalized_source_name(name: &str) -> String {
    name.replace('\\', "/")
}

/// One `module=` row: the module identity, its object, the exact source files
/// it was built from, and its canonical public ABI fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ManifestModule {
    identity: String,
    object: String,
    implementation: String,
    header: String,
    interface: String,
}

/// One `object=` row: name, size and SHA-256 of the compiled object.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ManifestObject {
    name: String,
    size: u64,
    digest: String,
}

/// Complete build manifest.
///
/// The same value type represents the authoritative expectation derived from the
/// analysed program and the actual build configuration, and the manifest parsed
/// back from disk. Validation compares the two values field by field and then
/// re-checks the referenced object files, so no field is accepted merely because
/// it is present, non-empty or well formatted.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BuildManifest {
    compiler: String,
    runtime_abi: String,
    target: String,
    toolchain: String,
    toolchain_version: String,
    profile: String,
    sources_sha256: String,
    native_sources: String,
    native_headers: String,
    dependencies_sha256: String,
    dependencies_complete: String,
    capabilities: String,
    modules: Vec<ManifestModule>,
    objects: Vec<ManifestObject>,
    links: Vec<String>,
    math_libraries: Vec<String>,
    native_libraries: Vec<String>,
}

impl BuildManifest {
    fn render(&self) -> String {
        let mut text = String::new();
        text.push_str(&format!("format={MANIFEST_FORMAT}\n"));
        text.push_str(&format!("compiler={}\n", self.compiler));
        text.push_str(&format!("runtime_abi={}\n", self.runtime_abi));
        text.push_str(&format!("target={}\n", self.target));
        text.push_str(&format!("toolchain={}\n", self.toolchain));
        text.push_str(&format!("toolchain_version={}\n", self.toolchain_version));
        text.push_str(&format!("profile={}\n", self.profile));
        text.push_str(&format!("sources_sha256={}\n", self.sources_sha256));
        text.push_str(&format!("native_sources={}\n", self.native_sources));
        text.push_str(&format!("native_headers={}\n", self.native_headers));
        text.push_str(&format!(
            "dependencies_sha256={}\n",
            self.dependencies_sha256
        ));
        text.push_str(&format!(
            "dependencies_complete={}\n",
            self.dependencies_complete
        ));
        text.push_str(&format!("capabilities={}\n", self.capabilities));
        for module in &self.modules {
            text.push_str(&format!(
                "module={}\t{}\t{}\t{}\t{}\n",
                module.identity,
                module.object,
                module.implementation,
                module.header,
                module.interface
            ));
        }
        for object in &self.objects {
            text.push_str(&format!(
                "object={}\t{}\t{}\n",
                object.name, object.size, object.digest
            ));
        }
        for link in &self.links {
            text.push_str(&format!("link={link}\n"));
        }
        for library in &self.math_libraries {
            text.push_str(&format!("math_library={library}\n"));
        }
        for library in &self.native_libraries {
            text.push_str(&format!("native_library={library}\n"));
        }
        text
    }

    /// Parse a manifest strictly. Unknown keys, duplicate singleton fields,
    /// malformed rows, unsafe names and non-digest values are rejected.
    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some("format=ec-manifest-v1") {
            return Err("unsupported build manifest format".to_string());
        }
        let mut seen: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
        let mut scalars: std::collections::BTreeMap<&'static str, String> =
            std::collections::BTreeMap::new();
        let mut modules: Vec<ManifestModule> = Vec::new();
        let mut objects: Vec<ManifestObject> = Vec::new();
        let mut links: Vec<String> = Vec::new();
        let mut math_libraries: Vec<String> = Vec::new();
        let mut native_libraries: Vec<String> = Vec::new();
        for line in lines {
            let Some((key, value)) = line.split_once('=') else {
                return Err("malformed build manifest row".to_string());
            };
            match key {
                "format" => return Err("duplicate build manifest format field".to_string()),
                "module" => modules.push(parse_manifest_module(value)?),
                "object" => {
                    let object = parse_manifest_object(value)?;
                    if objects.iter().any(|existing| existing.name == object.name) {
                        return Err(format!("duplicate object `{}`", object.name));
                    }
                    objects.push(object);
                }
                "link" => links.push(parse_manifest_object_name(value)?),
                "math_library" | "native_library" => {
                    if value.trim().is_empty() {
                        return Err(format!("empty `{key}` entry"));
                    }
                    if key == "math_library" {
                        math_libraries.push(value.to_string());
                    } else {
                        native_libraries.push(value.to_string());
                    }
                }
                "compiler"
                | "runtime_abi"
                | "target"
                | "toolchain"
                | "toolchain_version"
                | "profile"
                | "sources_sha256"
                | "native_sources"
                | "native_headers"
                | "dependencies_sha256"
                | "dependencies_complete"
                | "capabilities" => {
                    let key: &'static str = scalar_key(key)?;
                    if !seen.insert(key) {
                        return Err(format!("duplicate build manifest field `{key}`"));
                    }
                    match key {
                        "sources_sha256" | "dependencies_sha256" => {
                            if !is_sha256_hex(value) {
                                return Err(format!("`{key}` is not a content digest"));
                            }
                        }
                        "native_sources" | "native_headers" => {
                            validate_input_records(value)?;
                        }
                        _ => {
                            if value.trim().is_empty() {
                                return Err(format!("empty build manifest field `{key}`"));
                            }
                        }
                    }
                    scalars.insert(key, value.to_string());
                }
                other => return Err(format!("unknown build manifest key `{other}`")),
            }
        }
        let mut required = |key: &'static str| -> Result<String, String> {
            scalars
                .remove(key)
                .ok_or_else(|| format!("build manifest missing `{key}`"))
        };
        let manifest = Self {
            compiler: required("compiler")?,
            runtime_abi: required("runtime_abi")?,
            target: required("target")?,
            toolchain: required("toolchain")?,
            toolchain_version: required("toolchain_version")?,
            profile: required("profile")?,
            sources_sha256: required("sources_sha256")?,
            native_sources: required("native_sources")?,
            native_headers: required("native_headers")?,
            dependencies_sha256: required("dependencies_sha256")?,
            dependencies_complete: required("dependencies_complete")?,
            capabilities: required("capabilities")?,
            modules,
            objects,
            links,
            math_libraries,
            native_libraries,
        };
        Ok(manifest)
    }
}

fn scalar_key(key: &str) -> Result<&'static str, String> {
    Ok(match key {
        "compiler" => "compiler",
        "runtime_abi" => "runtime_abi",
        "target" => "target",
        "toolchain" => "toolchain",
        "toolchain_version" => "toolchain_version",
        "profile" => "profile",
        "sources_sha256" => "sources_sha256",
        "native_sources" => "native_sources",
        "native_headers" => "native_headers",
        "dependencies_sha256" => "dependencies_sha256",
        "dependencies_complete" => "dependencies_complete",
        "capabilities" => "capabilities",
        other => return Err(format!("unknown build manifest key `{other}`")),
    })
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|ch| ch.is_ascii_hexdigit())
}

fn parse_manifest_object_name(value: &str) -> Result<String, String> {
    if value.is_empty() || value.contains('/') || value.contains('\\') || value.contains("..") {
        return Err(format!("unsafe object name `{value}` in build manifest"));
    }
    Ok(value.to_string())
}

fn parse_manifest_module(value: &str) -> Result<ManifestModule, String> {
    let fields: Vec<&str> = value.split('\t').collect();
    if fields.len() != 5 {
        return Err("malformed build manifest module row".to_string());
    }
    if fields[0].is_empty()
        || fields[0].contains("..")
        || fields[0].starts_with('/')
        || fields[0].contains('\\')
    {
        return Err("unsafe module identity in build manifest".to_string());
    }
    let object = parse_manifest_object_name(fields[1])?;
    let implementation = parse_source_record(fields[2], "module source")?;
    let header = if fields[3] == "-" {
        "-".to_string()
    } else {
        parse_source_record(fields[3], "module header")?
    };
    if !is_sha256_hex(fields[4]) {
        return Err(format!(
            "module `{}` has no canonical interface digest",
            fields[0]
        ));
    }
    Ok(ManifestModule {
        identity: fields[0].to_string(),
        object,
        implementation,
        header,
        interface: fields[4].to_string(),
    })
}

fn parse_source_record(value: &str, label: &str) -> Result<String, String> {
    let Some((name, digest)) = value.rsplit_once('#') else {
        return Err(format!("malformed {label} record `{value}`"));
    };
    if name.is_empty() {
        return Err(format!("{label} record has an empty path"));
    }
    if !is_sha256_hex(digest) {
        return Err(format!("{label} `{name}` has no content digest"));
    }
    Ok(value.to_string())
}

fn validate_input_records(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Ok(());
    }
    for record in value.split(',') {
        let Some((name, digest)) = record.rsplit_once('\t') else {
            return Err(format!("malformed native input record `{record}`"));
        };
        if name.is_empty() {
            return Err("native input record has an empty path".to_string());
        }
        if !is_sha256_hex(digest) {
            return Err(format!("native input `{name}` has no content digest"));
        }
    }
    Ok(())
}

fn parse_manifest_object(value: &str) -> Result<ManifestObject, String> {
    let fields: Vec<&str> = value.split('\t').collect();
    if fields.len() != 3 {
        return Err("malformed build manifest object row".to_string());
    }
    let name = parse_manifest_object_name(fields[0])?;
    let size: u64 = fields[1]
        .parse()
        .map_err(|_| format!("invalid size for object `{name}`"))?;
    if !is_sha256_hex(fields[2]) {
        return Err(format!("object `{name}` has no content digest"));
    }
    Ok(ManifestObject {
        name,
        size,
        digest: fields[2].to_string(),
    })
}

/// Bind one module identity to the exact analysed source files.
///
/// A module that was analysed must have a recorded source file; `unavailable`
/// is never accepted as evidence that a build input was consumed.
fn module_source_records(checked: &Checked, identity: &str) -> Result<(String, String), Failure> {
    let Some((_, paths)) = checked
        .module_sources
        .iter()
        .find(|(module, _)| module == identity)
    else {
        return Err(Failure::usage(format!(
            "cannot bind module `{identity}`: no analysed source file is recorded"
        )));
    };
    let mut implementation = None;
    let mut header = None;
    for name in paths {
        let normalized = normalized_source_name(name);
        let hash = file_content_sha256(Path::new(name)).ok_or_else(|| {
            Failure::usage(format!(
                "cannot hash module source `{name}` for `{identity}`; refusing to record unavailable evidence"
            ))
        })?;
        if normalized.ends_with(".eh") {
            header = Some(format!("{normalized}#{hash}"));
        } else if normalized.ends_with(".e") {
            implementation = Some(format!("{normalized}#{hash}"));
        }
    }
    let implementation = implementation.ok_or_else(|| {
        Failure::usage(format!(
            "module `{identity}` has no implementation source to bind"
        ))
    })?;
    Ok((implementation, header.unwrap_or_else(|| "-".to_string())))
}

fn module_interface_digest(checked: &Checked, identity: &str) -> Result<String, Failure> {
    let abi = ec_codegen::canonical_module_abi(
        &checked.semantic.program,
        &checked.semantic.types,
        identity,
    )
    .map_err(|error| {
        Failure::usage(format!(
            "cannot compute the canonical interface of module `{identity}`: {}",
            error.message
        ))
    })?;
    Ok(sha256_hex(abi.as_bytes()))
}

fn toolchain_version(compiler: &toolchain::NativeCompiler) -> String {
    let mut command = Command::new(&compiler.program);
    if compiler.kind == toolchain::CompilerKind::Msvc {
        command.args(["/nologo", "/Bv"]);
    } else {
        command.arg("--version");
    }
    command
        .output()
        .ok()
        .map(|output| {
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            text.lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .unwrap_or("unknown")
                .to_string()
        })
        .unwrap_or_else(|| "unknown".to_string())
}

/// `path<TAB>hash` records for declared native inputs, joined by `,`.
fn native_input_records(paths: &[String], label: &str) -> Result<String, Failure> {
    let mut records = Vec::with_capacity(paths.len());
    for path in paths {
        let hash = file_content_sha256(Path::new(path)).ok_or_else(|| {
            Failure::usage(format!(
                "cannot hash {label} `{path}`; refusing to record unavailable evidence"
            ))
        })?;
        records.push(format!("{}\t{hash}", normalized_source_name(path)));
    }
    Ok(records.join(","))
}

/// Resolve one native library to the exact file the linker will consume.
///
/// A name that is not found in any explicit search directory is only acceptable
/// when no explicit directory was given, because the link then falls back to the
/// toolchain's own default search path. That case is recorded explicitly as
/// `default-search`, never as `unresolved`.
fn native_library_record(name: &str, directories: &[PathBuf]) -> Result<String, Failure> {
    let mut candidates = Vec::new();
    if Path::new(name).extension().is_some() {
        let path = PathBuf::from(name);
        if path.is_file() {
            candidates.push(path);
        }
    } else {
        for directory in directories {
            for file_name in [
                format!("{name}.lib"),
                format!("lib{name}.a"),
                format!("lib{name}.so"),
                format!("lib{name}.dylib"),
            ] {
                let candidate = directory.join(file_name);
                if candidate.is_file() {
                    candidates.push(candidate);
                }
            }
        }
    }
    candidates.sort();
    candidates.dedup();
    match candidates.len() {
        0 if directories.is_empty() && Path::new(name).extension().is_none() => {
            Ok(format!("{name}#default-search"))
        }
        0 => Err(Failure::usage(format!(
            "native library `{name}` was not found in the declared search directories"
        ))),
        1 => {
            let path = &candidates[0];
            let hash = file_content_sha256(path).ok_or_else(|| {
                Failure::usage(format!(
                    "cannot hash native library `{}`; refusing to record unavailable evidence",
                    path.display()
                ))
            })?;
            Ok(format!(
                "{}#{}#{}",
                name,
                normalized_source_name(&path.display().to_string()),
                hash
            ))
        }
        _ => Err(Failure::usage(format!(
            "native library `{name}` is ambiguous across the declared search directories"
        ))),
    }
}

fn capability_record(checked: &Checked) -> String {
    format!(
        "memory={},string={},input={},math_core={},math_decimal={},collection={},file={}",
        checked
            .semantic
            .program
            .modules
            .iter()
            .any(|module| { module.canonical == ec_semantic::MEMORY_MODULE_CANONICAL }),
        checked
            .semantic
            .program
            .modules
            .iter()
            .any(|module| { module.canonical == ec_semantic::STRING_MODULE_CANONICAL }),
        checked
            .semantic
            .program
            .modules
            .iter()
            .any(|module| { module.canonical == ec_semantic::INPUT_MODULE_CANONICAL }),
        checked.semantic.program.math_core,
        checked.semantic.program.math_decimal,
        checked.semantic.program.modules.iter().any(|module| {
            module.canonical == ec_semantic::collection::COLLECTION_MODULE_CANONICAL
        }),
        checked
            .semantic
            .program
            .modules
            .iter()
            .any(|module| { module.canonical == ec_semantic::FILE_MODULE_CANONICAL }),
    )
}

/// Digest of the analysed source set, taken from the in-memory snapshot rather
/// than re-reading the filesystem, so the recorded value identifies the exact
/// text that was analysed.
fn analysed_sources_digest(checked: &Checked) -> String {
    let mut records: Vec<(String, String)> = checked
        .sources
        .iter()
        .map(|source| {
            (
                normalized_source_name(source.name()),
                sha256_hex(source.text().as_bytes()),
            )
        })
        .collect();
    records.sort();
    sha256_hex(
        records
            .iter()
            .map(|(name, hash)| format!("{name}:{hash}"))
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    )
}

/// Compute the authoritative expectation for the manifest of this build.
#[allow(clippy::too_many_arguments)]
fn expected_manifest(
    checked: &Checked,
    native: &NativeOptions,
    profile: BuildProfile,
    compiler: &toolchain::NativeCompiler,
    modules: &[(String, String)],
    object_names: &[String],
    object_directory: &Path,
    libraries: &[&str],
) -> Result<BuildManifest, Failure> {
    let sources_sha256 = analysed_sources_digest(checked);
    let native_source_paths: Vec<String> = native
        .sources
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    let native_sources = native_input_records(&native_source_paths, "native source")?;
    let native_headers = native_input_records(&native.headers, "native header")?;
    let dependencies_sha256 = sha256_hex(
        format!(
            "{sources_sha256}\n{native_sources}\n{native_headers}\n{}",
            native.libraries.join(",")
        )
        .as_bytes(),
    );
    let mut module_rows = Vec::with_capacity(modules.len());
    for (identity, object) in modules {
        let (implementation, header) = module_source_records(checked, identity)?;
        module_rows.push(ManifestModule {
            identity: identity.clone(),
            object: object.clone(),
            implementation,
            header,
            interface: module_interface_digest(checked, identity)?,
        });
    }
    let mut object_rows = Vec::with_capacity(object_names.len());
    for name in object_names {
        let bytes = fs::read(object_directory.join(name)).map_err(|error| {
            Failure::usage(format!("cannot read generated object `{name}`: {error}"))
        })?;
        object_rows.push(ManifestObject {
            name: name.clone(),
            size: bytes.len() as u64,
            digest: sha256_hex(&bytes),
        });
    }
    let mut native_libraries = Vec::with_capacity(native.libraries.len());
    for library in &native.libraries {
        native_libraries.push(native_library_record(library, &native.library_dirs)?);
    }
    Ok(BuildManifest {
        compiler: format!("ec-{}", env!("CARGO_PKG_VERSION")),
        runtime_abi: RUNTIME_ABI_VERSION.to_string(),
        target: manifest_target(),
        toolchain: compiler.program.clone(),
        toolchain_version: toolchain_version(compiler),
        profile: if profile.is_debug() {
            "debug".to_string()
        } else {
            "release".to_string()
        },
        sources_sha256,
        native_sources,
        native_headers,
        dependencies_sha256,
        dependencies_complete: "false".to_string(),
        capabilities: capability_record(checked),
        modules: module_rows,
        objects: object_rows,
        links: object_names.to_vec(),
        math_libraries: libraries.iter().map(|name| name.to_string()).collect(),
        native_libraries,
    })
}

fn write_build_manifest(path: &Path, manifest: &BuildManifest) -> Result<(), Failure> {
    fs::write(path, manifest.render()).map_err(|error| {
        Failure::usage(format!(
            "cannot write build manifest `{}`: {error}",
            path.display()
        ))
    })
}

fn manifest_mismatch(field: &str, detail: impl std::fmt::Display) -> Failure {
    Failure::usage(format!(
        "build manifest {field} does not match the authoritative build input: {detail}"
    ))
}

/// Compare a parsed manifest with the authoritative expectation.
fn compare_build_manifest(parsed: &BuildManifest, expected: &BuildManifest) -> Result<(), Failure> {
    let scalars: [(&str, &String, &String); 12] = [
        ("compiler identity", &parsed.compiler, &expected.compiler),
        (
            "runtime ABI identity",
            &parsed.runtime_abi,
            &expected.runtime_abi,
        ),
        ("target", &parsed.target, &expected.target),
        ("native toolchain", &parsed.toolchain, &expected.toolchain),
        (
            "native toolchain version",
            &parsed.toolchain_version,
            &expected.toolchain_version,
        ),
        ("build profile", &parsed.profile, &expected.profile),
        (
            "source content digest",
            &parsed.sources_sha256,
            &expected.sources_sha256,
        ),
        (
            "native source set",
            &parsed.native_sources,
            &expected.native_sources,
        ),
        (
            "native header set",
            &parsed.native_headers,
            &expected.native_headers,
        ),
        (
            "dependency fingerprint",
            &parsed.dependencies_sha256,
            &expected.dependencies_sha256,
        ),
        (
            "dependency completeness claim",
            &parsed.dependencies_complete,
            &expected.dependencies_complete,
        ),
        (
            "runtime capability set",
            &parsed.capabilities,
            &expected.capabilities,
        ),
    ];
    for (label, observed, authoritative) in scalars {
        if observed != authoritative {
            return Err(manifest_mismatch(label, "recorded value differs"));
        }
    }
    if parsed.modules.len() != expected.modules.len() {
        return Err(manifest_mismatch(
            "module set",
            format!(
                "{} recorded module(s), {} expected",
                parsed.modules.len(),
                expected.modules.len()
            ),
        ));
    }
    for expected_module in &expected.modules {
        let Some(observed) = parsed
            .modules
            .iter()
            .find(|module| module.identity == expected_module.identity)
        else {
            return Err(manifest_mismatch(
                "module set",
                format!("module `{}` is missing", expected_module.identity),
            ));
        };
        if observed.object != expected_module.object {
            return Err(manifest_mismatch(
                "module object",
                format!("module `{}`", expected_module.identity),
            ));
        }
        if observed.implementation != expected_module.implementation {
            return Err(manifest_mismatch(
                "module source digest",
                format!("module `{}`", expected_module.identity),
            ));
        }
        if observed.header != expected_module.header {
            return Err(manifest_mismatch(
                "module header digest",
                format!("module `{}`", expected_module.identity),
            ));
        }
        if observed.interface != expected_module.interface {
            return Err(manifest_mismatch(
                "canonical interface fingerprint",
                format!("module `{}`", expected_module.identity),
            ));
        }
    }
    if parsed
        .modules
        .iter()
        .map(|module| &module.identity)
        .ne(expected.modules.iter().map(|module| &module.identity))
    {
        return Err(manifest_mismatch(
            "module order",
            "module rows are not in canonical order",
        ));
    }
    if parsed.objects != expected.objects {
        return Err(manifest_mismatch(
            "object set",
            "recorded object names, sizes or digests differ",
        ));
    }
    if parsed.links != expected.links {
        return Err(manifest_mismatch(
            "link inputs",
            "link inputs are missing, unexpected, duplicated or out of order",
        ));
    }
    if parsed.math_libraries != expected.math_libraries {
        return Err(manifest_mismatch(
            "mathematics libraries",
            "link libraries differ from the generated units",
        ));
    }
    if parsed.native_libraries != expected.native_libraries {
        return Err(manifest_mismatch(
            "native libraries",
            "recorded native library identities differ",
        ));
    }
    Ok(())
}

/// Re-inspect every referenced object: presence, size and content digest.
fn verify_manifest_objects(
    expected: &BuildManifest,
    object_directory: &Path,
) -> Result<(), Failure> {
    for object in &expected.objects {
        let artifact = object_directory.join(&object.name);
        if !artifact.is_file() {
            return Err(Failure::usage(format!(
                "build manifest references missing object `{}`",
                object.name
            )));
        }
        let metadata = fs::metadata(&artifact).map_err(|error| {
            Failure::usage(format!("cannot inspect object `{}`: {error}", object.name))
        })?;
        if metadata.len() == 0 {
            return Err(Failure::usage(format!(
                "build manifest references empty object `{}`",
                object.name
            )));
        }
        if metadata.len() != object.size {
            return Err(Failure::usage(format!(
                "build manifest size mismatch for object `{}`",
                object.name
            )));
        }
        let bytes = fs::read(&artifact).map_err(|error| {
            Failure::usage(format!("cannot read object `{}`: {error}", object.name))
        })?;
        if sha256_hex(&bytes) != object.digest {
            return Err(Failure::usage(format!(
                "build manifest digest mismatch for object `{}`",
                object.name
            )));
        }
    }
    Ok(())
}

fn validate_build_manifest(
    path: &Path,
    expected: &BuildManifest,
    object_directory: &Path,
) -> Result<(), Failure> {
    let text = fs::read_to_string(path).map_err(|error| {
        Failure::usage(format!(
            "cannot read build manifest `{}`: {error}",
            path.display()
        ))
    })?;
    let parsed = BuildManifest::parse(&text).map_err(|message| {
        Failure::usage(format!(
            "invalid build manifest `{}`: {message}",
            path.display()
        ))
    })?;
    compare_build_manifest(&parsed, expected)?;
    verify_manifest_objects(expected, object_directory)
}

/// Test-only corruption hook: rewrite one substring of the manifest before
/// validation so a real build can prove that a valid-looking but incorrect
/// manifest is rejected and no executable is published.
#[cfg(feature = "test-support")]
fn corrupt_manifest_for_test(path: &Path) -> Result<(), Failure> {
    let Some(spec) = std::env::var_os("EC_TEST_CORRUPT_MANIFEST") else {
        return Ok(());
    };
    let spec = spec.to_string_lossy().into_owned();
    let Some((from, to)) = spec.split_once(">>") else {
        return Err(Failure::usage(
            "EC_TEST_CORRUPT_MANIFEST must use the form <from>>>to>>",
        ));
    };
    let unescape = |value: &str| value.replace("\\n", "\n").replace("\\t", "\t");
    let (from, to) = (unescape(from), unescape(to));
    let text = fs::read_to_string(path).map_err(|error| {
        Failure::usage(format!(
            "cannot read build manifest `{}`: {error}",
            path.display()
        ))
    })?;
    let mutated = text.replacen(&from, &to, 1);
    if mutated == text {
        return Err(Failure::usage(
            "EC_TEST_CORRUPT_MANIFEST did not match the generated manifest",
        ));
    }
    fs::write(path, mutated).map_err(|error| {
        Failure::usage(format!(
            "cannot write build manifest `{}`: {error}",
            path.display()
        ))
    })
}

#[cfg(not(feature = "test-support"))]
fn corrupt_manifest_for_test(_path: &Path) -> Result<(), Failure> {
    Ok(())
}

fn build_separate(
    checked: &Checked,
    executable: &Path,
    profile: BuildProfile,
    keep_c: bool,
    native: &NativeOptions,
) -> Result<ExitCode, Failure> {
    if keep_c {
        return Err(Failure::usage(
            "`--keep-c` is not supported by the experimental separate-compilation backend",
        ));
    }
    build_separate_artifact(checked, executable, profile, native)?;
    println!("built `{}`", executable.display());
    Ok(ExitCode::SUCCESS)
}

fn compile_include_dirs(staging: &Path, native: &NativeOptions) -> Vec<PathBuf> {
    let mut directories = vec![staging.to_path_buf()];
    directories.extend(native.include_dirs.iter().cloned());
    directories
}

/// Digest of every declared non-E build input, used to prove that the inputs the
/// executable was built from did not change while the build was running.
///
/// Consistency boundary (documented in the DO025.2 final closure report): the
/// driver verifies these digests immediately before publication. A modification
/// that happens after that final check and before the atomic rename is not
/// detected; concurrent hostile filesystem mutation is not claimed to be
/// prevented, only detected within the build window.
fn native_input_fingerprint(native: &NativeOptions) -> Result<(String, String), Failure> {
    let source_paths: Vec<String> = native
        .sources
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    Ok((
        native_input_records(&source_paths, "native source")?,
        native_input_records(&native.headers, "native header")?,
    ))
}

fn verify_source_snapshot(checked: &Checked) -> Result<(), Failure> {
    for source in &checked.sources {
        let path = Path::new(source.name());
        if !path.is_file() {
            continue;
        }
        let bytes = fs::read(path).map_err(|error| {
            Failure::usage(format!(
                "cannot re-read source `{}` before publication: {error}",
                source.name()
            ))
        })?;
        if bytes != source.text().as_bytes() {
            return Err(Failure::usage(format!(
                "source `{}` changed after semantic analysis; refusing stale build",
                source.name()
            )));
        }
    }
    Ok(())
}

/// Prove that the analysed sources and the declared native inputs still match
/// what the build consumed, immediately before the executable is published.
fn verify_build_inputs(
    checked: &Checked,
    native: &NativeOptions,
    baseline: &(String, String),
) -> Result<(), Failure> {
    verify_source_snapshot(checked)?;
    let current = native_input_fingerprint(native)?;
    if &current != baseline {
        return Err(Failure::usage(
            "a native build input changed while the build was running; refusing to publish an executable that does not correspond to its recorded inputs"
                .to_string(),
        ));
    }
    Ok(())
}

/// Prove that the manifest still describes the sources and native inputs on
/// disk at publication time. This closes the window between manifest generation
/// and publication: a source edited during the build can no longer produce a
/// validated manifest and a published executable.
fn verify_manifest_against_inputs(
    checked: &Checked,
    native: &NativeOptions,
    manifest: &BuildManifest,
) -> Result<(), Failure> {
    if analysed_sources_digest(checked) != manifest.sources_sha256 {
        return Err(Failure::usage(
            "the analysed source set changed during the build; refusing to publish",
        ));
    }
    let current = native_input_fingerprint(native)?;
    if current.0 != manifest.native_sources || current.1 != manifest.native_headers {
        return Err(Failure::usage(
            "a declared native input changed after the manifest was generated; refusing to publish",
        ));
    }
    for module in &manifest.modules {
        let (implementation, header) = module_source_records(checked, &module.identity)?;
        if implementation != module.implementation || header != module.header {
            return Err(Failure::usage(format!(
                "module `{}` source files changed after the manifest was generated; refusing to publish",
                module.identity
            )));
        }
    }
    Ok(())
}

fn build_separate_artifact(
    checked: &Checked,
    executable: &Path,
    profile: BuildProfile,
    native: &NativeOptions,
) -> Result<(), Failure> {
    let prelude = PreludeProgram::load().map_err(|error| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {error}"),
        code: None,
    })?;
    let native_headers: Vec<String> = native
        .headers
        .iter()
        .map(|header| native_header_include(header))
        .collect::<Result<_, _>>()?;
    verify_source_snapshot(checked)?;
    let input_fingerprint = native_input_fingerprint(native)?;
    let generated = generate_separate(CodegenInput {
        program: &checked.semantic.program,
        symbols: &checked.semantic.symbols,
        types: &checked.semantic.types,
        prelude: &prelude,
        source: &checked.source,
        sources: Some(&checked.sources),
        native_headers: &native_headers,
    })
    .map_err(|error| backend_failure(error.code, error.message))?;
    if !generated.has_entry_point {
        return Err(backend_failure(
            "E-C0002",
            "native executable builds require exactly one entry point (`principal`/`main`)",
        ));
    }

    let mut layout = BuildLayout::new(executable, None)?;
    let staging = layout.staging.path().to_path_buf();
    fs::write(staging.join("ec_types.h"), &generated.types_header_source)
        .map_err(|error| Failure::usage(format!("cannot write generated types header: {error}")))?;
    fs::write(
        staging.join("ec_runtime.h"),
        &generated.runtime_header_source,
    )
    .map_err(|error| Failure::usage(format!("cannot write generated runtime header: {error}")))?;
    fs::write(staging.join("ec_runtime.c"), &generated.runtime_source)
        .map_err(|error| Failure::usage(format!("cannot write generated runtime unit: {error}")))?;
    fs::write(staging.join("ec_entry.c"), &generated.entry_source)
        .map_err(|error| Failure::usage(format!("cannot write generated entry unit: {error}")))?;
    let object_directory = staging.join("objects");
    fs::create_dir_all(&object_directory)
        .map_err(|error| Failure::usage(format!("cannot create object directory: {error}")))?;
    let extension = if cfg!(windows) { "obj" } else { "o" };
    let mut units: Vec<(String, PathBuf)> =
        vec![("ec_entry.c".to_string(), staging.join("ec_entry.c"))];
    let mut module_objects: Vec<(String, String)> = Vec::new();
    for module in &generated.modules {
        let digest = sha256_hex(module.identity.as_bytes());
        let short = &digest[..12];
        let header_name = &module.header_name;
        fs::write(staging.join(header_name), &module.header_source).map_err(|error| {
            Failure::usage(format!(
                "cannot write generated module header `{header_name}`: {error}"
            ))
        })?;
        let file_name = format!("ec_module_{short}.c");
        if units.iter().any(|(existing, _)| existing == &file_name) {
            return Err(Failure::usage(format!(
                "module identity hash collision for `{}`",
                module.identity
            )));
        }
        let path = staging.join(&file_name);
        fs::write(&path, &module.c_source).map_err(|error| {
            Failure::usage(format!(
                "cannot write generated module `{}`: {error}",
                module.identity
            ))
        })?;
        module_objects.push((
            module.identity.clone(),
            format!("ec_module_{short}.{extension}"),
        ));
        units.push((file_name, path));
    }
    units.push(("ec_runtime.c".to_string(), staging.join("ec_runtime.c")));

    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    let mut objects = Vec::with_capacity(units.len());
    let mut object_names = Vec::with_capacity(units.len());
    for (index, (name, path)) in units.iter().enumerate() {
        let object_name = if index == 0 {
            format!("ec_entry.{extension}")
        } else if index == units.len() - 1 {
            format!("ec_runtime.{extension}")
        } else {
            module_objects[index - 1].1.clone()
        };
        object_names.push(object_name.clone());
        let object = object_directory.join(&object_name);
        trace_build(&format!("unit={name}"));
        #[cfg(feature = "test-support")]
        if std::env::var("EC_TEST_FAIL_SEPARATE_UNIT").as_deref() == Ok(name.as_str()) {
            return Err(Failure::source());
        }
        toolchain::compile_object(
            &compiler,
            path,
            &object,
            profile.is_debug(),
            &compile_include_dirs(&staging, native),
        )
        .map_err(|error| {
            native_failure(toolchain::ToolchainError {
                message: format!("while compiling `{name}`: {}", error.message),
                diagnostics: error.diagnostics,
            })
        })?;
        objects.push(object);
    }
    for source in &native.sources {
        let digest = sha256_hex(normalized_source_name(&source.display().to_string()).as_bytes());
        let object_name = format!("native_{}.{extension}", &digest[..12]);
        if object_names.iter().any(|existing| existing == &object_name) {
            return Err(Failure::usage(format!(
                "native object identity collision for `{}`",
                source.display()
            )));
        }
        let object = object_directory.join(&object_name);
        trace_build(&format!("unit=native:{}", source.display()));
        toolchain::compile_object(
            &compiler,
            source,
            &object,
            profile.is_debug(),
            &native.include_dirs,
        )
        .map_err(|error| {
            native_failure(toolchain::ToolchainError {
                message: format!(
                    "while compiling native source `{}`: {}",
                    source.display(),
                    error.message
                ),
                diagnostics: error.diagnostics,
            })
        })?;
        object_names.push(object_name);
        objects.push(object);
    }
    let manifest_path = staging.join("ec_manifest");
    let manifest = expected_manifest(
        checked,
        native,
        profile,
        &compiler,
        &module_objects,
        &object_names,
        &object_directory,
        &generated.link_libraries,
    )?;
    write_build_manifest(&manifest_path, &manifest)?;
    corrupt_manifest_for_test(&manifest_path)?;
    validate_build_manifest(&manifest_path, &manifest, &object_directory)?;
    #[cfg(feature = "test-support")]
    if std::env::var_os("EC_TEST_FAIL_SEPARATE_MANIFEST").is_some() {
        return Err(Failure::source());
    }
    #[cfg(feature = "test-support")]
    if std::env::var_os("EC_TEST_FAIL_SEPARATE_LINK").is_some() {
        return Err(Failure::source());
    }
    trace_build(&format!("link={}", object_names.join(",")));
    let link_inputs = toolchain::NativeLinkInputs {
        sources: &[],
        include_dirs: &native.include_dirs,
        libraries: &native.libraries,
        library_dirs: &native.library_dirs,
    };
    toolchain::link_objects(
        &compiler,
        &objects,
        &link_inputs,
        &layout.executable_path,
        &generated.link_libraries,
        profile.is_debug(),
        &object_directory,
    )
    .map_err(native_failure)?;
    verify_native_artifact(&layout.executable_path)?;
    test_pause("EC_TEST_PAUSE_BEFORE_PUBLISH")?;
    verify_build_inputs(checked, native, &input_fingerprint)?;
    verify_manifest_against_inputs(checked, native, &manifest)?;
    layout.publish()?;
    #[cfg(feature = "test-support")]
    if std::env::var_os("EC_KEEP_SEPARATE_ARTIFACTS").is_some() {
        trace_build(&format!("staging={}", layout.staging.path().display()));
        layout.staging.preserve();
    }
    Ok(())
}

pub fn run(
    path: &str,
    profile: BuildProfile,
    diagnostic_locale: Locale,
    native: &NativeOptions,
) -> Result<ExitCode, Failure> {
    let native = normalize_native_options(native);
    validate_native_options(&native, true)?;
    let checked = analyze_path(path, diagnostic_locale)?;
    if separate_enabled() {
        trace_build("backend=separate");
        return run_separate(&checked, profile, &native);
    }
    trace_build("backend=single");
    let generated = generate_for(&checked, &native.headers)?;
    if !generated.has_entry_point {
        return Err(backend_failure(
            "E-C0002",
            "native executable builds require exactly one entry point (`principal`/`main`)",
        ));
    }
    let temp = TempDirectory::new_in(&std::env::temp_dir(), "ec-run")?;
    let executable = temp.path().join(toolchain::executable_name("ec-program"));
    let c_path = temp.path().join("ec-program.c");
    fs::write(&c_path, generated.c_source).map_err(|error| {
        Failure::usage(format!(
            "cannot write temporary C file `{}`: {error}",
            c_path.display()
        ))
    })?;
    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    toolchain::compile(
        &compiler,
        &c_path,
        &executable,
        profile.is_debug(),
        temp.path(),
        &generated.link_libraries,
        &native_link_inputs(&native),
    )
    .map_err(native_failure)?;
    verify_native_artifact(&executable)?;

    let status = Command::new(&executable).status().map_err(|error| {
        Failure::usage(format!(
            "cannot execute generated program `{}`: {error}",
            executable.display()
        ))
    })?;
    let exit = status.code().unwrap_or(1);
    Ok(ExitCode::from(exit.clamp(0, 255) as u8))
}

fn run_separate(
    checked: &Checked,
    profile: BuildProfile,
    native: &NativeOptions,
) -> Result<ExitCode, Failure> {
    let temp = TempDirectory::new_in(&std::env::temp_dir(), "ec-run")?;
    let executable = temp.path().join(toolchain::executable_name("ec-program"));
    build_separate_artifact(checked, &executable, profile, native)?;
    verify_native_artifact(&executable)?;
    let status = Command::new(&executable).status().map_err(|error| {
        Failure::usage(format!(
            "cannot execute generated program `{}`: {error}",
            executable.display()
        ))
    })?;
    Ok(ExitCode::from(
        status.code().unwrap_or(1).clamp(0, 255) as u8
    ))
}

pub fn translate(
    path: &str,
    output: Option<PathBuf>,
    diagnostic_locale: Locale,
    native: &NativeOptions,
) -> Result<ExitCode, Failure> {
    let native = normalize_native_options(native);
    validate_native_options(&native, false)?;
    let checked = analyze_path(path, diagnostic_locale)?;
    let generated = generate_for(&checked, &native.headers)?;
    match output {
        Some(destination) => {
            let source = Path::new(path);
            let destination = resolve_publish_target(&destination)?;
            validate_output_target(source, &destination, "C output")?;
            let lock = DestinationLock::acquire(&destination)?;
            let mut protected: Vec<PathBuf> = checked
                .sources
                .iter()
                .map(|source| PathBuf::from(source.name()))
                .filter(|path| path.is_file())
                .collect();
            protected.extend(
                native
                    .headers
                    .iter()
                    .map(PathBuf::from)
                    .filter(|path| path.is_file()),
            );
            reject_protected_collision(&protected, &destination, "C output")?;
            let parent = parent_directory(&destination)?;
            let mut staging = TempDirectory::new_in(parent, "ec-translate")?;
            let staged = staging.path().join("output.c");
            fs::write(&staged, generated.c_source).map_err(|error| {
                Failure::usage(format!(
                    "cannot write staged C output `{}`: {error}",
                    staged.display()
                ))
            })?;
            test_pause("EC_TEST_PAUSE_BEFORE_PUBLISH")?;
            lock.verify()?;
            let published =
                publish_file(&staged, &destination, staging.path()).map_err(|error| {
                    if let Some(recovery) = error.recovery {
                        staging.preserve();
                        Failure::usage(format!(
                            "cannot publish C output `{}`: {}; recovery artifact preserved at `{}`",
                            destination.display(),
                            error.message,
                            recovery.display()
                        ))
                    } else {
                        Failure::usage(format!(
                            "cannot publish C output `{}`: {}",
                            destination.display(),
                            error.message
                        ))
                    }
                })?;
            if let Err(error) = published.commit() {
                staging.preserve();
                eprintln!(
                    "ec: warning: could not remove publication backup: {}; recovery artifact preserved at `{}`",
                    error.message,
                    error.recovery.display()
                );
            }
            eprintln!("wrote `{}`", destination.display());
        }
        None => print!("{}", generated.c_source),
    }
    Ok(ExitCode::SUCCESS)
}

fn generate_for(checked: &Checked, native_headers: &[String]) -> Result<GeneratedC, Failure> {
    let native_headers: Vec<String> = native_headers
        .iter()
        .map(|header| native_header_include(header))
        .collect::<Result<_, _>>()?;
    let prelude = PreludeProgram::load().map_err(|error| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {error}"),
        code: None,
    })?;
    generate(CodegenInput {
        program: &checked.semantic.program,
        symbols: &checked.semantic.symbols,
        types: &checked.semantic.types,
        prelude: &prelude,
        source: &checked.source,
        sources: Some(&checked.sources),
        native_headers: &native_headers,
    })
    .map_err(|error| backend_failure(error.code, error.message))
}

/// Convert a native header path into a portable C `#include "..."` name.
///
/// C header names do not use C string escapes: a quote or newline cannot be
/// represented, and a backslash is an ordinary filename character on Unix.
/// Windows accepts forward slashes, so native separators are normalized only
/// there. Non-UTF-8 paths are rejected rather than lossily converted.
fn native_header_include(header: &str) -> Result<String, Failure> {
    let path = absolute_user_path(Path::new(header));
    let text = path.to_str().ok_or_else(|| {
        Failure::usage(format!(
            "native header path `{}` is not representable as UTF-8",
            path.display()
        ))
    })?;
    if text.chars().any(|ch| {
        ch == '"' || ch == '\n' || ch == '\r' || ch == '\0' || (ch as u32) < 0x20 || ch == '\u{7f}'
    }) {
        return Err(Failure::usage(format!(
            "native header path `{text}` contains characters that cannot be represented in a C include directive"
        )));
    }
    #[cfg(windows)]
    {
        let mut normalized = text.replace('\\', "/");
        if let Some(stripped) = normalized.strip_prefix("//?/") {
            normalized = stripped.to_string();
        }
        Ok(normalized)
    }
    #[cfg(not(windows))]
    {
        Ok(text.to_string())
    }
}

fn absolute_user_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|directory| directory.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

fn normalize_native_options(native: &NativeOptions) -> NativeOptions {
    NativeOptions {
        sources: native
            .sources
            .iter()
            .map(|path| absolute_user_path(path))
            .collect(),
        headers: native.headers.clone(),
        include_dirs: native
            .include_dirs
            .iter()
            .map(|path| absolute_user_path(path))
            .collect(),
        libraries: native.libraries.clone(),
        library_dirs: native
            .library_dirs
            .iter()
            .map(|path| absolute_user_path(path))
            .collect(),
    }
}

fn validate_native_options(native: &NativeOptions, allow_link: bool) -> Result<(), Failure> {
    for source in &native.sources {
        if !source.is_file() {
            return Err(Failure::usage(format!(
                "native C source `{}` does not exist or is not a file",
                source.display()
            )));
        }
    }
    for header in &native.headers {
        let path = Path::new(header);
        if !path.is_file() {
            return Err(Failure::usage(format!(
                "native header `{header}` does not exist or is not a file"
            )));
        }
        native_header_include(header)?;
    }
    for directory in &native.include_dirs {
        if !directory.is_dir() {
            return Err(Failure::usage(format!(
                "native include directory `{}` does not exist or is not a directory",
                directory.display()
            )));
        }
    }
    for directory in &native.library_dirs {
        if !directory.is_dir() {
            return Err(Failure::usage(format!(
                "native library directory `{}` does not exist or is not a directory",
                directory.display()
            )));
        }
    }
    for library in &native.libraries {
        if library.is_empty()
            || library.starts_with('-')
            || !library
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '+' | '-'))
        {
            return Err(Failure::usage(format!(
                "invalid native library name `{library}`"
            )));
        }
    }
    if !allow_link
        && (!native.sources.is_empty()
            || !native.libraries.is_empty()
            || !native.library_dirs.is_empty()
            || !native.include_dirs.is_empty())
    {
        return Err(Failure::usage(
            "`ec translate` accepts only `--native-header`; native sources/libraries are build-only",
        ));
    }
    Ok(())
}

fn native_link_inputs(native: &NativeOptions) -> toolchain::NativeLinkInputs<'_> {
    toolchain::NativeLinkInputs {
        sources: &native.sources,
        include_dirs: &native.include_dirs,
        libraries: &native.libraries,
        library_dirs: &native.library_dirs,
    }
}

fn normalize_executable(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        if path.extension().is_none() && !path.is_dir() {
            return path.with_extension("exe");
        }
    }
    path
}

fn default_output(path: &str) -> PathBuf {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("a.out");
    PathBuf::from(toolchain::executable_name(stem))
}

fn generated_c_destination(executable: &Path) -> Result<PathBuf, Failure> {
    if executable.file_name().is_none() {
        return Err(Failure::usage(format!(
            "invalid executable path `{}`",
            executable.display()
        )));
    }
    let c_path = executable.with_extension("c");
    if c_path == executable {
        return Err(Failure::usage(format!(
            "generated C path collides with executable path `{}`",
            executable.display()
        )));
    }
    Ok(c_path)
}

fn parent_directory(path: &Path) -> Result<&Path, Failure> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    ensure_directory(parent)?;
    Ok(parent)
}

fn ensure_directory(path: &Path) -> Result<(), Failure> {
    if !path.is_dir() {
        return Err(Failure::usage(format!(
            "directory `{}` does not exist or is not a directory",
            path.display()
        )));
    }
    Ok(())
}

fn checked_file_name(path: &Path) -> Result<&std::ffi::OsStr, Failure> {
    match path.file_name() {
        Some(name) if name != "." && name != ".." => Ok(name),
        _ => Err(Failure::usage(format!(
            "invalid output path `{}`",
            path.display()
        ))),
    }
}

/// Reject directories and any path that identifies the input source.
/// Collect every known build input that must never be replaced by an output.
///
/// Transitive native header dependencies discovered only by the C preprocessor
/// are not visible before native compilation; this function therefore protects
/// the entry/module sources, E headers, explicit native sources and headers,
/// and native libraries resolvable in the approved search directories.
fn protected_build_inputs(checked: &Checked, native: &NativeOptions) -> Vec<PathBuf> {
    let mut protected: Vec<PathBuf> = checked
        .sources
        .iter()
        .map(|source| PathBuf::from(source.name()))
        .filter(|path| path.is_file())
        .collect();
    protected.extend(native.sources.iter().filter(|path| path.is_file()).cloned());
    protected.extend(
        native
            .headers
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.is_file()),
    );
    for library in &native.libraries {
        if Path::new(library).extension().is_some() {
            let path = PathBuf::from(library);
            if path.is_file() {
                protected.push(path);
            }
            continue;
        }
        for directory in &native.library_dirs {
            for suffix in [".lib", ".a", ".so", ".dylib"] {
                for prefix in ["", "lib"] {
                    let candidate = directory.join(format!("{prefix}{library}{suffix}"));
                    if candidate.is_file() {
                        protected.push(candidate);
                    }
                }
            }
        }
    }
    protected
}

fn reject_protected_collision(
    protected: &[PathBuf],
    candidate: &Path,
    label: &str,
) -> Result<(), Failure> {
    for input in protected {
        if paths_refer_to_same_file(input, candidate)? {
            return Err(Failure::usage(format!(
                "refusing to overwrite build input `{}` with the {label}",
                input.display()
            )));
        }
    }
    Ok(())
}

fn validate_output_target(source: &Path, candidate: &Path, label: &str) -> Result<(), Failure> {
    parent_directory(candidate)?;
    checked_file_name(candidate)?;
    if is_reserved_lock_resource(candidate) {
        return Err(Failure::usage(format!(
            "refusing to publish `{}` as the {label}: the name is reserved for compiler lock resources",
            candidate.display()
        )));
    }
    if candidate.exists() {
        let metadata = fs::symlink_metadata(candidate).map_err(|error| {
            Failure::usage(format!(
                "cannot inspect {label} `{}`: {error}",
                candidate.display()
            ))
        })?;
        if metadata.file_type().is_dir() {
            return Err(Failure::usage(format!(
                "{label} path `{}` is a directory",
                candidate.display()
            )));
        }
    }
    if paths_refer_to_same_file(source, candidate)? {
        return Err(Failure::usage(format!(
            "refusing to overwrite the input source `{}` with the {label}",
            source.display()
        )));
    }
    Ok(())
}

fn paths_refer_to_same_file(left: &Path, right: &Path) -> Result<bool, Failure> {
    let left = canonical_identity(left)?;
    let right = canonical_identity(right)?;
    #[cfg(unix)]
    let same = {
        use std::os::unix::fs::MetadataExt;
        let mut same = left == right;
        if !same {
            if let (Ok(left_meta), Ok(right_meta)) = (fs::metadata(&left), fs::metadata(&right)) {
                same = left_meta.dev() == right_meta.dev() && left_meta.ino() == right_meta.ino();
            }
        }
        same
    };
    #[cfg(not(unix))]
    let same = left == right;
    Ok(same)
}

/// Suffix of a compiler lock resource. A destination whose final path component
/// matches this pattern is a lock resource, never a build output.
const LOCK_RESOURCE_SUFFIX: &str = ".ec-lock";

fn lock_resource_name(destination_name: &str) -> String {
    format!(".{destination_name}{LOCK_RESOURCE_SUFFIX}")
}

/// True when `path` names a compiler lock resource.
fn is_reserved_lock_resource(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let name = name.to_string_lossy();
    name.starts_with('.')
        && name.ends_with(LOCK_RESOURCE_SUFFIX)
        && name.len() > 1 + LOCK_RESOURCE_SUFFIX.len()
}

/// Resolve the filesystem object a publication will actually write.
///
/// A symlinked destination is followed to its final target so that the lock
/// resource and the published entry describe the same object. Resolving the
/// link instead of replacing it keeps `ec build -o link` consistent with the
/// C compiler behaviour and removes the C01 aliasing defect.
fn resolve_publish_target(destination: &Path) -> Result<PathBuf, Failure> {
    match fs::symlink_metadata(destination) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            let target = fs::canonicalize(destination).map_err(|error| {
                Failure::usage(format!(
                    "destination `{}` is a symbolic link that does not resolve ({error}); refusing to publish",
                    destination.display()
                ))
            })?;
            if !target.is_absolute() {
                return Err(Failure::usage(format!(
                    "destination `{}` resolved to a relative path",
                    destination.display()
                )));
            }
            Ok(target)
        }
        _ => Ok(destination.to_path_buf()),
    }
}

fn canonical_identity(path: &Path) -> Result<PathBuf, Failure> {
    match fs::canonicalize(path) {
        Ok(path) => Ok(path),
        Err(_) => {
            let parent = parent_directory(path)?;
            let name = checked_file_name(path)?;
            let parent = fs::canonicalize(parent).map_err(|error| {
                Failure::usage(format!(
                    "cannot resolve output directory `{}`: {error}",
                    parent.display()
                ))
            })?;
            Ok(parent.join(name))
        }
    }
}

fn verify_native_artifact(path: &Path) -> Result<(), Failure> {
    let metadata = fs::metadata(path).map_err(|error| Failure {
        exit: 1,
        message: format!(
            "native compiler reported success but did not produce `{}`: {error}",
            path.display()
        ),
        code: None,
    })?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(Failure {
            exit: 1,
            message: format!(
                "native compiler produced an invalid artifact `{}`",
                path.display()
            ),
            code: None,
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(Failure {
                exit: 1,
                message: format!(
                    "native compiler produced a non-executable artifact `{}`",
                    path.display()
                ),
                code: None,
            });
        }
    }
    Ok(())
}

/// Exclusive publisher for one destination.
///
/// The lock is bound to the object it actually opened. Publication re-verifies
/// that binding immediately before installing a new artifact, so a lock resource
/// that was unlinked, replaced or re-pointed by another process can never
/// authorise a publication.
#[derive(Debug)]
struct DestinationLock {
    lock: ec_fslock::FileLock,
    destination: PathBuf,
}

impl DestinationLock {
    fn acquire(destination: &Path) -> Result<Self, Failure> {
        if is_reserved_lock_resource(destination) {
            return Err(Failure::usage(format!(
                "refusing to lock `{}`: the name is reserved for compiler lock resources",
                destination.display()
            )));
        }
        let target = canonical_lock_target(destination)?;
        let parent = target.parent().ok_or_else(|| {
            Failure::usage(format!(
                "destination `{}` has no parent",
                destination.display()
            ))
        })?;
        let name = target
            .file_name()
            .ok_or_else(|| {
                Failure::usage(format!(
                    "destination `{}` has no file name",
                    destination.display()
                ))
            })?
            .to_string_lossy()
            .into_owned();
        let lock_path = parent.join(lock_resource_name(&name));
        match fs::symlink_metadata(&lock_path) {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                return Err(Failure::usage(format!(
                    "destination lock `{}` is a symbolic link; refusing unsafe lock",
                    lock_path.display()
                )))
            }
            Ok(metadata) if metadata.is_dir() => {
                return Err(Failure::usage(format!(
                    "destination lock `{}` is a directory; refusing unsafe lock",
                    lock_path.display()
                )))
            }
            _ => {}
        }
        let lock = ec_fslock::FileLock::acquire(&lock_path).map_err(|error| {
            Failure::usage(format!(
                "destination `{}` is locked by another build ({error}); lock `{}` is not removed or stolen",
                destination.display(),
                lock_path.display()
            ))
        })?;
        Ok(Self {
            lock,
            destination: destination.to_path_buf(),
        })
    }

    /// Re-check that the locked resource is still the object on disk.
    fn verify(&self) -> Result<(), Failure> {
        self.lock.verify().map_err(|error| {
            Failure::usage(format!(
                "destination `{}` is no longer protected by an authoritative lock ({error}); refusing to publish",
                self.destination.display()
            ))
        })
    }
}

fn canonical_lock_target(destination: &Path) -> Result<PathBuf, Failure> {
    if destination.exists() {
        return fs::canonicalize(destination).map_err(|error| {
            Failure::usage(format!(
                "cannot canonicalize destination `{}`: {error}",
                destination.display()
            ))
        });
    }
    let parent = parent_directory(destination)?;
    let parent = fs::canonicalize(parent).map_err(|error| {
        Failure::usage(format!(
            "cannot canonicalize destination parent for `{}`: {error}",
            destination.display()
        ))
    })?;
    let name = checked_file_name(destination)?;
    Ok(parent.join(name))
}

struct BuildLayout {
    destination: PathBuf,
    c_destination: Option<PathBuf>,
    staging: TempDirectory,
    c_path: PathBuf,
    executable_path: PathBuf,
    locks: Vec<DestinationLock>,
}

impl BuildLayout {
    fn new(destination: &Path, c_destination: Option<PathBuf>) -> Result<Self, Failure> {
        let parent = parent_directory(destination)?;
        let staging = TempDirectory::new_in(parent, "ec-build")?;
        let executable_name = checked_file_name(destination)?;
        let executable_path = staging.path().join(executable_name);
        let c_path = staging.path().join("ec-program.c");
        let mut lock_targets = vec![destination.to_path_buf()];
        if let Some(c_path) = &c_destination {
            lock_targets.push(c_path.clone());
        }
        lock_targets.sort_by(|left, right| left.to_string_lossy().cmp(&right.to_string_lossy()));
        lock_targets.dedup();
        let mut locks = Vec::new();
        for target in lock_targets {
            locks.push(DestinationLock::acquire(&target)?);
        }
        Ok(Self {
            destination: destination.to_path_buf(),
            c_destination,
            staging,
            c_path,
            executable_path,
            locks,
        })
    }

    fn write_c(&self, source: &str) -> Result<(), Failure> {
        fs::write(&self.c_path, source).map_err(|error| {
            Failure::usage(format!(
                "cannot write staged C file `{}`: {error}",
                self.c_path.display()
            ))
        })
    }

    /// Confirm that every held lock still protects the destination it was taken
    /// for, and release any test pause before touching the filesystem.
    fn verify_locks(&self) -> Result<(), Failure> {
        for lock in &self.locks {
            lock.verify()?;
        }
        Ok(())
    }

    fn publish(&mut self) -> Result<(), Failure> {
        self.verify_locks()?;
        let mut published_c = None;
        if let Some(c_destination) = &self.c_destination {
            let c_staged = self.staging.path().join("ec-program.c");
            match publish_file(&c_staged, c_destination, self.staging.path()) {
                Ok(published) => published_c = Some(published),
                Err(error) => {
                    if let Some(recovery) = error.recovery {
                        self.staging.preserve();
                        return Err(Failure::usage(format!(
                            "cannot publish generated C file `{}`: {}; recovery artifact preserved at `{}`",
                            c_destination.display(),
                            error.message,
                            recovery.display()
                        )));
                    }
                    return Err(Failure::usage(format!(
                        "cannot publish generated C file `{}`: {}",
                        c_destination.display(),
                        error.message
                    )));
                }
            }
        }

        match publish_file(
            &self.executable_path,
            &self.destination,
            self.staging.path(),
        ) {
            Ok(published) => {
                if let Err(error) = published.commit() {
                    self.staging.preserve();
                    eprintln!(
                        "ec: warning: executable published but backup cleanup failed: {};                          recovery artifact preserved at `{}`",
                        error.message,
                        error.recovery.display()
                    );
                }
                if let Some(published_c) = published_c {
                    if let Err(error) = published_c.commit() {
                        self.staging.preserve();
                        eprintln!(
                            "ec: warning: generated C published but backup cleanup failed: {};                              recovery artifact preserved at `{}`",
                            error.message,
                            error.recovery.display()
                        );
                    }
                }
                Ok(())
            }
            Err(error) => {
                let mut restoration = None;
                if let Some(published_c) = published_c {
                    if let Err(rollback_error) = published_c.rollback() {
                        self.staging.preserve();
                        restoration = Some(rollback_error);
                    }
                }
                if let Some(restoration) = restoration {
                    let executable_recovery = error
                        .recovery
                        .as_ref()
                        .map(|path| {
                            format!(
                                "; executable recovery artifact preserved at `{}`",
                                path.display()
                            )
                        })
                        .unwrap_or_default();
                    Err(Failure::usage(format!(
                        "cannot publish executable `{}`: {}; rollback of generated C also failed: {}{}; generated C recovery artifact preserved at `{}`",
                        self.destination.display(),
                        error.message,
                        restoration.message,
                        executable_recovery,
                        restoration.recovery.display()
                    )))
                } else if let Some(recovery) = error.recovery {
                    self.staging.preserve();
                    Err(Failure::usage(format!(
                        "cannot publish executable `{}`: {}; recovery artifact preserved at `{}`",
                        self.destination.display(),
                        error.message,
                        recovery.display()
                    )))
                } else {
                    Err(Failure::usage(format!(
                        "cannot publish executable `{}`: {}",
                        self.destination.display(),
                        error.message
                    )))
                }
            }
        }
    }
}

#[derive(Debug)]
struct PublishError {
    message: String,
    recovery: Option<PathBuf>,
}

#[derive(Debug)]
struct RecoveryError {
    message: String,
    recovery: PathBuf,
}

#[derive(Debug)]
struct PublishedFile {
    destination: PathBuf,
    backup: Option<PathBuf>,
}

impl PublishedFile {
    fn commit(self) -> Result<(), RecoveryError> {
        if let Some(backup) = self.backup {
            #[cfg(test)]
            if std::env::var("EC_TEST_FAIL_COMMIT").is_ok() {
                return Err(RecoveryError {
                    message: "simulated backup cleanup failure".to_string(),
                    recovery: backup,
                });
            }
            fs::remove_file(&backup).map_err(|error| RecoveryError {
                message: format!("cannot remove backup `{}`: {error}", backup.display()),
                recovery: backup,
            })?;
        }
        Ok(())
    }

    fn rollback(self) -> Result<(), RecoveryError> {
        let recovery_fallback = self
            .backup
            .clone()
            .unwrap_or_else(|| self.destination.clone());
        #[cfg(test)]
        if let Ok(needle) = std::env::var("EC_TEST_FAIL_ROLLBACK") {
            if needle.is_empty() || self.destination.to_string_lossy().contains(needle.as_str()) {
                return Err(RecoveryError {
                    message: "simulated generated-C rollback failure".to_string(),
                    recovery: recovery_fallback,
                });
            }
        }
        if let Err(error) = fs::remove_file(&self.destination) {
            return Err(RecoveryError {
                message: format!(
                    "cannot remove newly published file `{}`: {error}",
                    self.destination.display()
                ),
                recovery: recovery_fallback,
            });
        }
        if let Some(backup) = self.backup {
            if let Err(error) = fs::rename(&backup, &self.destination) {
                return Err(RecoveryError {
                    message: format!(
                        "cannot restore `{}` from backup `{}`: {error}",
                        self.destination.display(),
                        backup.display()
                    ),
                    recovery: backup,
                });
            }
        }
        Ok(())
    }
}

/// Deterministic, test-only pause at a named protocol step.
///
/// The compiler writes `<marker>` and then blocks until `<marker>.resume`
/// exists. A regression test can therefore kill the publisher at an exact point
/// or modify a build input while the build is provably paused, without relying on
/// sleeps. Compiled only with the non-default `test-support` feature.
#[cfg(feature = "test-support")]
fn test_pause(variable: &str) -> Result<(), Failure> {
    let Ok(marker) = std::env::var(variable) else {
        return Ok(());
    };
    if marker.is_empty() {
        return Ok(());
    }
    let marker = PathBuf::from(marker);
    fs::write(&marker, b"ready\n").map_err(|error| {
        Failure::usage(format!(
            "cannot write test pause marker `{}`: {error}",
            marker.display()
        ))
    })?;
    let resume = PathBuf::from(format!("{}.resume", marker.display()));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while !resume.exists() {
        if std::time::Instant::now() > deadline {
            return Err(Failure::usage(format!(
                "test pause at `{}` timed out",
                marker.display()
            )));
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Ok(())
}

#[cfg(not(feature = "test-support"))]
fn test_pause(_variable: &str) -> Result<(), Failure> {
    Ok(())
}

fn publish_error(message: String, recovery: Option<PathBuf>) -> PublishError {
    PublishError { message, recovery }
}

/// Install a staged artifact at its destination.
///
/// The previous artifact is preserved with a hard link (or a byte copy when hard
/// links are unavailable) while the destination entry stays in place, and the new
/// artifact is then installed with a single rename. An interrupted publication
/// therefore leaves either the previous or the new artifact at the destination,
/// never neither.
fn publish_file(
    staged: &Path,
    destination: &Path,
    staging: &Path,
) -> Result<PublishedFile, PublishError> {
    let metadata = fs::metadata(staged)
        .map_err(|error| publish_error(format!("staged artifact is missing: {error}"), None))?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(publish_error(
            "staged artifact is missing or empty".to_string(),
            None,
        ));
    }
    if let Ok(metadata) = fs::symlink_metadata(destination) {
        if metadata.file_type().is_symlink() {
            return Err(publish_error(
                format!(
                    "destination `{}` is a symbolic link installed during the build; refusing to replace it",
                    destination.display()
                ),
                None,
            ));
        }
    }
    let backup = if destination.exists() {
        let name = destination
            .file_name()
            .map(|name| name.to_string_lossy().replace(['/', '\\'], "_"))
            .unwrap_or_else(|| "artifact".to_string());
        let backup = staging.join(format!("previous-{name}"));
        if backup.exists() {
            fs::remove_file(&backup).map_err(|error| {
                publish_error(
                    format!("cannot remove stale backup `{}`: {error}", backup.display()),
                    None,
                )
            })?;
        }
        if fs::hard_link(destination, &backup).is_err() {
            // Documented fallback for filesystems without hard links: the
            // destination entry still stays in place, so interruption safety is
            // unchanged, but the previous artifact is a copy.
            fs::copy(destination, &backup).map_err(|error| {
                publish_error(
                    format!(
                        "cannot preserve the previous artifact `{}`: {error}",
                        destination.display()
                    ),
                    None,
                )
            })?;
        }
        Some(backup)
    } else {
        None
    };

    #[cfg(test)]
    if std::env::var("EC_TEST_FAIL_DEST")
        .map(|needle| destination.to_string_lossy().contains(&needle))
        .unwrap_or(false)
    {
        if let Some(backup) = backup {
            #[cfg(test)]
            if std::env::var("EC_TEST_FAIL_RESTORE").is_ok() {
                return Err(publish_error(
                    "simulated publication failure".to_string(),
                    Some(backup),
                ));
            }
            return match fs::remove_file(&backup) {
                Ok(()) => Err(publish_error(
                    "simulated publication failure (previous destination untouched)".to_string(),
                    None,
                )),
                Err(error) => Err(publish_error(
                    format!("simulated publication failure and backup cleanup failure: {error}"),
                    Some(backup),
                )),
            };
        }
        return Err(publish_error(
            "simulated publication failure".to_string(),
            None,
        ));
    }

    if let Err(failure) = test_pause("EC_TEST_PAUSE_BEFORE_INSTALL") {
        return Err(publish_error(failure.message, backup));
    }

    match fs::rename(staged, destination) {
        Ok(()) => Ok(PublishedFile {
            destination: destination.to_path_buf(),
            backup,
        }),
        Err(error) => {
            let message = format!(
                "cannot install `{}`: {error} (previous destination preserved)",
                destination.display()
            );
            match backup {
                Some(backup) => match fs::remove_file(&backup) {
                    Ok(()) => Err(publish_error(message, None)),
                    Err(cleanup) => Err(publish_error(
                        format!(
                            "{message}; cannot remove backup `{}`: {cleanup}",
                            backup.display()
                        ),
                        Some(backup),
                    )),
                },
                None => Err(publish_error(message, None)),
            }
        }
    }
}

fn backend_failure(code: &'static str, message: impl Into<String>) -> Failure {
    eprintln!("error[{code}]: {}", message.into());
    Failure::source()
}

fn toolchain_failure(error: toolchain::ToolchainError) -> Failure {
    Failure::usage(error.message)
}

fn native_failure(error: toolchain::ToolchainError) -> Failure {
    eprintln!("ec: {}", error.message);
    if !error.diagnostics.trim().is_empty() {
        eprint!("{}", error.diagnostics);
        if !error.diagnostics.ends_with('\n') {
            eprintln!();
        }
    }
    Failure::source()
}

struct TempDirectory {
    path: PathBuf,
    preserve: bool,
}

impl TempDirectory {
    fn new_in(parent: &Path, prefix: &str) -> Result<Self, Failure> {
        ensure_directory(parent)?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder
        };
        #[cfg(not(unix))]
        let builder = fs::DirBuilder::new();
        for attempt in 0..32u32 {
            let path = parent.join(format!("{prefix}-{}-{stamp}-{attempt}", std::process::id()));
            match builder.create(&path) {
                Ok(()) => {
                    return Ok(Self {
                        path,
                        preserve: false,
                    })
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(Failure::usage(format!(
                        "cannot create staging directory `{}`: {error}",
                        path.display()
                    )))
                }
            }
        }
        Err(Failure::usage(format!(
            "cannot create a unique staging directory in `{}`",
            parent.display()
        )))
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn preserve(&mut self) {
        self.preserve = true;
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        if !self.preserve {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{
        file_content_sha256, is_reserved_lock_resource, lock_resource_name, native_header_include,
        publish_file, read_source_bounded, resolve_publish_target, validate_build_manifest,
        validate_output_target, BuildLayout, BuildManifest, DestinationLock, ManifestModule,
        ManifestObject, PublishedFile, MAX_SOURCE_BYTES,
    };

    struct EnvGuard {
        key: &'static str,
        previous: Option<OsString>,
    }

    impl EnvGuard {
        fn set(key: &'static str, value: &str) -> Self {
            let previous = std::env::var_os(key);
            std::env::set_var(key, value);
            Self { key, previous }
        }
    }

    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match self.previous.take() {
                Some(value) => std::env::set_var(self.key, value),
                None => std::env::remove_var(self.key),
            }
        }
    }

    fn workspace(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("ec-driver-{label}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).expect("create workspace");
        path
    }

    fn layout(workspace: &Path) -> BuildLayout {
        let executable = workspace.join("out.exe");
        let c_destination = workspace.join("out.c");
        fs::write(&executable, b"OLD-EXE").expect("seed exe");
        fs::write(&c_destination, b"OLD-C").expect("seed c");
        let layout = BuildLayout::new(&executable, Some(c_destination)).expect("build layout");
        fs::write(&layout.executable_path, b"NEW-EXE").expect("stage exe");
        layout.write_c("NEW-C").expect("stage c");
        layout
    }

    #[test]
    fn bounded_source_read_rejects_oversized_input_without_reading_it_all() {
        let root = workspace("source-limit");
        let path = root.join("oversized.e");
        fs::write(&path, vec![b'a'; MAX_SOURCE_BYTES + 1]).expect("oversized source");
        let error =
            read_source_bounded(path.to_str().expect("utf8 path")).expect_err("source limit");
        assert!(error.message.contains("exceeds the compiler limit"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bounded_source_read_accepts_the_exact_boundary() {
        let root = workspace("source-boundary");
        let path = root.join("boundary.e");
        fs::write(&path, vec![b'a'; MAX_SOURCE_BYTES]).expect("boundary source");
        let text = read_source_bounded(path.to_str().expect("utf8 path")).expect("boundary");
        assert_eq!(text.len(), MAX_SOURCE_BYTES);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn publication_faults_preserve_destinations_and_recovery_artifacts() {
        // Generated-C publication failure: old C restored, executable untouched.
        let root = workspace("publish-c");
        let mut build = layout(&root);
        let executable = build.destination.clone();
        let c_destination = build.c_destination.clone().expect("c dest");
        {
            let _fail = EnvGuard::set("EC_TEST_FAIL_DEST", "out.c");
            assert!(build.publish().is_err());
        }
        assert_eq!(fs::read(&executable).expect("old exe"), b"OLD-EXE");
        assert_eq!(fs::read(&c_destination).expect("old c"), b"OLD-C");
        let _ = fs::remove_dir_all(&root);

        // Executable publication failure after C publication: rollback restores C.
        let root = workspace("publish-exe");
        let mut build = layout(&root);
        let executable = build.destination.clone();
        let c_destination = build.c_destination.clone().expect("c dest");
        {
            let _fail = EnvGuard::set("EC_TEST_FAIL_DEST", "out.exe");
            assert!(build.publish().is_err());
        }
        assert_eq!(fs::read(&executable).expect("old exe"), b"OLD-EXE");
        assert_eq!(fs::read(&c_destination).expect("old c"), b"OLD-C");
        let _ = fs::remove_dir_all(&root);

        // Restoration failure: the previous executable is still installed (the
        // destination entry is never removed before the new artifact exists) and
        // the backup is preserved as a recovery artifact.
        let root = workspace("publish-recovery");
        let mut build = layout(&root);
        let executable = build.destination.clone();
        let staging_path = build.staging.path().to_path_buf();
        {
            let _fail = EnvGuard::set("EC_TEST_FAIL_DEST", "out.exe");
            let _restore = EnvGuard::set("EC_TEST_FAIL_RESTORE", "1");
            let failure = build.publish().expect_err("restoration failure");
            assert!(failure.message.contains("recovery artifact preserved"));
        }
        assert_eq!(
            fs::read(&executable).expect("previous executable preserved"),
            b"OLD-EXE"
        );
        assert!(
            staging_path.exists(),
            "staging with recovery artifact removed"
        );
        assert!(fs::read_dir(&staging_path)
            .expect("staging")
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("previous-out.exe")));
        let _ = fs::remove_dir_all(&root);

        // Commit cleanup failure keeps the previous artifact as recovery.
        let root = workspace("publish-commit");
        let mut build = layout(&root);
        {
            let _fail = EnvGuard::set("EC_TEST_FAIL_COMMIT", "1");
            build.publish().expect("publication succeeds with warning");
        }
        assert!(build.staging.path().exists());
        let _ = fs::remove_dir_all(&root);

        // Direct rollback failure reports the preserved backup path.
        let root = workspace("rollback");
        let destination = root.join("destination");
        fs::create_dir_all(&destination).expect("destination directory");
        fs::write(destination.join("child"), b"x").expect("child");
        let backup = root.join("backup");
        fs::write(&backup, b"OLD").expect("backup");
        let error = PublishedFile {
            destination,
            backup: Some(backup.clone()),
        }
        .rollback()
        .expect_err("rollback must fail on a directory destination");
        assert_eq!(error.recovery, backup);
        assert!(backup.exists());
        let _ = fs::remove_dir_all(&root);

        // Both executable publication and generated-C rollback can preserve
        // recovery artifacts; both paths must be reported.
        let root = workspace("publish-multi-recovery");
        let mut build = layout(&root);
        let staging_path = build.staging.path().to_path_buf();
        {
            let _fail = EnvGuard::set("EC_TEST_FAIL_DEST", "out.exe");
            let _restore = EnvGuard::set("EC_TEST_FAIL_RESTORE", "1");
            let _rollback = EnvGuard::set("EC_TEST_FAIL_ROLLBACK", "out.c");
            let failure = build.publish().expect_err("multiple recovery failures");
            assert!(
                failure.message.contains("previous-out.exe"),
                "{}",
                failure.message
            );
            assert!(
                failure.message.contains("previous-out.c"),
                "{}",
                failure.message
            );
        }
        assert!(
            staging_path.exists(),
            "staging with recovery artifacts removed"
        );
        let _ = fs::remove_dir_all(&root);

        // Failed install without a backup still reports publication failure.
        let root = workspace("install");
        let staged = root.join("staged");
        let destination = root.join("destination");
        let staging = root.join("staging");
        fs::create_dir_all(&staging).expect("staging");
        fs::write(&staged, b"NEW").expect("staged");
        let _restore = EnvGuard::set("EC_TEST_FAIL_DEST", "destination");
        let error =
            publish_file(&staged, &destination, &staging).expect_err("simulated install failure");
        assert!(error.recovery.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    fn manifest_digest(ch: char) -> String {
        std::iter::repeat(ch).take(64).collect()
    }

    fn sample_expected_manifest() -> BuildManifest {
        BuildManifest {
            compiler: "ec-0.0.1".to_string(),
            runtime_abi: "1".to_string(),
            target: "macos-aarch64".to_string(),
            toolchain: "cc".to_string(),
            toolchain_version: "clang 1".to_string(),
            profile: "debug".to_string(),
            sources_sha256: manifest_digest('a'),
            native_sources: String::new(),
            native_headers: String::new(),
            dependencies_sha256: manifest_digest('b'),
            dependencies_complete: "false".to_string(),
            capabilities:
                "memory=false,string=false,input=false,math_core=false,math_decimal=false,collection=false,file=false"
                    .to_string(),
            modules: vec![ManifestModule {
                identity: "local:main".to_string(),
                object: "ec_module_aaaaaaaaaaaa.o".to_string(),
                implementation: format!("main.e#{}", manifest_digest('c')),
                header: "-".to_string(),
                interface: manifest_digest('d'),
            }],
            objects: vec![
                ManifestObject {
                    name: "ec_runtime.o".to_string(),
                    size: 7,
                    digest: "d92c6a81b2ff50096bcda80885427d1f59a25b5f483f7055523504925d16ab23"
                        .to_string(),
                },
                ManifestObject {
                    name: "ec_module_aaaaaaaaaaaa.o".to_string(),
                    size: 6,
                    digest: "120970d812836f19888625587a4606a5ad23cef31c8684e601771552548fc6b9"
                        .to_string(),
                },
            ],
            links: vec![
                "ec_runtime.o".to_string(),
                "ec_module_aaaaaaaaaaaa.o".to_string(),
            ],
            math_libraries: Vec::new(),
            native_libraries: Vec::new(),
        }
    }

    #[test]
    fn build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata() {
        let root = workspace("manifest-validation");
        let objects = root.join("objects");
        fs::create_dir_all(&objects).expect("objects");
        fs::write(objects.join("ec_runtime.o"), b"runtime").expect("runtime object");
        fs::write(objects.join("ec_module_aaaaaaaaaaaa.o"), b"module").expect("module object");
        let manifest = root.join("ec_manifest");
        let expected = sample_expected_manifest();
        let valid = expected.render();
        fs::write(&manifest, &valid).expect("valid manifest");

        // Round trip: the authoritative expectation survives serialization.
        assert_eq!(
            BuildManifest::parse(&valid).expect("parse"),
            expected,
            "manifest must round-trip without loss"
        );
        validate_build_manifest(&manifest, &expected, &objects).expect("valid manifest");

        let mutated = |from: &str, to: &str| valid.replacen(from, to, 1);
        let cases: Vec<(&str, String)> = vec![
            (
                "missing object row",
                mutated(
                    "object=ec_runtime.o\t7\td92c6a81b2ff50096bcda80885427d1f59a25b5f483f7055523504925d16ab23\n",
                    "",
                ),
            ),
            (
                "duplicate object row",
                valid.replace(
                    "object=ec_runtime.o\t7\td92c6a81b2ff50096bcda80885427d1f59a25b5f483f7055523504925d16ab23\n",
                    "object=ec_runtime.o\t7\td92c6a81b2ff50096bcda80885427d1f59a25b5f483f7055523504925d16ab23\nobject=ec_runtime.o\t7\td92c6a81b2ff50096bcda80885427d1f59a25b5f483f7055523504925d16ab23\n",
                ),
            ),
            (
                "reordered link inputs",
                mutated(
                    "link=ec_runtime.o\nlink=ec_module_aaaaaaaaaaaa.o",
                    "link=ec_module_aaaaaaaaaaaa.o\nlink=ec_runtime.o",
                ),
            ),
            (
                "unexpected link input",
                mutated(
                    "link=ec_module_aaaaaaaaaaaa.o",
                    "link=ec_module_aaaaaaaaaaaa.o\nlink=intruder.o",
                ),
            ),
            ("unsafe module identity", mutated("module=local:main", "module=../escape")),
            ("profile mismatch", mutated("profile=debug", "profile=release")),
            (
                "dependency completeness overclaim",
                mutated("dependencies_complete=false", "dependencies_complete=true"),
            ),
            (
                "non-digest source fingerprint",
                mutated("sources_sha256=aaaaaaaa", "sources_sha256=zzzzzzzz"),
            ),
            (
                "unavailable source evidence",
                mutated(&format!("sources_sha256={}", manifest_digest('a')), "sources_sha256=unavailable"),
            ),
            (
                "duplicate scalar field",
                mutated("compiler=ec-0.0.1\n", "compiler=ec-0.0.1\ncompiler=ec-0.0.1\n"),
            ),
            (
                "unknown key",
                mutated("runtime_abi=1\n", "runtime_abi=1\nunknown_field=value\n"),
            ),
            (
                "compiler identity mismatch",
                mutated("compiler=ec-0.0.1", "compiler=ec-9.9.9"),
            ),
            ("runtime ABI mismatch", mutated("runtime_abi=1", "runtime_abi=2")),
            (
                "toolchain version mismatch",
                mutated("toolchain_version=clang 1", "toolchain_version=clang 2"),
            ),
            ("toolchain identity mismatch", mutated("toolchain=cc", "toolchain=gcc")),
            (
                "valid-looking but incorrect source digest",
                mutated(
                    &format!("sources_sha256={}", manifest_digest('a')),
                    &format!("sources_sha256={}", manifest_digest('e')),
                ),
            ),
            (
                "valid-looking but incorrect dependency fingerprint",
                mutated(
                    &format!("dependencies_sha256={}", manifest_digest('b')),
                    &format!("dependencies_sha256={}", manifest_digest('f')),
                ),
            ),
            (
                "valid-looking but incorrect module source digest",
                mutated(
                    &format!("main.e#{}", manifest_digest('c')),
                    &format!("main.e#{}", manifest_digest('9')),
                ),
            ),
            (
                "valid-looking but incorrect ABI fingerprint",
                mutated(
                    &format!("\t{}\n", manifest_digest('d')),
                    &format!("\t{}\n", manifest_digest('8')),
                ),
            ),
            (
                "capability mismatch",
                mutated("memory=false,string=false", "memory=true,string=false"),
            ),
            ("unexpected math library", mutated("link=ec_runtime.o", "math_library=m\nlink=ec_runtime.o")),
            (
                "unresolved native library record",
                mutated("capabilities=", "native_library=doubler#unresolved\ncapabilities="),
            ),
            ("unsupported manifest version", mutated("format=ec-manifest-v1", "format=ec-manifest-v2")),
            ("missing required field", mutated("runtime_abi=1\n", "")),
            (
                "malformed native input record",
                mutated("native_sources=\n", "native_sources=helper.c\n"),
            ),
            (
                "object size mismatch",
                mutated("object=ec_runtime.o\t7\t", "object=ec_runtime.o\t8\t"),
            ),
            (
                "valid-looking but incorrect object digest",
                mutated(
                    "object=ec_runtime.o\t7\td92c",
                    &format!("object=ec_runtime.o\t7\t{}", &manifest_digest('7')[..4]),
                ),
            ),
        ];
        for (label, mutation) in cases {
            assert_ne!(mutation, valid, "{label}: mutation did not apply");
            fs::write(&manifest, mutation).expect("mutated manifest");
            assert!(
                validate_build_manifest(&manifest, &expected, &objects).is_err(),
                "{label} was accepted"
            );
        }

        // Corruption on disk is detected even when the manifest is authentic.
        fs::write(&manifest, &valid).expect("restore valid");
        fs::write(objects.join("ec_runtime.o"), b"").expect("empty object");
        assert!(validate_build_manifest(&manifest, &expected, &objects).is_err());
        fs::write(objects.join("ec_runtime.o"), b"runtime").expect("restore runtime");
        fs::write(objects.join("ec_runtime.o"), b"runtimf").expect("corrupted object");
        assert!(validate_build_manifest(&manifest, &expected, &objects).is_err());
        fs::write(objects.join("ec_runtime.o"), b"runtime").expect("restore runtime");
        fs::remove_file(objects.join("ec_runtime.o")).expect("remove object");
        assert!(validate_build_manifest(&manifest, &expected, &objects).is_err());

        // Native library records bind a resolved path and digest, and an
        // unresolved record can never be validated.
        fs::write(objects.join("ec_runtime.o"), b"runtime").expect("restore runtime object");
        let mut with_library = sample_expected_manifest();
        with_library.native_libraries = vec![format!(
            "doubler#{}/libdoubler.a#{}",
            root.display(),
            manifest_digest('1')
        )];
        let library_manifest = root.join("ec_manifest_library");
        fs::write(&library_manifest, with_library.render()).expect("library manifest");
        validate_build_manifest(&library_manifest, &with_library, &objects)
            .expect("resolved native library record");
        let tampered = with_library
            .render()
            .replace("doubler#", "doubler#unresolved#doubler#");
        fs::write(&library_manifest, tampered).expect("tampered library record");
        assert!(validate_build_manifest(&library_manifest, &with_library, &objects).is_err());

        let first = root.join("same-name.txt");
        fs::write(&first, b"one").expect("first");
        let first_hash = file_content_sha256(&first).expect("first hash");
        fs::write(&first, b"two").expect("second");
        assert_ne!(
            first_hash,
            file_content_sha256(&first).expect("second hash")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reserved_lock_resources_are_never_publish_destinations() {
        let root = workspace("reserved-lock");
        let source = root.join("main.e");
        fs::write(&source, b"source").expect("source");
        let reserved = root.join(lock_resource_name("program"));
        assert!(is_reserved_lock_resource(&reserved));
        assert!(!is_reserved_lock_resource(&root.join("program")));
        assert!(!is_reserved_lock_resource(&root.join(".ec-lock")));
        let error = validate_output_target(&source, &reserved, "executable")
            .expect_err("reserved lock resource must be rejected");
        assert!(
            error
                .message
                .contains("reserved for compiler lock resources"),
            "{}",
            error.message
        );
        let error = DestinationLock::acquire(&reserved).expect_err("reserved lock");
        assert!(error
            .message
            .contains("reserved for compiler lock resources"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn lock_identity_replacement_is_detected_before_publication() {
        let root = workspace("lock-identity");
        let destination = root.join("program");
        let lock = DestinationLock::acquire(&destination).expect("lock");
        lock.verify().expect("fresh lock is authoritative");
        // Replace the lock resource behind the holder's back.
        let lock_path = root.join(".program.ec-lock");
        fs::remove_file(&lock_path).expect("unlink lock resource");
        fs::write(&lock_path, b"").expect("replacement lock resource");
        let error = lock.verify().expect_err("replacement must be detected");
        assert!(
            error
                .message
                .contains("no longer protected by an authoritative lock"),
            "{}",
            error.message
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn interrupted_install_keeps_the_previous_artifact_at_the_destination() {
        let root = workspace("atomic-install");
        let staging = root.join("staging");
        fs::create_dir_all(&staging).expect("staging");
        let destination = root.join("program");
        fs::write(&destination, b"OLD-EXE").expect("previous artifact");
        let staged = staging.join("program.new");
        fs::write(&staged, b"NEW-EXE").expect("staged artifact");

        // The backup is a hard link, so the previous artifact stays installed
        // while the new one is being renamed into place.
        let published = publish_file(&staged, &destination, &staging).expect("publish");
        assert_eq!(fs::read(&destination).expect("new artifact"), b"NEW-EXE");
        let backup = published.backup.clone().expect("backup");
        assert_eq!(fs::read(&backup).expect("previous artifact"), b"OLD-EXE");
        published.rollback().expect("rollback");
        assert_eq!(fs::read(&destination).expect("restored"), b"OLD-EXE");
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_destination_resolves_to_the_locked_object() {
        let root = workspace("symlink-target");
        let real = root.join("real.bin");
        fs::write(&real, b"old").expect("real target");
        let link = root.join("alias");
        std::os::unix::fs::symlink(&real, &link).expect("symlink");
        let resolved = resolve_publish_target(&link).expect("resolved");
        assert_eq!(resolved, fs::canonicalize(&real).expect("canonical real"));
        let staging = root.join("staging");
        fs::create_dir_all(&staging).expect("staging");
        let staged = staging.join("new.bin");
        fs::write(&staged, b"new").expect("staged");
        publish_file(&staged, &resolved, &staging)
            .expect("publish")
            .commit()
            .expect("commit");
        assert!(
            fs::symlink_metadata(&link)
                .expect("link metadata")
                .file_type()
                .is_symlink(),
            "the symbolic link must be preserved"
        );
        assert_eq!(fs::read(&real).expect("target content"), b"new");
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn destination_locks_serialize_the_same_output_and_clean_up() {
        let root = workspace("destination-lock");
        let destination = root.join("program");
        let first = DestinationLock::acquire(&destination).expect("first lock");
        let second = DestinationLock::acquire(&destination).expect_err("second lock");
        assert!(second.message.contains("locked by another build"));
        drop(first);
        assert!(
            root.join(".program.ec-lock").exists(),
            "the inert OS lock sidecar is intentionally persistent"
        );
        let third = DestinationLock::acquire(&destination).expect("lock after drop");
        drop(third);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn inert_lock_metadata_is_never_used_to_steal_a_lock() {
        let root = workspace("inert-lock");
        let destination = root.join("program");
        let lock = root.join(".program.ec-lock");
        fs::write(&lock, "pid=999999999\n").expect("inert metadata");
        let acquired = DestinationLock::acquire(&destination).expect("OS lock acquisition");
        drop(acquired);
        assert!(lock.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn native_header_include_policy_is_platform_aware() {
        let error = native_header_include("bad\"name.h").expect_err("quote");
        assert!(error.message.contains("cannot be represented"));
        let error = native_header_include("bad\nname.h").expect_err("newline");
        assert!(error.message.contains("cannot be represented"));

        #[cfg(not(windows))]
        {
            let value = native_header_include("back\\slash.h").expect("unix backslash");
            assert!(value.ends_with("back\\slash.h"));
        }
        #[cfg(windows)]
        {
            let value = native_header_include("nested\\header.h").expect("windows separator");
            assert!(value.ends_with("nested/header.h"));
        }
    }
}
