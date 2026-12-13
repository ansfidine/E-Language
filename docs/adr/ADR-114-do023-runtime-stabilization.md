# ADR-114: DO023 runtime stabilization compatibility policy

- **Status:** Accepted — DO023 Gate A/B
- **Date:** 2026-12-14
- **Related:** ADR-109, ADR-110, ADR-111, ADR-112, ADR-113

## Decision

DO023 corrects runtime safety without changing the approved public signatures.
Diagnostic tightening for unsupported output provenance uses `E-T0097`.
Parameter forwarding, direct addresses, existing statuses and beginner/advanced
read APIs remain compatible. The linear resource registry is retained; no
redesign is authorized. Expected failures remain recoverable; corrupted
ownership/lifetime invariants remain fatal.

## Consequences

Existing valid programs continue to compile. Programs relying on indirect
pointer variables or heap output pointers are rejected rather than silently
accepted. Contracts are corrected with a new ratification record rather than
rewriting DO022 history.
