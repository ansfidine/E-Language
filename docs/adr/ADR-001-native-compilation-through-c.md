# ADR-001: Native compilation through C

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §4
- **Supersedes:** —

## Context

E Language is an educational language that must preserve C concepts (static
typing, memory, pointers, compilation and linking) while remaining easy to
learn. The project needs a backend that is understandable, portable and
inspectable by students, without building a full native backend in v1.

## Decision

E source compiles to **human-readable C17**, which is then compiled to a native
executable by GCC or Clang. The pipeline has no mandatory virtual machine, no
bytecode execution engine and no mandatory garbage collector. The compiler front
end stays platform independent; only the C toolchain differs per platform.

The compiler must perform real lexical, syntactic and semantic analysis. It must
not be implemented as a keyword-replacement engine.

## Consequences

- Students can compare E and the generated C, which is a core educational
  feature (E-to-C preview in E Studio).
- Debugging relies on the C toolchain initially (GDB/LLDB via generated source
  mapping).
- Code generation must preserve source provenance for diagnostics (`#line` or
  equivalent) at M05.
- Toolchain detection, invocation and error capture become compiler
  responsibilities (no shell strings; argument arrays only).
- Performance is bounded by the host C compiler and optimization flags.

## Alternatives considered

| Alternative | Why rejected for v1 |
|---|---|
| Direct machine-code backend | Too large a jump; blocks the educational mission |
| LLVM backend | An explicit v2.0 objective, not a v1 dependency |
| Bytecode VM | Hides native execution and linking concepts the language must teach |
| Transpile to another high-level language | Loses the E-to-C learning path |
