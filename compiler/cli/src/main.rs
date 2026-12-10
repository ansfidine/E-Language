//! `ec` — the E Language — EC (Easy C) compiler command-line interface.
//!
//! Current capability: `ec check <file>` performs lexical, syntax and semantic
//! validation for the supported subset (symbols, types, arithmetic, calls,
//! conversions, pointers). Runtime overflow checks, include resolution and C
//! generation are not implemented (M05). The CLI contract is documented in
//! `docs/architecture/COMPILER_ARCHITECTURE.md`.
//!
//! Exit codes:
//! - `0` success
//! - `1` source errors
//! - `2` usage or I/O error

use std::env;
use std::fs;
use std::process::ExitCode;

use ec_diagnostics::{render, Locale, SourceFile};
use ec_lexer::{decode_source, lex_with_options, LexOptions};
use ec_parser::parse;
use ec_semantic::analyze;

const USAGE: &str = "\
E Language — EC (Easy C) compiler — pre-alpha

Usage:
  ec check <file> [--diag-lang fr|en]   Lexical, syntax and semantic check
  ec --version                          Print the compiler version
  ec --help                             Show this help

Options:
  --diag-lang <fr|en>   Diagnostic language used when the `@lang` directive is
                        missing or invalid (default: en). A valid directive
                        always selects the source language for diagnostics.

Notes:
  Semantic checking covers the supported primitive/pointer types, arithmetic,
  calls, conversions and the ELib Prelude. Runtime overflow checks and
  include/module resolution are not implemented; code generation is M05.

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
        [command, rest @ ..] if command == "check" => check_args(rest),
        _ => {
            eprintln!("ec: unrecognized command or wrong number of arguments\n");
            eprint!("{USAGE}");
            Ok(ExitCode::from(2))
        }
    }
}

fn check_args(args: &[String]) -> Result<ExitCode, String> {
    let mut path: Option<&str> = None;
    let mut diagnostic_locale = Locale::English;
    let mut position = 0;
    while position < args.len() {
        match args[position].as_str() {
            "--diag-lang" => {
                position += 1;
                let Some(value) = args.get(position) else {
                    return Err("option `--diag-lang` requires `fr` or `en`".to_string());
                };
                let Some(locale) = Locale::from_tag(value) else {
                    return Err(format!(
                        "invalid diagnostic language `{value}`; expected `fr` or `en`"
                    ));
                };
                diagnostic_locale = locale;
            }
            option if option.starts_with('-') => {
                return Err(format!("unknown option `{option}`"));
            }
            value => {
                if path.is_some() {
                    return Err("`ec check` accepts exactly one source file".to_string());
                }
                path = Some(value);
            }
        }
        position += 1;
    }
    let Some(path) = path else {
        return Err("`ec check` requires a source file".to_string());
    };
    check(path, diagnostic_locale)
}

fn check(path: &str, diagnostic_locale: Locale) -> Result<ExitCode, String> {
    let bytes = fs::read(path).map_err(|error| format!("cannot read `{path}`: {error}"))?;
    let text = match decode_source(bytes, diagnostic_locale) {
        Ok(text) => text,
        Err(diagnostic) => {
            let source = SourceFile::new(path, String::new());
            eprint!("{}", render(&source, &diagnostic));
            return Ok(ExitCode::from(1));
        }
    };

    let source = SourceFile::new(path, text);
    let output = lex_with_options(&source, LexOptions { diagnostic_locale });
    for diagnostic in output.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if output.diagnostics.has_errors() {
        return Ok(ExitCode::from(1));
    }

    let mode = output.mode;
    let locale = output.diagnostic_locale;
    let parsed = parse(source.text(), output.tokens, mode, locale);
    for diagnostic in parsed.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if parsed.diagnostics.has_errors() {
        return Ok(ExitCode::from(1));
    }

    let semantic = analyze(&parsed.program, locale);
    for diagnostic in semantic.diagnostics.iter() {
        eprint!("{}", render(&source, diagnostic));
    }
    if semantic.diagnostics.has_errors() {
        return Ok(ExitCode::from(1));
    }

    let includes = semantic.program.includes.len();
    if includes == 0 {
        println!(
            "checked `{path}` [{}]: no lexical, syntax or semantic errors",
            mode.tag()
        );
    } else {
        println!(
            "checked `{path}` [{}]: no errors; {includes} include(s) unresolved (semantic check partial)",
            mode.tag()
        );
    }
    Ok(ExitCode::SUCCESS)
}
