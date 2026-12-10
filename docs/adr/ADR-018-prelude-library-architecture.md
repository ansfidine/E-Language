# ADR-018: Standard Prelude, Library Architecture and Automatic Dependency Resolution

- **Status:** **Approved** (Development Order 005) — four-layer library
  architecture; M04.2 provides the minimal Prelude metadata/signature injection,
  while bootstrap, header exports, third-party libraries and FFI remain pending.
- **Date:** 2026-12-10
- **Authority:** Development Order 004 §2–§4
- **Supersedes:** —

## Context

The compiler must remain the definition of the language, while libraries extend
its capabilities without requiring compiler modifications. The standard library
must not become a collection of hardcoded Rust functions when equivalent
functionality can reasonably be written in E Language. The architecture also
needs a clear story for includes, bilingual APIs, third-party libraries and
native dependencies.

## Decision (approved architectural direction)

1. **Basic programming requires no headers.** A simple program such as Hello
   World compiles without `#inclure` / `#include`.
2. **Essential arithmetic functions are automatically available through ELib
   Prelude.** `addition`, `soustraction`/`subtraction`, `multiplication`,
   `division` and `modulo` are ordinary E functions in the Prelude, not
   keywords.
3. **Specialized functionality requires explicit imports** (standard or
   project headers).
4. **High-level standard-library functionality should be written in E
   Language.**
5. **Native low-level functionality may be written in C17** where necessary.
6. **The compiler automatically manages generated C dependencies** (header
   inclusion and linker requirements). Users do not manually import ordinary C
   headers for normal EC functionality.
7. **Custom libraries must be supported** without modifying the compiler.
8. **French and English APIs share one implementation.** Different public names
   resolve to one canonical internal symbol.
9. **`lib.eh` is optional** as an umbrella header; it is not required for basic
   programs.
10. **No mandatory VM or garbage collector.** Native compilation remains the
    model.

## Four-layer architecture

| Layer | Name | Implementation | Availability |
|---|---|---|---|
| 1 | **EC Core** | Rust compiler | Always |
| 2 | **ELib Prelude** | Primarily E Language | Automatic, no import |
| 3 | **ELib Standard Library** | E Language + targeted C17 | Explicit import |
| 4 | **Third-party ecosystem** | E Language / compiled / native | Project or package import |

### Layer 1 — EC Core

Lexical analysis, parsing, AST, semantic analysis, type checking, symbol
resolution, core arithmetic operators, control flow, functions, fundamental
pointer operations, console display, intermediate representation, C17 code
generation, native compilation and linking.

### Layer 2 — ELib Prelude

Automatically available functions, written primarily in E Language. Initial
approved functions: the five named arithmetic operations. Not keywords. The
compiler may inline/fold known Prelude functions only while preserving observable
behavior. The Prelude must bootstrap without importing itself.

### Layer 3 — ELib Standard Library

Specialized modules imported explicitly. Proposed initial headers:

| French | English | Responsibility |
|---|---|---|
| `math.eh` | `math.eh` | Advanced mathematics |
| `memoire.eh` | `memory.eh` | Memory management |
| `fichier.eh` | `file.eh` | File operations |
| `texte.eh` | `string.eh` | String manipulation |
| `temps.eh` | `time.eh` | Date and time |
| `aleatoire.eh` | `random.eh` | Random generation |
| `reseau.eh` | `network.eh` | Networking |
| `systeme.eh` | `system.eh` | System operations |
| `collection.eh` | `collection.eh` | Collections |
| `lib.eh` | `lib.eh` | Optional umbrella header |

Both language versions of a header resolve to the same logical module. Exact
exports and umbrella contents require specification.

### Layer 4 — Third-party ecosystem

Source libraries, public headers, compiled libraries, packages, native C
interoperability and bilingual public APIs. Custom libraries must not require
compiler modifications.

## Compiler and library boundary

- The compiler defines the language, core operators and primitive semantics.
   Libraries extend capabilities.
- Library functions use ordinary language features whenever practical.
- Native code is permitted in lower layers and behind controlled interfaces.
- No compiler special-casing of arbitrary third-party libraries.
- Optimisations of known Prelude functions are allowed only with observable
  equivalence.
- No mandatory VM/GC is introduced by libraries.

## Automatic native dependency resolution

The compiler will infer required native headers and linker dependencies from
the semantic operations used by a program (console display → `stdio.h`,
allocation → `stdlib.h`, fixed-width integers → `stdint.h`, math → `math.h` and
the math library, time → `time.h`, etc.). Header inclusion and linker arguments
are both in scope. Third-party native interoperability requires a documented,
controlled FFI mechanism; users must not import ordinary C headers manually for
normal EC functionality.

## Consequences

- Hello World and arithmetic reference programs no longer include `lib.eh`.
- The Prelude is part of the initial semantic environment, not the keyword
  registry and not a normal user import.
- A bootstrap mode is required so the Prelude can be compiled before it is
  available to ordinary programs.
- Bilingual library exports need a data-driven mapping (canonical internal
  symbol + language-specific public names), specified before implementation.
- Include/module resolution, header visibility, custom-library build selection
  and native FFI remain detailed specifications (§6).
- No empty library implementations are created merely to claim support.

## Pending implementation specifications

1. Bilingual export metadata format and resolution/collision/shadowing rules.
2. Include search order, angle-vs-quote resolution, cycles, duplicates and
   visibility (`docs/architecture/INCLUDE_RESOLUTION.md`).
3. Project/package build configuration determining implementation files.
4. Native dependency manifest and FFI boundary.
5. Prelude bootstrap procedure and standard-library versioning.
6. Reproducible-build rules for library resolution.
7. Exact header APIs and umbrella contents.

## Status distinction

- **Approved:** the four-layer architecture, automatic Prelude availability,
  no-header Hello World, compiler/library boundary, compiler-managed native
  dependencies, bilingual single-implementation rule, optional `lib.eh`, no
  mandatory VM/GC.
- **Specified elsewhere (proposal):** ELib architecture
  (`docs/architecture/ELIB_ARCHITECTURE.md`) and include resolution
  (`docs/architecture/INCLUDE_RESOLUTION.md`).
- **Deferred:** concrete libraries beyond the Prelude, FFI, package manager,
  code generation.
