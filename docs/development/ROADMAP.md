# E Language Roadmap

**Primary name:** E Language · **Secondary name:** EC (Easy C) · **Compiler:** `ec`

**Status:** Milestone-based (no fixed deadlines), per Master Development
Specification v1.0 §16. Release numbers and milestone boundaries may be
adjusted through project governance.

## Release map

| Release | Scope | Milestones | Status |
|---|---|---|---|
| v0.0.1 | Foundation | M00–M01 | **In review** |
| v0.1.0 | First working compiler | M02–M05 | **Native subset implemented**; release prepared for review |
| v0.2.0 | Core programming | M06–M08 | **M06–M08 implemented** (control flow, aggregates, case/registry, simplified iteration) |
| v0.3.0 | Data structures | M09 | Planned |
| v0.4.0 | Pointers and memory | M10 | Planned |
| v0.5.0 | Modular programming + library | M11–M12 | Planned |
| v0.6.0 | Developer tooling | M13–M16 | Planned |
| v0.7.0 | VS Code integration | M17 | Planned |
| v0.8.0 | Project and package management | M18–M19 | Planned |
| v0.9.0 | Educational ecosystem | M23–M25 | Planned |
| v1.0.0 | Stable procedural language | M26–M27 | Planned |
| v2.0.0 | Object-oriented language | Future milestones | Future |

> Note: the Master Specification's release table lists E Studio as part of the
> ecosystem line (Phase 9). Distribution of E Studio follows Code-OSS
> licensing and is planned after the language stabilises.

## Phase 0 — Project foundation (M00–M01)

- [x] Git repository and GPL-3.0 license
- [x] Governance: README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG
- [x] Rust workspace and CI
- [x] Draft language specification (v0.1 draft)
- [x] Bilingual keyword blueprint
- [x] Architecture decision records (ADR-001 … ADR-009)
- [x] Roadmap and project status tracking

**Deliverable:** v0.0.1 — pending owner/architect review.

## Phase 1 — Compiler foundation (M02–M05, including M03.1)

