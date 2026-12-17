//! Compiler driver shared by `check`, `build`, `run` and `translate`.
//!
//! Native builds use isolated staging directories and publish artifacts only
//! after the compiler exits successfully and the staged executable has been
//! verified. Existing destinations are kept if compilation fails.

use std::fs;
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
    let executable = normalize_executable(output.unwrap_or_else(|| default_output(path)));
    let source = Path::new(path);

    validate_output_target(source, &executable, "executable")?;
    let protected = protected_build_inputs(&checked, &native);
    reject_protected_collision(&protected, &executable, "executable")?;
    let c_destination = if keep_c {
        let c_path = generated_c_destination(&executable)?;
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

    if separate_enabled() {
        return build_separate(&checked, &executable, profile, keep_c, &native);
    }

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
    layout.publish()?;

    println!("built `{}`", executable.display());
    if let Some(c_path) = c_destination {
        eprintln!("kept generated C at `{}`", c_path.display());
    }
    Ok(ExitCode::SUCCESS)
}

fn separate_enabled() -> bool {
    matches!(
        std::env::var("EC_SEPARATE_COMPILATION").as_deref(),
        Ok("1") | Ok("true")
    )
}

#[allow(clippy::too_many_arguments)]
fn write_build_manifest(
    path: &Path,
    checked: &Checked,
    native: &NativeOptions,
    profile: BuildProfile,
    compiler: &toolchain::NativeCompiler,
    modules: &[(String, String)],
    objects: &[String],
    libraries: &[&str],
) -> Result<(), Failure> {
    let mut sources: Vec<&str> = checked.sources.iter().map(SourceFile::name).collect();
    sources.sort_unstable();
    let source_digest = sha256_hex(sources.join("\n").as_bytes());
    let native_sources = native
        .sources
        .iter()
        .map(|path| {
            fs::read(path)
                .map(|bytes| sha256_hex(&bytes))
                .unwrap_or_else(|_| "unreadable".to_string())
        })
        .collect::<Vec<_>>()
        .join(",");
    let mut text = String::new();
    text.push_str("format=ec-manifest-v1\n");
    text.push_str(&format!("compiler={}\n", env!("CARGO_PKG_VERSION")));
    text.push_str("runtime_abi=1\n");
    text.push_str(&format!(
        "target={}-{}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    text.push_str(&format!("toolchain={}\n", compiler.program));
    text.push_str(&format!(
        "profile={}\n",
        if profile.is_debug() {
            "debug"
        } else {
            "release"
        }
    ));
    text.push_str(&format!("sources_sha256={source_digest}\n"));
    text.push_str(&format!("native_sources_sha256={native_sources}\n"));
    for (identity, object) in modules {
        text.push_str(&format!("module={identity}\t{object}\n"));
    }
    for object in objects {
        text.push_str(&format!("object={object}\n"));
    }
    for library in libraries {
        text.push_str(&format!("library={library}\n"));
    }
    for library in &native.libraries {
        text.push_str(&format!("native_library={library}\n"));
    }
    fs::write(path, text).map_err(|error| {
        Failure::usage(format!(
            "cannot write build manifest `{}`: {error}",
            path.display()
        ))
    })
}

fn validate_build_manifest(path: &Path, objects: &[String]) -> Result<(), Failure> {
    let text = fs::read_to_string(path).map_err(|error| {
        Failure::usage(format!(
            "cannot read build manifest `{}`: {error}",
            path.display()
        ))
    })?;
    let mut lines = text.lines();
    if lines.next() != Some("format=ec-manifest-v1") {
        return Err(Failure::usage("unsupported build manifest format"));
    }
    let mut seen_objects = 0usize;
    for line in lines {
        let Some(value) = line.strip_prefix("object=") else {
            continue;
        };
        if !objects.iter().any(|object| object == value) {
            return Err(Failure::usage(format!(
                "build manifest references unknown object `{value}`"
            )));
        }
        seen_objects += 1;
    }
    if seen_objects != objects.len() {
        return Err(Failure::usage(
            "build manifest does not list every generated object",
        ));
    }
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
    let prelude = PreludeProgram::load().map_err(|error| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {error}"),
        code: None,
    })?;
    let generated = generate_separate(CodegenInput {
        program: &checked.semantic.program,
        symbols: &checked.semantic.symbols,
        types: &checked.semantic.types,
        prelude: &prelude,
        source: &checked.source,
        sources: Some(&checked.sources),
        native_headers: &native.headers,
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
    fs::write(staging.join("ec_program.h"), &generated.header_source).map_err(|error| {
        Failure::usage(format!("cannot write generated module header: {error}"))
    })?;
    fs::write(staging.join("ec_runtime.c"), &generated.runtime_source)
        .map_err(|error| Failure::usage(format!("cannot write generated runtime unit: {error}")))?;
    let object_directory = staging.join("objects");
    fs::create_dir_all(&object_directory)
        .map_err(|error| Failure::usage(format!("cannot create object directory: {error}")))?;
    let extension = if cfg!(windows) { "obj" } else { "o" };
    let mut units: Vec<(String, PathBuf)> =
        vec![("ec_runtime.c".to_string(), staging.join("ec_runtime.c"))];
    let mut module_objects: Vec<(String, String)> = Vec::new();
    for module in &generated.modules {
        let digest = sha256_hex(module.identity.as_bytes());
        let short = &digest[..12];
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
        module_objects.push((module.identity.clone(), format!("ec_module_{short}.o")));
        units.push((file_name, path));
    }

    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    let mut objects = Vec::with_capacity(units.len());
    let mut object_names = Vec::with_capacity(units.len());
    for (index, (name, path)) in units.iter().enumerate() {
        let object_name = if index == 0 {
            format!("ec_runtime.{extension}")
        } else {
            let module_index = index - 1;
            let stem = module_objects[module_index]
                .1
                .strip_suffix(".o")
                .unwrap_or(&module_objects[module_index].1);
            format!("{stem}.{extension}")
        };
        object_names.push(object_name.clone());
        let object = object_directory.join(&object_name);
        toolchain::compile_object(
            &compiler,
            path,
            &object,
            profile.is_debug(),
            std::slice::from_ref(&staging),
        )
        .map_err(|error| {
            native_failure(toolchain::ToolchainError {
                message: format!("while compiling `{name}`: {}", error.message),
                diagnostics: error.diagnostics,
            })
        })?;
        objects.push(object);
    }
    let manifest_path = staging.join("ec_manifest");
    write_build_manifest(
        &manifest_path,
        checked,
        native,
        profile,
        &compiler,
        &module_objects,
        &object_names,
        &generated.link_libraries,
    )?;
    validate_build_manifest(&manifest_path, &object_names)?;
    toolchain::link_objects(
        &compiler,
        &objects,
        &native_link_inputs(native),
        &layout.executable_path,
        &generated.link_libraries,
        profile.is_debug(),
    )
    .map_err(native_failure)?;
    verify_native_artifact(&layout.executable_path)?;
    layout.publish()?;
    println!("built `{}`", executable.display());
    Ok(ExitCode::SUCCESS)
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
            validate_output_target(source, &destination, "C output")?;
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

struct BuildLayout {
    destination: PathBuf,
    c_destination: Option<PathBuf>,
    staging: TempDirectory,
    c_path: PathBuf,
    executable_path: PathBuf,
}

impl BuildLayout {
    fn new(destination: &Path, c_destination: Option<PathBuf>) -> Result<Self, Failure> {
        let parent = parent_directory(destination)?;
        let staging = TempDirectory::new_in(parent, "ec-build")?;
        let executable_name = checked_file_name(destination)?;
        let executable_path = staging.path().join(executable_name);
        let c_path = staging.path().join("ec-program.c");
        Ok(Self {
            destination: destination.to_path_buf(),
            c_destination,
            staging,
            c_path,
            executable_path,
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

    fn publish(&mut self) -> Result<(), Failure> {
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

struct PublishError {
    message: String,
    recovery: Option<PathBuf>,
}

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

/// Move a staged file into place, preserving the previous destination until the
/// new file is successfully installed.
fn publish_file(
    staged: &Path,
    destination: &Path,
    staging: &Path,
) -> Result<PublishedFile, PublishError> {
    let metadata = fs::metadata(staged).map_err(|error| PublishError {
        message: format!("staged artifact is missing: {error}"),
        recovery: None,
    })?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(PublishError {
            message: "staged artifact is missing or empty".to_string(),
            recovery: None,
        });
    }
    let backup = if destination.exists() {
        let name = destination
            .file_name()
            .map(|name| name.to_string_lossy().replace(['/', '\\'], "_"))
            .unwrap_or_else(|| "artifact".to_string());
        let backup = staging.join(format!("previous-{name}"));
        if backup.exists() {
            fs::remove_file(&backup).map_err(|error| PublishError {
                message: format!("cannot remove stale backup `{}`: {error}", backup.display()),
                recovery: None,
            })?;
        }
        fs::rename(destination, &backup).map_err(|error| PublishError {
            message: format!(
                "cannot stage existing destination `{}` for replacement: {error}",
                destination.display()
            ),
            recovery: None,
        })?;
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
                return Err(PublishError {
                    message: "simulated publication failure".to_string(),
                    recovery: Some(backup),
                });
            }
            match fs::rename(&backup, destination) {
                Ok(()) => {
                    return Err(PublishError {
                        message: "simulated publication failure (destination restored)".to_string(),
                        recovery: None,
                    })
                }
                Err(error) => {
                    return Err(PublishError {
                        message: format!(
                            "simulated publication failure and restoration failure: {error}"
                        ),
                        recovery: Some(backup),
                    })
                }
            }
        }
        return Err(PublishError {
            message: "simulated publication failure".to_string(),
            recovery: None,
        });
    }

    match fs::rename(staged, destination) {
        Ok(()) => Ok(PublishedFile {
            destination: destination.to_path_buf(),
            backup,
        }),
        Err(error) => {
            if let Some(backup) = backup {
                #[cfg(test)]
                if std::env::var("EC_TEST_FAIL_RESTORE").is_ok() {
                    return Err(PublishError {
                        message: format!("cannot install `{}`: {error}", destination.display()),
                        recovery: Some(backup),
                    });
                }
                match fs::rename(&backup, destination) {
                    Ok(()) => Err(PublishError {
                        message: format!(
                            "cannot install `{}`: {error} (previous destination restored)",
                            destination.display()
                        ),
                        recovery: None,
                    }),
                    Err(restore_error) => Err(PublishError {
                        message: format!(
                            "cannot install `{}`: {error}; cannot restore previous destination: {restore_error}",
                            destination.display()
                        ),
                        recovery: Some(backup),
                    }),
                }
            } else {
                Err(PublishError {
                    message: format!("cannot install `{}`: {error}", destination.display()),
                    recovery: None,
                })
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
        native_header_include, publish_file, read_source_bounded, BuildLayout, PublishedFile,
        MAX_SOURCE_BYTES,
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

        // Restoration failure: backup remains and staging is preserved.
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
        assert!(!executable.exists());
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
