# ADR-133 — DO025 separate-compilation backend approval

**Status:** Accepted (owner approval recorded 2026-12-18).
**Context:** DO025 Stage C mandatory architecture checkpoint.

## Decision

Approve the contract in
`docs/architecture/SEPARATE_COMPILATION_CONTRACT_DO025.md` with all 23 approval
items, including:

- Internal Phase 1 backend selected only by `EC_SEPARATE_COMPILATION=1`; the
  single-unit backend remains the default compatibility reference.
- No public `--separate` option and no public `.eo`/`.elib` format in DO025.
- Project-relative module identity and SHA-256-based stable symbol identity.
- Existing visibility and `.eh` semantics; no new visibility keyword.
- One shared runtime object per executable; no per-module mutable registries.
- Capability selection across the whole module graph.
- Native objects as internal ELF/Mach-O/COFF artifacts.
- `ec-manifest-v1` content-hash manifest, project-local cache rules and cache
  security; cache reuse may be deferred while foundations are validated.
- Native static-library generation remains research-only.
- The Stage A A4 native-symbol namespace restriction is approved.

## Consequences

No public CLI or format contract is frozen. Generated headers, objects,
manifests and cache layouts are internal and may change. Existing commands and
language semantics remain compatible. Separate compilation is verified
differentially against the single-unit backend.
