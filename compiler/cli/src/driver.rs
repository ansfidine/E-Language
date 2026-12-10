//! Compiler driver shared by `check`, `build`, `run` and `translate`.
//!
//! Native builds use isolated staging directories and publish artifacts only
//! after the compiler exits successfully and the staged executable has been
//! verified. Existing destinations are kept if compilation fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use ec_codegen::{generate, CodegenInput, GeneratedC, PreludeProgram};
use ec_diagnostics::{render, Locale, SourceFile};
use ec_lexer::{decode_source, lex_with_options, LexOptions};
use ec_parser::parse;
use ec_semantic::{analyze, SemanticOutput};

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
}

impl Failure {
    fn source() -> Self {
        Self {
            exit: 1,
            message: String::new(),
        }
    }

    fn usage(message: impl Into<String>) -> Self {
        Self {
            exit: 2,
            message: message.into(),
        }
    }
}

pub struct Checked {
    pub source: SourceFile,
    pub semantic: SemanticOutput,
}

/// Validate the bundled Prelude metadata once per compiler invocation.
pub fn initialize() -> Result<(), Failure> {
    ec_semantic::validate_prelude().map_err(|message| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {message}"),
    })
}

/// Lex, parse and semantically check one source file, printing diagnostics.
pub fn analyze_path(path: &str, diagnostic_locale: Locale) -> Result<Checked, Failure> {
    let bytes =
        fs::read(path).map_err(|error| Failure::usage(format!("cannot read `{path}`: {error}")))?;
    let text = match decode_source(bytes, diagnostic_locale) {
        Ok(text) => text,
        Err(diagnostic) => {
            let source = SourceFile::new(path, String::new());
            eprint!("{}", render(&source, &diagnostic));
            return Err(Failure::source());
        }
    };
    let source = SourceFile::new(path, text);
    let lexed = lex_with_options(&source, LexOptions { diagnostic_locale });
    for diagnostic in lexed.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if lexed.diagnostics.has_errors() {
        return Err(Failure::source());
    }

    let parsed = parse(
        source.text(),
        lexed.tokens,
        lexed.mode,
        lexed.diagnostic_locale,
    );
    for diagnostic in parsed.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if parsed.diagnostics.has_errors() {
        return Err(Failure::source());
    }

    let semantic = analyze(&parsed.program, lexed.diagnostic_locale);
    for diagnostic in semantic.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if semantic.diagnostics.has_errors() {
        return Err(Failure::source());
    }

    Ok(Checked { source, semantic })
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
) -> Result<ExitCode, Failure> {
    let checked = analyze_path(path, diagnostic_locale)?;
    let executable = normalize_executable(output.unwrap_or_else(|| default_output(path)));
    let source = Path::new(path);

    validate_output_target(source, &executable, "executable")?;
    let c_destination = if keep_c {
        let c_path = generated_c_destination(&executable)?;
        validate_output_target(source, &c_path, "generated C file")?;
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

    let generated = generate_for(&checked)?;
    if !generated.has_entry_point {
        return Err(backend_failure(
            "E-C0002",
            "native executable builds require exactly one entry point (`principal`/`main`)",
        ));
    }

    let layout = BuildLayout::new(&executable, c_destination.clone())?;
    layout.write_c(&generated.c_source)?;
    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    toolchain::compile(
        &compiler,
        &layout.c_path,
        &layout.executable_path,
        profile.is_debug(),
        layout.staging.path(),
        &generated.link_libraries,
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

pub fn run(
    path: &str,
    profile: BuildProfile,
    diagnostic_locale: Locale,
) -> Result<ExitCode, Failure> {
    let checked = analyze_path(path, diagnostic_locale)?;
    let generated = generate_for(&checked)?;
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
) -> Result<ExitCode, Failure> {
    let checked = analyze_path(path, diagnostic_locale)?;
    let generated = generate_for(&checked)?;
    match output {
        Some(destination) => {
            let source = Path::new(path);
            validate_output_target(source, &destination, "C output")?;
            let parent = parent_directory(&destination)?;
            let staging = TempDirectory::new_in(parent, "ec-translate")?;
            let staged = staging.path().join("output.c");
            fs::write(&staged, generated.c_source).map_err(|error| {
                Failure::usage(format!(
                    "cannot write staged C output `{}`: {error}",
                    staged.display()
                ))
            })?;
            let published =
                publish_file(&staged, &destination, staging.path()).map_err(|error| {
                    Failure::usage(format!(
                        "cannot publish C output `{}`: {error}",
                        destination.display()
                    ))
                })?;
            published.commit();
            eprintln!("wrote `{}`", destination.display());
        }
        None => print!("{}", generated.c_source),
    }
    Ok(ExitCode::SUCCESS)
}

fn generate_for(checked: &Checked) -> Result<GeneratedC, Failure> {
    let prelude = PreludeProgram::load().map_err(|error| Failure {
        exit: 2,
        message: format!("compiler initialization failed: {error}"),
    })?;
    generate(CodegenInput {
        program: &checked.semantic.program,
        symbols: &checked.semantic.symbols,
        types: &checked.semantic.types,
        prelude: &prelude,
        source: &checked.source,
    })
    .map_err(|error| backend_failure(error.code, error.message))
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
    })?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(Failure {
            exit: 1,
            message: format!(
                "native compiler produced an invalid artifact `{}`",
                path.display()
            ),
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

    fn publish(&self) -> Result<(), Failure> {
        let mut published_c = None;
        if let Some(c_destination) = &self.c_destination {
            let c_staged = self.staging.path().join("ec-program.c");
            let published =
                publish_file(&c_staged, c_destination, self.staging.path()).map_err(|error| {
                    Failure::usage(format!(
                        "cannot publish generated C file `{}`: {error}",
                        c_destination.display()
                    ))
                })?;
            published_c = Some(published);
        }

        match publish_file(
            &self.executable_path,
            &self.destination,
            self.staging.path(),
        ) {
            Ok(published) => {
                published.commit();
                if let Some(published_c) = published_c {
                    published_c.commit();
                }
                Ok(())
            }
            Err(error) => {
                if let Some(published_c) = published_c {
                    published_c.rollback();
                }
                Err(Failure::usage(format!(
                    "cannot publish executable `{}`: {error}",
                    self.destination.display()
                )))
            }
        }
    }
}

struct PublishedFile {
    destination: PathBuf,
    backup: Option<PathBuf>,
}

impl PublishedFile {
    fn commit(self) {
        if let Some(backup) = self.backup {
            let _ = fs::remove_file(backup);
        }
    }

    fn rollback(self) {
        let _ = fs::remove_file(&self.destination);
        if let Some(backup) = self.backup {
            let _ = fs::rename(backup, &self.destination);
        }
    }
}

/// Move a staged file into place, preserving the previous destination until the
/// new file is successfully installed.
fn publish_file(
    staged: &Path,
    destination: &Path,
    staging: &Path,
) -> Result<PublishedFile, std::io::Error> {
    let metadata = fs::metadata(staged)?;
    if !metadata.is_file() || metadata.len() == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "staged artifact is missing or empty",
        ));
    }
    let backup = if destination.exists() {
        let name = destination
            .file_name()
            .map(|name| name.to_string_lossy().replace(['/', '\\'], "_"))
            .unwrap_or_else(|| "artifact".to_string());
        let backup = staging.join(format!("previous-{name}"));
        if backup.exists() {
            fs::remove_file(&backup)?;
        }
        fs::rename(destination, &backup)?;
        Some(backup)
    } else {
        None
    };
    match fs::rename(staged, destination) {
        Ok(()) => Ok(PublishedFile {
            destination: destination.to_path_buf(),
            backup,
        }),
        Err(error) => {
            if let Some(backup) = &backup {
                let _ = fs::rename(backup, destination);
            }
            Err(error)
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
                Ok(()) => return Ok(Self { path }),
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
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
