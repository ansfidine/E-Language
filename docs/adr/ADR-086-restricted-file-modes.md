# ADR-086: Restricted typed file modes

- **Status:** Accepted (DO020); implementation follows in Gates C–E
- **Date:** 2026-12-13
- **Related:** ADR-083, ADR-087

## Decision

`ModeLecture`/`ReadMode`, `ModeEcriture`/`WriteMode` and
`ModeAjout`/`AppendMode` are typed ELib constants, not global keywords or a
general enum. They are not constructible from integers, not usable in arithmetic
or bitwise combinations, and are independently validated by the native runtime.

Read opens an existing file; write creates/truncates on open; append uses native
append. `FileWrite` rejects read-mode resources. DO020 accepts only a direct
approved mode constant at the call site; mode variables are a conservative
rejection.
