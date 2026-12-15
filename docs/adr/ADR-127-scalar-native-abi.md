# ADR-127: Scalar native ABI mapping

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** ADR-126, NATIVE_ABI_MODEL.md

## Proposal

Map integer to `int32_t`, long to `int64_t`, decimal to `float`, boolean to C17
`bool`/`_Bool`, and void to `void`. Do not assume native C `long`, `int`,
`double` or `size_t` matches E types. Reject integer-based boolean conventions in
the initial ABI.
