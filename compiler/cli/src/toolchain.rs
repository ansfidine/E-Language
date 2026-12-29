//! Native compiler detection and safe process invocation.
//!
//! No shell is used: every compiler is spawned with an explicit argument
//! vector. Source paths and output paths may contain spaces. Toolchains are
//! never downloaded or installed automatically.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilerKind {
    /// GCC/Clang-style driver (`-std=c17`, `-o`).
    Gnu,
    /// Microsoft `cl` (`/std:c17`, `/Fe:`).
    Msvc,
}

#[derive(Debug, Clone)]
pub struct NativeCompiler {
    pub program: String,
    pub kind: CompilerKind,
}

#[derive(Debug)]
pub struct ToolchainError {
    pub message: String,
    pub diagnostics: String,
}

impl ToolchainError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            diagnostics: String::new(),
        }
    }

    fn with_diagnostics(message: impl Into<String>, diagnostics: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            diagnostics: diagnostics.into(),
        }
    }
}

/// Detect a usable native C17 compiler.
///
/// `EC_CC` and `CC` are honoured first (an executable name or path, not a
/// shell command). Otherwise the platform candidates are probed.
pub fn detect() -> Result<NativeCompiler, ToolchainError> {
    let mut candidates: Vec<(String, CompilerKind)> = Vec::new();
    for variable in ["EC_CC", "CC"] {
        if let Ok(value) = std::env::var(variable) {
            if !value.trim().is_empty() {
                let kind = kind_for(&value);
                candidates.push((value, kind));
            }
        }
    }
    #[cfg(windows)]
    let defaults = ["cl", "clang", "gcc", "cc"];
    #[cfg(not(windows))]
    let defaults = ["cc", "gcc", "clang"];
    for program in defaults {
        candidates.push((program.to_string(), kind_for(program)));
    }

    let mut failures = Vec::new();
    let explicit_count = usize::from(std::env::var("EC_CC").is_ok() || std::env::var("CC").is_ok());
    for (index, (program, kind)) in candidates.into_iter().enumerate() {
        match probe(&program, kind) {
            Ok(()) => {
                let explicit = index < explicit_count;
                if explicit {
                    return Ok(NativeCompiler { program, kind });
                }
                match probe_c17(&program, kind) {
                    Ok(()) => return Ok(NativeCompiler { program, kind }),
                    Err(error) => failures.push(format!("{program}: {error}")),
                }
            }
            Err(error) => failures.push(format!("{program}: {error}")),
        }
    }
    Err(ToolchainError::new(format!(
        "no usable C17 compiler found (tried {}). Install GCC or Clang (or use \
         `EC_CC` to select a compiler). On Windows, run from a Visual Studio \
         developer prompt or install LLVM/MinGW.",
        failures.join("; ")
    )))
}

fn kind_for(program: &str) -> CompilerKind {
    let name = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program)
        .to_ascii_lowercase();
    if name == "cl" || name == "cl.exe" || name.contains("clang-cl") {
        CompilerKind::Msvc
    } else {
        CompilerKind::Gnu
    }
}

