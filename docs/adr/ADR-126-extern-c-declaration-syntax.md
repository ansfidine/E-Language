# ADR-126: Explicit extern "C" declaration blocks

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** C_INTEROPERABILITY_CONTRACT_DO024.md

## Proposal

Add top-level declaration-only `extern "C" { ... }` / `externe "C" { ... }`
blocks. Each function declaration uses the approved E types and optional
`symbol`/`symbole "native_name"` alias. No bodies, nested blocks or other ABI
strings are accepted. External code is explicitly trusted native code, not
sandboxed.
