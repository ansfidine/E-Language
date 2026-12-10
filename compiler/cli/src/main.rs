//! `ec` — the E Language compiler command-line interface.
//!
//! Current capability: `ec check <file>` performs lexical analysis only.
//! Parsing and semantic checks arrive with later milestones; the CLI contract
//! is documented in `docs/architecture/COMPILER_ARCHITECTURE.md`.
//!
//! Exit codes:
//! - `0` success
//! - `1` source errors
//! - `2` usage or I/O error

use std::env;
use std::fs;
use std::process::ExitCode;

use ec_diagnostics::{render, SourceFile};
use ec_lexer::lex;

const USAGE: &str = "\
E Language compiler (EC) — pre-alpha

Usage:
  ec check <file>    Check a source file for lexical errors
  ec --version       Print the compiler version
  ec --help          Show this help

Exit codes:
  0  success
  1  source errors
  2  usage or I/O error
";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("ec: {message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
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
        [command, path] if command == "check" => check(path),
        _ => {
            eprintln!("ec: unrecognized command or wrong number of arguments\n");
            eprint!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    }
}

fn check(path: &str) -> Result<ExitCode, String> {
    let text =
        fs::read_to_string(path).map_err(|error| format!("cannot read `{path}`: {error}"))?;
    let source = SourceFile::new(path, text);
    let output = lex(&source);
    for diagnostic in output.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if output.diagnostics.has_errors() {
        return Ok(ExitCode::from(1));
    }
    println!(
        "checked `{path}` [{}]: no lexical errors",
        output.mode.tag()
    );
    Ok(ExitCode::SUCCESS)
}
