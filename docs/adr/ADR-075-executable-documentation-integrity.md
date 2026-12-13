# ADR-075: Executable documentation integrity

- **Status:** **Approved and implemented (DO019)**
- **Date:** 2026-12-13
- **Related:** ADR-016, ADR-070, ADR-074

## Decision

Complete runnable examples are canonical repository source files referenced by a
validated manifest, not independently maintained copies. Documentation carries
`<!-- verified-example: id -->` markers. Manifest validation requires unique
IDs, existing docs/sources/C17 references, mode-directive agreement, nonempty
and recognized execution profiles, complete project file lists, exact expected
output and diagnostic codes.

CI executes runnable/multi-file examples and checks compile-only/diagnostic
classifications. Manifest/parser/output mismatch regression tests are mandatory.
Pedagogical C17 and proposed syntax are explicitly distinguished from generated
and implemented code.
