//! `ec` — the E Language — EC (Easy C) compiler command-line interface.
//!
//! Current capability: lexical/syntax/semantic checking, deterministic C17
//! generation, native compilation and execution for the supported subset.
//!
//! Exit codes:
//! - `0` success
//! - `1` source/backend/native-compiler error, or the executed program status
//! - `2` usage, I/O, initialization or toolchain error

mod driver;
mod project;
mod toolchain;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ec_diagnostics::Locale;

const USAGE: &str = "\
E Language — EC (Easy C) compiler — pre-alpha

Usage:
  ec check <file> [--diag-lang fr|en]
      Lexical, syntax and semantic check (no entry point required)

  ec build <file> [-o <output>] [--keep-c] [--debug|--release] [--diag-lang fr|en]
      Generate C17, compile a native executable

  ec run <file> [--debug|--release] [--diag-lang fr|en]
      Build to a temporary executable and run it

  ec translate <file> --to c [-o <output>] [--diag-lang fr|en]
      Print deterministic C17 (or write it with -o)

  ec --version                          Print the compiler version
  ec --help                             Show this help

Options:
  -o <path>             Output executable (build) or C file (translate)
  --keep-c              Keep generated C next to the executable
  --debug               Debug native build (default)
  --release             Release native build
  --diag-lang <fr|en>   Diagnostic language when `@lang` is missing/invalid
  --to <c>              Translation target; only C17 is supported

Notes:
  Native builds require GCC or Clang (or Microsoft `cl` on Windows). Set
  `EC_CC` to select a compiler executable. No toolchain is downloaded.
  Unresolved includes, entry-point arguments and unsupported features are
  rejected by the backend; they are never silently ignored.

Exit codes:
  0  success
  1  source, backend or native-compiler error; or program exit status
  2  usage, I/O, initialization or toolchain error
";

/// Compiler worker stack size. Recursive semantic/codegen walks over long
/// expression chains need more than the 1 MiB Windows main-thread default;
/// Linux/macOS already provide 8 MiB but the explicit size keeps behavior
/// identical across platforms.
const WORKER_STACK_BYTES: usize = 16 * 1024 * 1024;

fn main() -> ExitCode {
    let worker = std::thread::Builder::new()
        .name("ec-compiler".to_string())
        .stack_size(WORKER_STACK_BYTES)
        .spawn(run);
    let result = match worker {
        Ok(handle) => handle.join(),
        Err(error) => {
            eprintln!("ec: cannot start compiler worker: {error}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(Ok(code)) => code,
        Ok(Err(failure)) => {
            if !failure.message.is_empty() {
                eprintln!("ec: {}", failure.message);
            }
            ExitCode::from(failure.exit)
        }
        Err(_) => {
            eprintln!("ec: internal error: compiler worker terminated unexpectedly");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, driver::Failure> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            eprint!("{USAGE}");
            Ok(ExitCode::from(2))
        }
        [flag] if flag == "-h" || flag == "--help" => {
            print!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        [flag] if flag == "-V" || flag == "--version" => {
            println!("ec {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        [command, rest @ ..] if command == "check" => {
            driver::initialize()?;
            let (path, locale) = parse_check(rest)?;
            driver::check(&path, locale)
        }
        [command, rest @ ..] if command == "build" => {
            driver::initialize()?;
            let options = parse_build(rest, false)?;
            driver::build(
                &options.path,
                options.output,
                options.profile,
                options.keep_c,
                options.locale,
                &options.native,
            )
        }
        [command, rest @ ..] if command == "run" => {
            driver::initialize()?;
            let options = parse_build(rest, true)?;
            driver::run(
                &options.path,
                options.profile,
                options.locale,
                &options.native,
            )
        }
        [command, rest @ ..] if command == "translate" => {
            driver::initialize()?;
            let options = parse_translate(rest)?;
            driver::translate(
                &options.path,
                options.output,
                options.locale,
                &options.native,
            )
        }
        _ => {
            eprintln!("ec: unrecognized command or wrong number of arguments\n");
            eprint!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    }
}

#[derive(Debug)]
struct BuildOptions {
    path: String,
    output: Option<PathBuf>,
    profile: driver::BuildProfile,
    keep_c: bool,
    locale: Locale,
    native: driver::NativeOptions,
}

fn parse_check(args: &[String]) -> Result<(String, Locale), driver::Failure> {
    let mut path: Option<String> = None;
    let mut locale = Locale::English;
    let mut position = 0;
    while position < args.len() {
        match args[position].as_str() {
            "--diag-lang" => {
                position += 1;
                locale = parse_locale(args.get(position))?;
            }
            option if option.starts_with('-') => {
                return Err(driver::Failure {
                    exit: 2,
                    message: format!("unknown option `{option}`"),
                    code: None,
                })
            }
            value => {
                if path.is_some() {
                    return Err(usage_failure("`ec check` accepts exactly one source file"));
                }
                path = Some(value.to_string());
            }
        }
        position += 1;
    }
    let Some(path) = path else {
        return Err(usage_failure("`ec check` requires a source file"));
    };
    Ok((path, locale))
}

fn parse_build(args: &[String], run_only: bool) -> Result<BuildOptions, driver::Failure> {
    let mut path: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut profile = driver::BuildProfile::Debug;
    let mut keep_c = false;
    let mut locale = Locale::English;
    let mut native = driver::NativeOptions::default();
    let mut position = 0;
    while position < args.len() {
        match args[position].as_str() {
            "--diag-lang" => {
                position += 1;
                locale = parse_locale(args.get(position))?;
            }
            "-o" | "--output" if !run_only => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `-o` requires an output path"));
                };
                if output.is_some() {
                    return Err(usage_failure("`-o` may be provided only once"));
                }
                output = Some(PathBuf::from(value));
            }
            "--keep-c" if !run_only => keep_c = true,
            "--c-source" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `--c-source` requires a path"));
                };
                native.sources.push(PathBuf::from(value));
            }
            "--native-header" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `--native-header` requires a path"));
                };
                native.headers.push(value.clone());
            }
            "--native-include" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure(
                        "option `--native-include` requires a directory",
                    ));
                };
                native.include_dirs.push(PathBuf::from(value));
            }
            "--native-library" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `--native-library` requires a name"));
                };
                native.libraries.push(value.clone());
            }
            "--native-library-path" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure(
                        "option `--native-library-path` requires a directory",
                    ));
                };
                native.library_dirs.push(PathBuf::from(value));
            }
            "--debug" => profile = driver::BuildProfile::Debug,
            "--release" => profile = driver::BuildProfile::Release,
            option if option.starts_with('-') => {
                return Err(usage_failure(format!("unknown option `{option}`")));
            }
            value => {
                if path.is_some() {
                    return Err(usage_failure("the command accepts exactly one source file"));
                }
                path = Some(value.to_string());
            }
        }
        position += 1;
    }
    let Some(path) = path else {
        return Err(usage_failure("a source file is required"));
    };
    Ok(BuildOptions {
        path,
        output,
        profile,
        keep_c,
        locale,
        native,
    })
}

