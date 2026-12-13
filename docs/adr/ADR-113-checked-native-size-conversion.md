# ADR-113: Checked native size conversion

- **Status:** Accepted — DO023 Gate A, owner-approved architecture D10
- **Date:** 2026-12-14
- **Related:** ADR-104, FILE_READ_RECOVERY_MODEL.md

## Decision

Signed 64-bit values converted to native `size_t` must first be nonnegative and
representable. `ec_size_from_i64` performs this check; negative or
unrepresentable requests return the approved recoverable status. The existing
runtime ABI asserts 64-bit `size_t`; 32-bit targets are not claimed.

## Consequences

Read requests and capacity arithmetic cannot silently truncate on a narrower
target. Memory, collection, string and file paths were audited; existing
checked count/range logic remains.
