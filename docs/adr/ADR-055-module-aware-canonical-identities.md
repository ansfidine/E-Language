# ADR-055: Module-aware canonical identities

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-045, ADR-048, ADR-053, ADR-057

## Decision

- Local module identity is a normalized project-relative path without extension,
  prefixed `local:`.
- Standard module identity is its canonical ELib name (for example `elib.memory`).
- One project-wide `SymbolTable` and `TypeTable` are used during semantic
  analysis, so cross-module signatures share canonical `TypeId` values.
- Functions in different modules remain distinct even when names match. Private
  functions with identical names do not conflict.
- Nominal structures use globally unique `StructId` values; source names remain
  module-scoped for lookup.
- Generated C names remain deterministic and include unique symbol indices;
  module-aware identities are never inferred from C text.
- Canonical identities do not depend on absolute machine paths, import traversal
  order, temporary build directories or language-mode spellings.
- Type identity used by allocation/reallocation/indexing remains the exact
  project-wide runtime identity; module-local transient IDs are not exposed.

Cross-module ABI identity and separately compiled object identity remain future
work.