| Milestone | Content | Status |
|---|---|---|
| M02 | Source reader, directive detection, bilingual lexer, tokens, spans, lexical diagnostics | **Implemented** (plus Order 002 corrections: bilingual diagnostics, UTF-8 source errors, audit regressions) |
| M03 | Parser, AST, syntax error recovery | **Implemented** (shared AST, bilingual canonical parity, explicit rejections) |
| M03.1 | Language syntax refinement: display/file-write separation, EC identity, math naming, ADR revisions, M04 plan | **Implemented** (Development Order 003) |
| M04.1 | Semantic infrastructure: symbols, scopes, resolution, signatures, HIR, localized diagnostics | **Implemented** (Development Order 004) |
| M04.2 | Type system: primitives, pointers, literals, arithmetic, conversions, calls, Prelude, typed HIR | **Implemented** (DO005; DO006 corrections applied) |
| M05 | C17 code generation, checked runtime, GCC/Clang/MSVC integration, native executables, Prelude bootstrap, native tests | **Implemented** (DO006; hardened by DO007) |
| M06 | Conditions, else-if, comparisons, logical/short-circuit operators, while/for/do, break/continue, definite returns, recursion | **Implemented** (Development Order 007) |
| M07 | Fixed-size arrays, checked indexing, nominal structures, nested aggregates, positional/default initialization | **Implemented** (Development Order 008) |
| M08 | Case-sensitive vocabulary registry and native simplified range iteration (`boucle`/`loop`) | **Implemented** (Development Order 009) |
| DO010 | Correctness recovery, aggregate value semantics/ABI, named initialization, addressable aggregates and resource limits | **Implemented** (Development Order 010) |
| DO011 | Pointer/addressability/resource/ABI hardening and memory-model design | **Implemented corrections; approved memory direction recorded** (Development Order 011) |
| DO012 | Native ABI correction, bounded generation, block-scope lifetime, contextual null pointers and mandatory null checks | **Implemented and locally verified**; tri-platform CI green; independent review pending (Development Order 012) |
| DO013 | Nullness hardening, typed `elib.memory` allocation/release/reallocation, live registry and debug leak reporting | **Implemented and locally verified**; tri-platform CI green (`48760684468`); independent review pending (Development Order 013) |
| DO014 | Canonical runtime identities, hash registry, fault injection, exact imports, recursive structures, pointer fields, aggregate provenance and linked lists | **Implemented and locally verified**; tri-platform CI green (`48824524957`); independent review pending (Development Order 014) |
| DO015 | Registry transaction corrections, checked heap-pointer indexing, fixed pointer arrays and reference programs | **Implemented and locally verified**; Phase A CI green (`48919780139`); feature CI green (`48921159921`) and report CI green (`48921256725`); independent review pending (Development Order 015) |
| DO016 | DO015 correctness corrections, semantic modular compilation, typed headers, cross-module identities, mixed-language projects and C17 multi-file builds | **Implemented and locally verified**; Phase A CI green (`48925398241`); feature CI green (`48930054032`); report CI green (`48930355570`); final evidence CI green (`48930846432`); independently accepted with findings (Development Order 016) |
| DO017 | Seven DO016 audit corrections, public modular structures, restricted bilingual dynamic arrays, extended typed memory operations and reference projects | **Implemented and locally verified**; Phase A, Gate B, Gate C and Gate D CI green; report CI green (`48940907217`); final evidence CI green (`48941104572`); independently accepted with findings (Development Order 017) |
| DO018 | Six DO017 audit corrections, stable collection/memory contracts, unified ELib metadata, heap-initialization investigation, executable documentation and native/file architecture proposals | **Implemented and locally verified**; Gates A–F CI green; report CI green (`48950316504`); independent review pending (Development Order 018) |
| DO019 | Six DO018 audit corrections, hardened schema-v2 metadata/documentation, canonical `elib.file`, bilingual path-based UTF-8 writing, shared native file runtime, deterministic fault tests and executable references | **Implemented and locally verified**; Gate A CI green (`49063389507`); Gates B–D and report evidence recorded in the DO019 technical report; advanced file APIs remain deferred pending owner approval (Development Order 019) |
| DO020 | Six DO019 audit corrections, opaque native file resources, generation identities, typed modes/statuses, advanced file operations, ownership/lifetime restrictions and string ownership foundations | **Implemented and locally verified**; 627 tests; DO020 gate/report CI evidence recorded in the DO020 technical report; public reading and standard input remain deferred (Development Order 020) |
| DO021 | DO020 ratification/eight audit corrections, `elib.string` owned dynamic UTF-8 strings, checked capacity/allocation, comparison, direct display, beginner/borrowed architecture | **Implemented and locally verified**; 636 tests; DO021 gate/report CI evidence recorded in the DO021 technical report; borrowed views, public reading and standard input remain deferred (Development Order 021) |
| DO022 | Eight DO021 audit corrections, approved UTF-8 file reading/EOF, beginner path reading, standard-input lines and non-owning dynamic-text writing sources | **Gates A/C/E/G/H/I implemented; independent review pending**; 652 tests (Development Order 022) |
| DO023 | Runtime safety stabilization, writable-pointer provenance, lossless read recovery, Windows byte input, checked native conversions and mathematical standard library | **Gates A–I implemented; independent review pending**; 663 tests (Development Order 023) |
| DO024 | Eight DO023 audit corrections, runtime safety/performance consolidation, scalar native C interoperability architecture | **Gates A–H verified (CI `49584584637`); Gate I report prepared**; 678 tests (Development Order 024) |

**Deliverable:** v0.1.0 — both French and English reference programs compile and
execute natively (acceptance criterion). Hello World, arithmetic/Prelude,
primitive types, functions, pointers, null pointers and explicit dynamic
memory execute natively; control flow, fixed-size arrays and structures are
implemented; dynamic arrays, unions, enums and aliases remain future work.
Release `v0.1.0-alpha.1` is prepared, not published.

## Phase 2 — Core programming (M06–M08)

