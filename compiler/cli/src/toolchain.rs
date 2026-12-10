//! Native compiler detection and safe process invocation.
//!
//! No shell is used: every compiler is spawned with an explicit argument
//! vector. Source paths and output paths may contain spaces. Toolchains are
//! never downloaded or installed automatically.

use std::path::Path;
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
    for (program, kind) in candidates {
        match probe(&program, kind) {
            Ok(()) => return Ok(NativeCompiler { program, kind }),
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

/// Compile a generated C file to a native executable.
pub fn compile(
    compiler: &NativeCompiler,
    c_path: &Path,
    executable: &Path,
    debug: bool,
    object_directory: &Path,
    link_libraries: &[&str],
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
            command.arg("-o").arg(executable).arg(c_path);
            for library in link_libraries {
                command.arg(format!("-l{library}"));
            }
        }
        CompilerKind::Msvc => {
            let object = object_directory.join("ec_program.obj");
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
                    .arg(format!("/Fd:{}", pdb.display()));
            } else {
                command.arg("/O2");
            }
            command
                .arg(format!("/Fe:{}", executable.display()))
                .arg(format!("/Fo:{}", object.display()))
                .arg(c_path);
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
