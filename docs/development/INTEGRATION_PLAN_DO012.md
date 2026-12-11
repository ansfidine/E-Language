# Integration Plan — DO012 null pointers

**Branch:** `feature/do012-null-pointers`  
**Base:** `7dd91dff9cdc7857d194c6d85688ce46ec86edc5` (`feature/do011-memory-model`)

## Branch dependencies

- DO010 correctness/aggregate work is already in the DO011 base.
- DO011 pointer provenance, addressability, bounded readings/generation and ABI
  assertions are in the base and are preserved.
- DO012 adds Phase A corrections and the null-pointer language/runtime.

## Required merge order

1. DO012 after independent review and green Ubuntu/macOS/Windows CI on the final
   commit.
2. DO013 typed allocation/release only after DO012 is integrated.
3. No release tag or publication as part of DO012.

## Expected conflicts

- `docs/adr/ADR-038`…`ADR-044` status sections.
- `docs/specification/{LANGUAGE_SPEC,TYPE_SYSTEM,POINTERS,KEYWORDS,GRAMMAR}`.
- `docs/development/{PROJECT_STATUS,ROADMAP,AGGREGATE_ABI}`.
- `README.md` and `CHANGELOG.md`.
- Null implementation touches lexer registry, AST/canonical, parser, semantic
  HIR/analyzer/messages, codegen lowering/runtime. It does not alter the CLI
  command surface.

## Documentation dependencies

- DO012 technical report: `docs/development/DO012_TECHNICAL_REPORT.md`.
- ADR-040 is the authority for null; ADR-041 for the approved memory API;
  ADR-044 for native layout.
- `docs/specification/MEMORY_SAFETY.md` describes implemented protection vs
  future allocation instrumentation.

## CI gates

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (433 expected at DO012 head)
- `cargo build --workspace`
- `./scripts/sanitizers.sh` on Linux/macOS
- Native tests on Ubuntu, macOS and Windows

## Excluded from DO012

Dynamic allocation/release, memory headers, pointer fields, arrays of pointers,
recursive pointer structures, pointer arithmetic, dynamic arrays, general
pointer equality/ordering/casts, FFI, package management, E Studio.

## Release guidance

`v0.1.0-alpha.1` remains prepared but unpublished. Merge and publication require
explicit owner authorization after reviewer sign-off.
