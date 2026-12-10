//! Compiler driver shared by `check`, `build`, `run` and `translate`.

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
    let generated = generate_for(&checked)?;
    if !generated.has_entry_point {
        return Err(backend_failure(
            "E-C0002",
            "native executable builds require exactly one entry point (`principal`/`main`)",
        ));
    }
    let paths = BuildPaths::new(&executable, keep_c)?;
    paths.write_c(&generated.c_source)?;
    let compiler = toolchain::detect().map_err(toolchain_failure)?;
    toolchain::compile(
        &compiler,
        &paths.c_path,
        &executable,
        profile.is_debug(),
        paths.object_directory(),
        &generated.link_libraries,
    )
    .map_err(native_failure)?;
    if !executable.exists() {
        return Err(Failure {
            exit: 1,
            message: format!(
                "native compiler reported success but did not produce `{}`",
                executable.display()
            ),
        });
    }
    println!("built `{}`", executable.display());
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
    let temp = TempDirectory::new()?;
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
    if !executable.exists() {
        return Err(Failure {
            exit: 1,
            message: format!(
                "native compiler reported success but did not produce `{}`",
                executable.display()
            ),
        });
    }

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
        Some(path) => {
            fs::write(&path, generated.c_source).map_err(|error| {
                Failure::usage(format!(
                    "cannot write C output `{}`: {error}",
                    path.display()
                ))
            })?;
            eprintln!("wrote `{}`", path.display());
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
        if path.extension().is_none() {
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

struct BuildPaths {
    c_path: PathBuf,
    keep_c: bool,
    temp: Option<TempDirectory>,
}

impl BuildPaths {
    fn new(executable: &Path, keep_c: bool) -> Result<Self, Failure> {
        if keep_c {
            let c_path = executable.with_extension("c");
            if let Some(parent) = c_path.parent() {
                if !parent.as_os_str().is_empty() && !parent.exists() {
                    return Err(Failure::usage(format!(
                        "output directory `{}` does not exist",
                        parent.display()
                    )));
                }
            }
            Ok(Self {
                c_path,
                keep_c: true,
                temp: Some(TempDirectory::new()?),
            })
        } else {
            let temp = TempDirectory::new()?;
            let c_path = temp.path().join("ec-program.c");
            Ok(Self {
                c_path,
                keep_c: false,
                temp: Some(temp),
            })
        }
    }

    fn write_c(&self, source: &str) -> Result<(), Failure> {
        fs::write(&self.c_path, source).map_err(|error| {
            Failure::usage(format!(
                "cannot write generated C file `{}`: {error}",
                self.c_path.display()
            ))
        })
    }

    fn object_directory(&self) -> &Path {
        self.temp
            .as_ref()
            .map(TempDirectory::path)
            .unwrap_or_else(|| Path::new("."))
    }
}

impl Drop for BuildPaths {
    fn drop(&mut self) {
        if self.keep_c {
            eprintln!("kept generated C at `{}`", self.c_path.display());
        }
    }
}

struct TempDirectory {
    path: PathBuf,
}

impl TempDirectory {
    fn new() -> Result<Self, Failure> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("ec-build-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).map_err(|error| {
            Failure::usage(format!(
                "cannot create temporary directory `{}`: {error}",
                path.display()
            ))
        })?;
        Ok(Self { path })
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
