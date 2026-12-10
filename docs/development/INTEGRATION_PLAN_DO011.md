# Integration Plan — Development Order 011

- **Reviewed baseline:** `12a8af1`
- **Branch:** `feature/do011-memory-model`
- **Status:** Mandatory pointer/resource/ABI corrections implemented and green
  on Ubuntu/macOS/Windows (`48648784700`); memory-model architecture proposed;
  no dynamic-memory feature implemented
- **Policy:** no merge, force-push, tag or publication without owner approval

## 1. Mandatory correction mapping

| Requirement | Implementation | Evidence |
|---|---|---|
| State-aware pointer provenance | `pointer_origin_in`/escape analysis use supplied state | new semantic pointer tests |
| Addressability validation | lvalue/type/symbol-kind checks in `check_address` | addressability test matrix |
| Bounded source reading | `read_source_bounded` with hard read limit | driver unit test |
| Bounded C generation | incremental function/aggregate output budget | codegen limits |
| Token count limit | lexer `MAX_TOKENS` | documented implementation limit |
| Named initializer limit | parser/semantic element caps | parser/semantic limits |
| 64-bit native ABI verification | C static assertions | sanitizer/native compile |
| Function storage documentation | budget counted and limitations documented | ADR-038/AGGREGATE_ABI |

## 2. Memory design deliverables

Proposed, **not implemented**:

- `docs/architecture/MEMORY_MODEL.md`;
- `docs/specification/MEMORY_SAFETY.md`;
- `docs/architecture/MEMORY_LIBRARY.md`;
- ADR-039 storage durations/memory model;
- ADR-040 null pointer semantics;
- ADR-041 dynamic allocation/ownership;
- ADR-042 pointer-containing aggregates;
- ADR-043 pointer arithmetic/dynamic arrays;
- ADR-044 native ABI/interoperability.

## 3. Owner approval gates

1. Null representation/contextual typing/equality/defaults/runtime checks.
2. Owning vs borrowed pointer syntax and move semantics.
3. Allocation surface (typed vs byte-count vs element-count), failure/zero/
   overflow/alignment behavior.
4. Pointer fields/recursive structures and shallow-copy policy.
5. Pointer arithmetic and length-aware dynamic arrays.
6. FFI ownership/nullability boundary.
7. ELib memory module names and registration.

No implementation may begin until the relevant ADR is accepted.

## 4. Milestone reconciliation

- Existing M06/M07/DO009/DO010 behavior is preserved.
- DO011 does not implement dynamic allocation, null pointers, pointer fields,
  pointer arithmetic, dynamic arrays, OOP, GC or file I/O.
- The 64-bit native ABI remains the supported target; no cross-compilation
  claim is introduced.

## 5. Integration sequence

1. Review and verify DO011 corrections.
2. Obtain owner decisions on proposed memory ADRs.
3. Implement approved memory features in a new order with separate commits.
4. Re-run all quality gates and tri-platform CI.
5. Plan stacked merge/release only after explicit authorization.