fn parse_translate(args: &[String]) -> Result<BuildOptions, driver::Failure> {
    let mut path: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut locale = Locale::English;
    let mut target: Option<String> = None;
    let mut native = driver::NativeOptions::default();
    let mut position = 0;
    while position < args.len() {
        match args[position].as_str() {
            "--diag-lang" => {
                position += 1;
                locale = parse_locale(args.get(position))?;
            }
            "-o" | "--output" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `-o` requires an output path"));
                };
                output = Some(PathBuf::from(value));
            }
            "--to" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `--to` requires a target"));
                };
                target = Some(value.clone());
            }
            "--native-header" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err(usage_failure("option `--native-header` requires a path"));
                };
                native.headers.push(value.clone());
            }
            option if option.starts_with("--to=") => {
                target = Some(option["--to=".len()..].to_string());
            }
            option if option.starts_with('-') => {
                return Err(usage_failure(format!("unknown option `{option}`")));
            }
            value => {
                if path.is_some() {
                    return Err(usage_failure(
                        "`ec translate` accepts exactly one source file",
                    ));
                }
                path = Some(value.to_string());
            }
        }
        position += 1;
    }
    let Some(path) = path else {
        return Err(usage_failure("`ec translate` requires a source file"));
    };
    match target.as_deref() {
        Some("c") => {}
        Some(other) => {
            return Err(usage_failure(format!(
                "unsupported translation target `{other}`; only `c` is available"
            )))
        }
        None => return Err(usage_failure("`ec translate` requires `--to c`")),
    }
    Ok(BuildOptions {
        path,
        output,
        profile: driver::BuildProfile::Debug,
        keep_c: false,
        locale,
        native,
    })
}

fn parse_locale(value: Option<&String>) -> Result<Locale, driver::Failure> {
    let Some(value) = value else {
        return Err(usage_failure("option `--diag-lang` requires `fr` or `en`"));
    };
    Locale::from_tag(value).ok_or_else(|| {
        usage_failure(format!(
            "invalid diagnostic language `{value}`; expected `fr` or `en`"
        ))
    })
}

fn usage_failure(message: impl Into<String>) -> driver::Failure {
    driver::Failure {
        exit: 2,
        message: message.into(),
        code: None,
    }
}
