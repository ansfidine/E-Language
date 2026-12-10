# ADR-007: File extensions

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §12
- **Supersedes:** —

## Context

The ecosystem needs unambiguous file extensions that do not collide with C or
common tooling, and the compiler/CLI must recognise its own artifacts.

## Decision

| Extension | Purpose |
|---|---|
| `.e` | E source file |
| `.eh` | E header file |
| `.eo` | Compiled E object file |
| `.elib` | Library package |
| `.epkg` | Distribution package |
| `.eproj` | Project configuration (TOML) |

Notes:

- `.eh` deliberately mirrors C's `.h` for the E-to-C learning path.
- `.eo` mirrors `.o` but stays E-specific at the source level; it is not
  required to be a host object format (decision deferred to M05/M11).
- Package and library **formats** must be documented in their milestone before
  implementation.
- Generated artifacts (`*.eo`, `*.elib`, `*.epkg`) are git-ignored.

## Consequences

- The lexer/CLI recognises `.e` and `.eh` today (extension validation is a CLI
  concern, added with later commands).
- `#inclure<lib.eh>` / `#include<lib.eh>` references headers by path; resolution
  rules remain pending (`OQ-13`).
- Tooling (VS Code extension, E Studio) can map file associations to these
  extensions.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| `.el` | Collides with Emacs Lisp conventions |
| `.lang` | Too generic; no tooling association |
| C extensions (`.c`, `.h`) | Dangerous: would be mistaken for C sources |
