# Include and Module Resolution — Proposal

**Status:** Modular resolution hardened in DO017. Quoted local
`.eh` imports, typed header declarations, sibling implementation discovery,
dependency deduplication, cycle diagnostics, standard ELib resolution and
multi-file native compilation are implemented. Packages, manifests, remote
imports and general search roots remain deferred. No textual preprocessor is
planned.

## 1. Syntax under consideration

```c
#inclure<math.eh>      // French, standard/configured library path
#inclure "finance.eh"  // French, project-local

#include<math.eh>      // English, standard/configured library path
#include "finance.eh"  // English, project-local
```

The lexer currently parses `#inclure<path>` / `#include<path>`. Quoted paths are
part of the proposal and are not yet implemented.

## 2. Proposed distinction

| Form | Meaning | Search scope |
|---|---|---|
| `<...>` | Standard or configured library header | Standard library paths + configured package/library roots |
| `"..."` | Project-local header | Directory of the including file first, then project include roots, then configured library paths |

Rationale: preserves the educational relationship with C while keeping the
common case unsurprising.

## 3. Search order (proposed)

Quoted form:

1. Directory containing the including source file.
2. Project include roots (from `application.eproj`, once approved).
3. Configured library/package roots.
4. Standard ELib include roots.
5. Error if unresolved.

Angle form:

1. Configured library/package roots.
2. Standard ELib include roots.
3. Error if unresolved (project-local paths are not searched implicitly).

No implicit inclusion of the current working directory for angle includes.

## 4. Module semantics

- Headers are **parsed declarations**, not text substitutes. No unrestricted
  textual substitution, macros or conditional preprocessing.
- A header exposes declarations; implementation files provide definitions.
- The build system explicitly maps modules to implementation files/libraries.
  Do not assume `finance.eh` implies `finance.e`.
- Imports are idempotent: including the same canonical module twice has no
  duplicate effect.
- Circular header dependencies are detected and reported; the resolution model
  must define whether cycles are fatal (proposed: fatal for value/type cycles;
  declarations-only cycles may be permitted later after review).
- Duplicate module names resolving to different canonical files are errors.
- Symbol visibility: only exported declarations are visible; implementation
  details stay private. Explicit export metadata is proposed in
  `ELIB_ARCHITECTURE.md`.
- Declaration/implementation matching is validated by canonical module ID and
  signature, not by filename guesswork.
- Bilingual headers map to one canonical module (`fr/texte.eh` ≡ `en/string.eh`).
- Header versioning and package constraints are deferred to the package
  milestone.

## 5. Security and reproducibility

- Reject path traversal outside configured roots.
- Normalize paths and prohibit ambiguous case-insensitive collisions on
  case-insensitive filesystems.
- Record resolved module identities for reproducible builds.
- Do not resolve modules from environment variables implicitly; configuration is
  explicit and auditable.
- Report missing headers, duplicate imports, cycles and visibility violations
  with stable, localized diagnostics (codes pending implementation).

## 6. Relationship to the Prelude

The ELib Prelude is **not** imported via a header. It is part of the initial
semantic environment. `lib.eh`, if used, is an optional umbrella header for the
explicit standard library; basic programs and arithmetic do not require it.

## 7. Non-goals

- C preprocessor emulation (`#define`, `#if`, macros).
- Implicit textual inclusion.
- Unrestricted filesystem search.
- Automatic implementation selection by filename convention only.

## 8. Open decisions

- Exact project include-root configuration syntax (`application.eproj`).
- Circular-import policy for declaration-only cycles.
- Versioning and package constraints.
- Whether angle includes may ever resolve project roots.
- Diagnostic codes and localization for resolution failures.
- Header/export metadata file format.

## 9. Status

| Item | Status |
|---|---|
| Header-free basic programs | **Approved/implemented** (ADR-018) |
| Angle include parsing | Implemented for the lexer/parser subset |
| Unresolved include handling | **Implemented as warning `E-S0005`**; `ec check` reports partial semantics |
| Built-in `elib.memory` | **Implemented (DO014)**: exact `memoire.eh`/`memory.eh` imports resolve one canonical module; path-prefixed near-misses remain unresolved; language and duplicate diagnostics are implemented |
| Native build handling for unresolved headers | **Rejected** with `E-C0001`; no header substitution or misleading executable |
| Quoted include syntax | **Implemented (DO016)** |
| Semantic module resolution | **Implemented**: module IDs, dependency graph, dedup, cycles, header prototypes and implementation matching |
| Multi-file native build | **Implemented**: one semantic project and one generated C17 translation unit |
| Search order | **Implemented conservatively**: quoted paths resolve relative to importer, inside the root source directory; absolute/escaping paths rejected |
| Module metadata/export validation | **Implemented for typed function headers**; public structs/constants/aliases remain pending |
| Circular/duplicate handling | **Implemented**: duplicates idempotent, cycles `E-M0010` |
| Path-traversal protection | **Implemented**: canonical containment within the project root (`E-M0012`) |
| Package versioning | **Deferred** |


## DO017 hardening

Every loaded source now passes centralized canonical containment and extension
classification, including automatic root headers and sibling implementations.
Dependency traversal uses unvisited/visiting/completed states and keeps the real
chain for diagnostics. Cycles are rejected during traversal and independently
by topological sorting. Valid diamonds remain accepted.

Depth is the number of dependency edges from the root; cached dependencies are
included in a reverse-topological longest-path validation, so a short-path load
cannot hide a deeper alternate path. The internal default is 64 edges.

Cumulative limits cover files, source bytes, tokens, declarations, import edges,
loader diagnostics, semantic function declarations, nominal structures and
generated C. Header and implementation dependency lists are tracked separately;
implementation-only imports never satisfy public header contracts.
