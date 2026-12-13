# ADR-074: Hardened ELib metadata contracts

- **Status:** **Approved and implemented (DO019)**
- **Date:** 2026-12-13
- **Related:** ADR-070, ADR-058, ADR-068, ADR-069

## Decision

ELib metadata schema version 2 requires explicit presence of every mandatory
module/export field, including typed argument contracts. Duplicate fields and
singleton sections are rejected. Canonical identities use exact namespace and
character-component validation. Contracts use a restricted typed grammar
(primitives, void, pointers, dynamic-array descriptors, descriptor references,
type parameters, file resource/mode tokens) and must agree with known semantic
operation contracts at build time.

Absent and explicitly-zero values are distinct. Missing fields never become
silent defaults. Schema v1 is superseded; both current standard modules migrate
to v2 and unknown versions are rejected.

## Consequences

Malformed or inconsistent metadata fails compiler construction. Internal
metadata expressiveness does not authorize new source-language syntax or
user-defined generics.