fn probe(program: &str, kind: CompilerKind) -> Result<(), String> {
    let mut command = Command::new(program);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    match kind {
        CompilerKind::Gnu => {
            command.arg("--version");
        }
        CompilerKind::Msvc => {
            command.args(["/nologo", "/Bv"]);
        }
    }
    let output = command
        .output()
        .map_err(|error| format!("cannot run ({error})"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    match kind {
        CompilerKind::Gnu => {
            if output.status.success() {
                Ok(())
            } else {
                Err("version probe failed".to_string())
            }
        }
        CompilerKind::Msvc => {
            // `cl /Bv` may exit nonzero after printing the banner. Presence of
            // the Microsoft banner is the reliable availability signal.
            if text.to_ascii_lowercase().contains("microsoft") {
                Ok(())
            } else {
                Err("not a Microsoft C compiler".to_string())
            }
        }
    }
}

/// Validate that the detected compiler can actually compile and run C17, not
/// merely print a version banner. Explicit `EC_CC`/`CC` overrides are trusted
/// after the version probe so wrapper scripts remain usable.
fn probe_c17(program: &str, kind: CompilerKind) -> Result<(), String> {
    let probe = ProbeDirectory::new()?;
    let c_path = probe.path().join("probe.c");
    let exe_path = probe.path().join(executable_name("probe"));
    std::fs::write(
        &c_path,
        "#include <stdint.h>\nint main(void) { int32_t value = 41; value = value + 1; return value == 42 ? 0 : 1; }\n",
    )
    .map_err(|error| format!("cannot write C17 probe: {error}"))?;
    let compiler = NativeCompiler {
        program: program.to_string(),
        kind,
    };
    compile(
        &compiler,
        &c_path,
        &exe_path,
        false,
        probe.path(),
        &[],
        &NativeLinkInputs::default(),
    )
    .map_err(|error| format!("C17 probe failed: {}", error.message))?;
    let status = Command::new(&exe_path)
        .status()
        .map_err(|error| format!("cannot execute C17 probe: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("C17 probe executable failed".to_string())
    }
}

struct ProbeDirectory {
    path: PathBuf,
}

impl ProbeDirectory {
    fn new() -> Result<Self, String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = std::fs::DirBuilder::new();
            builder.mode(0o700);
            builder
        };
        #[cfg(not(unix))]
        let builder = std::fs::DirBuilder::new();
        for attempt in 0..16u32 {
            let path = std::env::temp_dir().join(format!(
                "ec-c17-probe-{}-{stamp}-{attempt}",
                std::process::id()
            ));
            match builder.create(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("cannot create C17 probe directory: {error}")),
            }
        }
        Err("cannot create a unique C17 probe directory".to_string())
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ProbeDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Native source/include/library inputs supplied by the user.
#[derive(Debug, Default)]
pub struct NativeLinkInputs<'a> {
    pub sources: &'a [PathBuf],
    pub include_dirs: &'a [PathBuf],
    pub libraries: &'a [String],
    pub library_dirs: &'a [PathBuf],
}

/// Compile a generated C file to a native executable.
/// Resolve an MSVC library name against all explicit search directories.
///
/// Explicit directories take precedence over the toolchain's default `LIB`
/// search path. A name found in more than one directory is ambiguous and is
/// rejected instead of silently selecting an unrelated file.
fn resolve_msvc_library(name: &str, directories: &[PathBuf]) -> Result<PathBuf, ToolchainError> {
    let explicit = Path::new(name);
    if explicit.extension().is_some() {
        if explicit.is_file() {
            return Ok(explicit.to_path_buf());
        }
        return Err(ToolchainError::new(format!(
            "native library `{name}` does not exist or is not a file"
        )));
    }
    let file_name = format!("{name}.lib");
    let mut candidates: Vec<PathBuf> = Vec::new();
    for directory in directories {
        let candidate = directory.join(&file_name);
        if candidate.is_file() {
            let identity = std::fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone());
            if !candidates.iter().any(|existing| {
                std::fs::canonicalize(existing).unwrap_or_else(|_| existing.clone()) == identity
            }) {
                candidates.push(candidate);
            }
        }
    }
    match candidates.len() {
        0 if directories.is_empty() => Ok(PathBuf::from(file_name)),
        0 => Err(ToolchainError::new(format!(
            "native library `{name}` was not found in the explicit search directories: {}",
            directories
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
        1 => Ok(candidates.remove(0)),
        _ => Err(ToolchainError::new(format!(
            "ambiguous native library `{name}` found in multiple search directories: {}; remove the duplicate or pass an explicit library file",
            candidates
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// Resolve a Unix library name against all explicit search directories.
///
/// The compiler does not choose between duplicate names in different
/// directories; the linker remains responsible for choosing between static and
/// shared variants within one directory.
fn resolve_unix_library(name: &str, directories: &[PathBuf]) -> Result<(), ToolchainError> {
    let file_names = [
        format!("lib{name}.so"),
        format!("lib{name}.dylib"),
        format!("lib{name}.a"),
    ];
    let mut locations: Vec<PathBuf> = Vec::new();
    for directory in directories {
        for file_name in &file_names {
            let candidate = directory.join(file_name);
            if candidate.is_file() {
                let identity =
                    std::fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone());
                let parent = identity.parent().map(Path::to_path_buf);
                if !locations
                    .iter()
                    .any(|existing| existing.parent().map(Path::to_path_buf) == parent)
                {
                    locations.push(candidate);
                }
                break;
            }
        }
    }
    if locations.len() > 1 {
        return Err(ToolchainError::new(format!(
            "ambiguous native library `{name}` found in multiple search directories: {}; remove the duplicate or pass explicit library paths",
            locations
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }
    Ok(())
}

/// Compile one generated C unit to a native object.
pub fn compile_object(
    compiler: &NativeCompiler,
    c_path: &Path,
    object_path: &Path,
    debug: bool,
    include_dirs: &[PathBuf],
) -> Result<(), ToolchainError> {
    let mut command = Command::new(&compiler.program);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    match compiler.kind {
        CompilerKind::Gnu => {
            command
                .arg("-std=c17")
                .arg("-Wall")
                .arg("-Wextra")
                .arg("-Werror")
                .arg("-pedantic")
                .arg("-ffp-contract=off");
            if debug {
                command.arg("-O0").arg("-g").arg("-DEC_DEBUG=1");
            } else {
                command.arg("-O2");
            }
            for directory in include_dirs {
                command.arg("-I").arg(directory);
            }
            command.arg("-c").arg(c_path).arg("-o").arg(object_path);
        }
        CompilerKind::Msvc => {
            command
                .arg("/nologo")
                .arg("/std:c17")
                .arg("/W4")
                .arg("/WX")
                .arg("/fp:precise");
            if debug {
                command.arg("/Od").arg("/Zi").arg("/FS").arg("/DEC_DEBUG=1");
            } else {
                command.arg("/O2");
            }
            for directory in include_dirs {
                command.arg(format!("/I{}", directory.display()));
            }
            command
                .arg("/c")
                .arg(c_path)
                .arg(format!("/Fo:{}", object_path.display()));
            if debug {
                let pdb = object_path.with_extension("pdb");
                command.arg(format!("/Fd:{}", pdb.display()));
            }
        }
    }
    finish_toolchain(command, compiler, "compile")
}

/// Link generated objects and native inputs into an executable.
pub fn link_objects(
    compiler: &NativeCompiler,
    objects: &[PathBuf],
    native: &NativeLinkInputs<'_>,
    executable: &Path,
    link_libraries: &[&str],
    debug: bool,
    pdb_directory: &Path,
) -> Result<(), ToolchainError> {
    let mut command = Command::new(&compiler.program);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    match compiler.kind {
        CompilerKind::Gnu => {
            command
                .arg("-std=c17")
                .arg("-Wall")
                .arg("-Wextra")
                .arg("-Werror")
                .arg("-pedantic")
                .arg("-ffp-contract=off");
            if debug {
                command.arg("-O0").arg("-g");
            } else {
                command.arg("-O2");
            }
            for directory in native.include_dirs {
                command.arg("-I").arg(directory);
            }
            command.arg("-o").arg(executable);
            for object in objects {
                command.arg(object);
            }
            for source in native.sources {
                command.arg(source);
            }
            for directory in native.library_dirs {
                command.arg("-L").arg(directory);
            }
            for library in link_libraries {
                command.arg(format!("-l{library}"));
            }
            for library in native.libraries {
                resolve_unix_library(library, native.library_dirs)?;
                command.arg(format!("-l{library}"));
            }
        }
        CompilerKind::Msvc => {
            command
                .arg("/nologo")
                .arg("/std:c17")
                .arg("/W4")
                .arg("/WX")
                .arg("/fp:precise")
                .arg(format!("/Fe:{}", executable.display()));
            if debug {
                command.arg("/DEBUG");
                command.arg(format!(
                    "/PDB:{}",
                    pdb_directory.join("ec-program.pdb").display()
                ));
            }
            for object in objects {
                command.arg(object);
            }
            for source in native.sources {
                command.arg(source);
            }
            for directory in native.include_dirs {
                command.arg(format!("/I{}", directory.display()));
            }
            if !native.libraries.is_empty() || !native.library_dirs.is_empty() {
                command.arg("/link");
                for directory in native.library_dirs {
                    command.arg(format!("/LIBPATH:{}", directory.display()));
                }
                for library in native.libraries {
                    command.arg(resolve_msvc_library(library, native.library_dirs)?);
                }
            }
        }
    }
    finish_toolchain(command, compiler, "link")
}

fn finish_toolchain(
    mut command: Command,
    compiler: &NativeCompiler,
    phase: &str,
) -> Result<(), ToolchainError> {
    let output = command.output().map_err(|error| {
        ToolchainError::new(format!(
            "cannot run native compiler `{}` ({phase}): {error}",
            compiler.program
        ))
    })?;
    if output.status.success() {
        return Ok(());
    }
    let mut diagnostics = String::new();
    diagnostics.push_str(&String::from_utf8_lossy(&output.stdout));
    diagnostics.push_str(&String::from_utf8_lossy(&output.stderr));
    Err(ToolchainError::with_diagnostics(
        format!(
            "native compiler `{}` failed during {phase} with status {}",
            compiler.program, output.status
        ),
        diagnostics,
    ))
}

pub fn compile(
    compiler: &NativeCompiler,
    c_path: &Path,
    executable: &Path,
    debug: bool,
    object_directory: &Path,
    link_libraries: &[&str],
    native: &NativeLinkInputs<'_>,
) -> Result<(), ToolchainError> {
    let mut command = Command::new(&compiler.program);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    match compiler.kind {
        CompilerKind::Gnu => {
            command
                .arg("-std=c17")
                .arg("-Wall")
                .arg("-Wextra")
                .arg("-Werror")
                .arg("-pedantic")
                .arg("-ffp-contract=off");
            if debug {
                command.arg("-O0").arg("-g").arg("-DEC_DEBUG=1");
            } else {
                command.arg("-O2");
            }
            for directory in native.include_dirs {
                command.arg("-I").arg(directory);
            }
            command.arg("-o").arg(executable).arg(c_path);
            for source in native.sources {
                command.arg(source);
            }
            for directory in native.library_dirs {
                command.arg("-L").arg(directory);
            }
            for library in link_libraries {
                command.arg(format!("-l{library}"));
            }
            for library in native.libraries {
                resolve_unix_library(library, native.library_dirs)?;
                command.arg(format!("-l{library}"));
            }
        }
        CompilerKind::Msvc => {
            command
                .arg("/nologo")
                .arg("/std:c17")
                .arg("/W4")
                .arg("/WX")
                .arg("/fp:precise");
            if debug {
                let pdb = object_directory.join("ec_program.pdb");
                command
                    .arg("/Od")
                    .arg("/Zi")
                    .arg("/FS")
                    .arg("/DEC_DEBUG=1")
                    .arg(format!("/Fd:{}", pdb.display()));
            } else {
                command.arg("/O2");
            }
            for directory in native.include_dirs {
                command.arg(format!("/I{}", directory.display()));
            }
            command
                .arg(format!("/Fe:{}", executable.display()))
                .arg(format!("/Fo{}\\", object_directory.display()))
                .arg(c_path);
            for source in native.sources {
                command.arg(source);
            }
            if !native.libraries.is_empty() || !native.library_dirs.is_empty() {
                command.arg("/link");
                for directory in native.library_dirs {
                    command.arg(format!("/LIBPATH:{}", directory.display()));
                }
                for library in native.libraries {
                    command.arg(resolve_msvc_library(library, native.library_dirs)?);
                }
            }
            // The Microsoft C runtime provides the math symbols used by the
            // generated display helpers; no separate `m` library is linked.
        }
    }
    let output = command.output().map_err(|error| {
        ToolchainError::new(format!(
            "cannot run native compiler `{}`: {error}",
            compiler.program
        ))
    })?;
    if output.status.success() {
        return Ok(());
    }
    let mut diagnostics = String::new();
    diagnostics.push_str(&String::from_utf8_lossy(&output.stdout));
    diagnostics.push_str(&String::from_utf8_lossy(&output.stderr));
    Err(ToolchainError::with_diagnostics(
        format!(
            "native compiler `{}` failed with status {}",
            compiler.program,
            output
                .status
                .code()
                .map(|code| code.to_string())
                .unwrap_or_else(|| "signal".to_string())
        ),
        diagnostics,
    ))
}

/// Return a platform-appropriate executable file name.
pub fn executable_name(stem: &str) -> String {
    #[cfg(windows)]
    {
        format!("{stem}.exe")
    }
    #[cfg(not(windows))]
    {
        stem.to_string()
    }
}