- M06: data types and expressions (integers, floats, booleans, characters,
  strings, constants, arithmetic/comparison/logical/bitwise operators,
  conversions, increment/decrement)
- M07: fixed arrays and structures (implemented in DO008; control flow was
  delivered earlier as M06)
- M08: case-sensitive vocabulary, centralized keyword registry and simplified
  range iteration (implemented in DO009; functions were delivered earlier)

**Deliverable:** v0.2.0 — calculators, factorial, Fibonacci, sorting and
interactive console programs.

## Phase 3 — Data structures (M09)

Remaining aggregate work: dynamic arrays, enumerations, unions, aliases and
additional initialization forms (fixed arrays, nested aggregates and structures
were delivered in M07).

**Deliverable:** v0.3.0.

## Phase 4 — Pointers and memory (M10)

Typed pointers, address operations, dereferencing, pointer assignment,
dynamic allocation, memory release, pointer arithmetic and educational memory
diagnostics. Null pointers, mandatory null checks, allocation, release, typed
reallocation, registry checks, typed pointer fields, self/mutually recursive
structures, shallow aggregate copies, fixed-size pointer arrays, checked
exact-base heap indexing, restricted dynamic arrays, extended typed memory
operations, path-based file writing and multi-file modular compilation are
implemented; unrestricted pointer arithmetic, ordering/subtraction, public file
reading and general interior indexing remain future work.

**Deliverable:** v0.4.0.

## Phase 5 — Modular programming (M11–M12)

Headers (`.eh`), multiple source files, separate compilation, object files
(`.eo`), linking, standard library (ELib), native C interoperability. Typed
headers, mixed-language modules, `elib.memory`, `elib.collection` and the
implemented `elib.file` write subset are delivered; package management and
advanced file resources/reading remain open.

**Deliverable:** v0.5.0.

## Phase 6 — Developer tooling (M13–M16)

Complete CLI, language server (ELS), formatter (EF), debugger integration
(EDB), bilingual source translation, C source mapping.

**Deliverable:** v0.6.0.

## Phase 7 — VS Code integration (M17)

Syntax highlighting, completion, diagnostics, build/run, debugging, French and
English support, generated C preview.

**Deliverable:** v0.7.0.

## Phase 8 — Project and package management (M18–M19)

`application.eproj` configuration, dependency management, library packaging,
installation, build profiles, reproducible resolution.

**Deliverable:** v0.8.0.

## Phase 9 — E Studio (M20–M22)

Code-OSS-based IDE with original E branding, integrated compiler/server/debugger,
bilingual source views, generated C preview, memory/pointer visualization,
educational examples, Linux/macOS/Windows distribution. Respect upstream
licensing and trademarks.

## Phase 10 — Educational ecosystem (M23–M25)

Language reference, bilingual tutorials, C-to-E learning guides, exercises,
official website, curriculum.

**Deliverable:** v0.9.0 — release candidate.

## Phase 11 — Stable procedural language (M26–M27)

Security review, fuzz testing, performance, cross-platform validation,
regression suites, stable specification, release documentation, reproducible
builds.

**Deliverable:** v1.0.0.

## Phase 12 — Object-oriented programming (future)

Blueprints/models, objects, constructors/destructors, encapsulation,
inheritance, polymorphism, interfaces, abstract blueprints, generics.

**Target:** v2.0.0.

## Immediate next steps

1. Independently review DO018 recoverable allocation, stable contracts,
   unified metadata, initialization investigation and documentation verification.
2. Approve or reject the native C interoperability and file-library proposals.
3. Decide heap initialization policy, descriptor element expansions and other
   pending contracts before DO019 implementation.
4. Prepare/publish `v0.1.0-alpha.1` only after owner authorization.
5. Keep general user generics, package metadata, cross-module forward
   declarations and separate `.eo` compilation deferred.
| DO025.2 | Final safety, ABI, isolation, native-object and per-module interface closure | **DO025.2 Gates A–H green (CI `52444825469`); report for independent acceptance**; 699 ordinary / 707 controlled tests |
