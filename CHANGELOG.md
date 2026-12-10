# Changelog

All notable changes to the E Language project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/) for releases.
Milestone numbers refer to the Master Development Specification v1.0.

## [Unreleased]

### Added

- **M00 — Governance bootstrap**: README, GPL-3.0 license, contributing guide,
  code of conduct, security policy, changelog, `.gitignore`, CI workflow,
  Rust workspace, architecture decision records.
- **M01 — Specification drafts**: language specification v0.1 (draft), bilingual
  keyword blueprint, EBNF grammar, type system notes, pointer specification,
  bilingual parity rules, compiler architecture, roadmap and project status.
- **M02 — Compiler foundation (partial)**: `ec-diagnostics` (spans, source
  files, diagnostic rendering) and `ec-lexer` (bilingual lexer, keyword
  registry, language directive detection, include directives, literal and
  comment handling, lexical diagnostics with stable codes).
- **CLI skeleton**: `ec --version`, `ec --help`, `ec check <file>` with
  documented exit codes.
- **Tests**: French/English token parity fixtures, unit tests for directives,
  comments, literals, includes, error recovery and source positions, and CLI
  integration tests.

### Notes

- Only lexical analysis is implemented; parsing, semantics and C generation are
  planned (M03–M05).
- Diagnostics are English-only for now; bilingual diagnostics are a later
  milestone requirement.
