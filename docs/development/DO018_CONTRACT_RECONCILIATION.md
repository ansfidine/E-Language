# DO018 Contract Reconciliation

**Status:** Phase B approved contracts. Pending rows remain unapproved.

| Area | DO017 provisional behavior | DO018 approved behavior | Implementation | Regression coverage | Specification |
|---|---|---|---|---|---|
| ArrayCreate | zero capacity only | unchanged and stable | `check_collection_call`; collection runtime | semantic contract tests; collection faults | DYNAMIC_ARRAYS §3 |
| ArrayAppend | bool, failure-atomic | unchanged and stable | collection HIR/codegen/runtime | native collection tests; collection faults | DYNAMIC_ARRAYS §3 |
| ArrayLength/Capacity | long, non-copying variable/PointerValue | unchanged and stable | descriptor field lowering | native/debug-release tests | DYNAMIC_ARRAYS §4 |
| ArrayResize | bool, typed fill, shrink retains capacity | unchanged and stable; fill always evaluated once | collection HIR/codegen/runtime | `collection_resize_evaluates_fill_exactly_once_even_without_growth` | DYNAMIC_ARRAYS §4 |
| ArrayFree | void, reset descriptor | unchanged and stable; repeated empty release allowed | collection runtime | `collection_release_is_repeatable_and_the_descriptor_is_reusable` | DYNAMIC_ARRAYS §5 |
| Descriptor copying | rejected | unchanged | semantic checks | descriptor copy/escape tests | ADR-068 |
| MemorySize | long, null pending | null rejected; registered bytes | memory HIR/runtime | semantic null test; native size tests | MEMORY_SAFETY §DO018 |
| MemoryCopy | void, non-overlap | unchanged and stable | memory HIR/runtime | extended-memory harness | ADR-069 |
| MemoryMove | void, overlap allowed | unchanged and stable | memory HIR/runtime | extended-memory harness | ADR-069 |
| MemoryFill | void, typed value | unchanged and stable | memory HIR/runtime | extended-memory harness | ADR-069 |
| Zero-count memory | pending | validated no-op; offset==count valid | `ec_memory_range_start` | native zero-count tests | ADR-069 |
| Null memory | mixed pending | free no-op; others controlled diagnostics | semantic/runtime | semantic/native null tests | ADR-069 |
| Nonzero capacity | pending | still rejected | semantic | `dynamic_array_rejects_nonzero_initial_capacity` | ADR-068 |
| Pointer/nested elements | rejected pending | still rejected | semantic | element matrix tests | ADR-068 |
| Element addresses | rejected pending | still rejected | semantic | element-address test | ADR-068 |
