# ADR-083: Opaque file-resource model

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-079, ADR-084, ADR-085

## Decision

`Fichier`/`File` is an opaque ELib resource with a private native descriptor,
magic, state, identity, mode and registry slot. It is not a raw OS handle, C
`FILE *`, integer descriptor, user structure, general pointer or serializable
value. `FileInit()` produces a valid closed/reset resource; resource declaration
without it is rejected.

The resource belongs to `elib.file` and requires an explicit bilingual header.
The beginner `ecrire`/`write` helper uses an internal temporary resource without
exposing it. The native layout is not a stable external ABI.
