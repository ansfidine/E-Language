# ADR-108: Dynamic-text writing integration proposal

- **Status:** Proposed — pending Gate F approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-078, ADR-094, DYNAMIC_TEXT_WRITING_CONTRACT_DO022.md

## Proposal

Extend existing `write`/`FileWrite` to accept an existing `DynamicString`
identifier as a non-owning text source, without changing boolean/status/progress
contracts. No copy, allocation, ownership transfer or release occurs. Source
forms are identifier-only in DO022; pointer-parameter support is deferred.
Metadata uses a restricted `text_source` contract token rather than duplicate
public names. Source storage access is captured after other argument evaluation
to avoid invalidation by mutating calls. Immutable-string writing remains
unchanged.
