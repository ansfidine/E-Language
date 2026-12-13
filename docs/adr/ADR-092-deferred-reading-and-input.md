# ADR-092: Deferred public reading and standard input

- **Status:** Accepted for DO020
- **Date:** 2026-12-13
- **Related:** ADR-091, ADR-087

## Decision

DO020 does not implement `FichierLire`/`FileRead`, `FichierFin`/`FileEnd`,
`lire`/`read`, whole-file reading, standard input, binary APIs, seeking, file
locking, atomic replacement, durability synchronization, deletion, renaming or
directory management. These names remain reserved/deferred vocabulary.

EOF/read semantics must be designed together with a future string ownership and
buffer contract. File-size equality with the current position is not, by itself,
a complete EOF contract.
