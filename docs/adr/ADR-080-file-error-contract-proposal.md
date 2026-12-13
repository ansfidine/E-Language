# ADR-080: File error contract proposal

- **Status:** **Accepted/refined as ADR-087 (DO020)**
- **Date:** 2026-12-13
- **Related:** ADR-069, ADR-077, ADR-079

## Proposal

Expected filesystem failures are recoverable and must not become fatal runtime
diagnostics. Invalid resource identity/state, ownership violation and registry
corruption are controlled diagnostics. Compare boolean plus error output, typed
status return and resource-scoped status query. A global unqualified last-error
is not recommended without strong thread/reentrancy rules.

Partial progress and close failure must be represented so cleanup failure cannot
convert an unsuccessful operation into success. No exceptions or general
`Result<T>` are introduced. Exact status type/names remain pending owner
approval.
