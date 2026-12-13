# ADR-079: Opaque file resources and modes

- **Status:** **Superseded/refined by ADR-083/084/086 (DO020)**
- **Date:** 2026-12-13
- **Related:** ADR-066, ADR-077, ADR-080

## Proposal

Introduce opaque `Fichier`/`File` resources with identity/generation, mode and
state separate from native handle values. Resource copying, aggregate storage,
memory copy/fill, unapproved returns and lifetime escapes are rejected. Close
requires `PointerAddress/FileClose` semantics and resets the descriptor; repeated
close of a reset descriptor is a no-op. Non-owning typed references require
approval.

Typed file modes `ModeLecture`/`ReadMode`, `ModeEcriture`/`WriteMode` and
`ModeAjout`/`AppendMode` are proposed constants, not global keywords or general
enums. Null comparison for resources is pending because the current null model
is pointer-only.

## Consequences

No resource API is implemented until the focused decision package is approved.
