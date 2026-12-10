# ADR-002: Rust compiler implementation

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §3 and §14
- **Supersedes:** —

## Context

The compiler is a long-lived project written largely by an AI implementation
engineer and reviewed by humans. It must be memory-safe, portable, easy to
build on Linux/macOS/Windows and have strong tooling for tests and CI.

## Decision

Implement the compiler front end, CLI and developer tooling in **Rust** (stable
toolchain), organized as a Cargo workspace. Target edition 2021 with MSRV 1.75.
C17 is the compilation target, not the implementation language.

The compiler uses **only the Rust standard library** through M02. New
dependencies require an ADR, owner approval, licence review and security review.

## Consequences

- `unsafe` is forbidden at workspace level.
- CI runs `fmt`, `clippy -D warnings`, tests and builds on three platforms.
- Rust installation (rustup) is a documented prerequisite.
- A dependency-free front end keeps builds reproducible and readable for
  students.
- Future crates (parser, semantic, codegen) are added progressively as workspace
  members.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| C/C++ implementation | Memory-safety and build-tooling burden on an educational project |
| OCaml/Haskell | Excellent for compilers, but smaller contributor pool and harder tooling for the target audience |
| TypeScript/Node | Distribution and performance concerns for a native compiler |
| Go | Viable, but Rust's enums/pattern matching fit AST work and the team choice is Rust |
