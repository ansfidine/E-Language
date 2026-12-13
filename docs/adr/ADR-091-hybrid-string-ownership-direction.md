# ADR-091: Hybrid string ownership direction

- **Status:** Proposed architecture direction (DO020)
- **Date:** 2026-12-13
- **Related:** ADR-081, ADR-092

## Decision

Adopt a future hybrid string model: immutable UTF-8 values, explicitly owned
dynamic storage and bounded borrowed views. Ownership remains explicit; no
garbage collection, reference counting, implicit move, automatic destruction or
general lifetime annotations are authorized.

DO020 preserves the current `texte`/`string` representation and lifetime rules.
It does not implement owned strings, views, concatenation, formatting or
indexing. See `STRING_OWNERSHIP_MODEL.md`.

## Consequences

Public file reading and standard input remain blocked on allocation, view
lifetime, failure and maximum-size decisions. A caller-provided bounded buffer
is the recommended first reading/input subset.
