# Writable Pointer Provenance — DO023

**Status:** Implemented in DO023 Gate A/B after the approved runtime-safety
direction (D02). The model is enforced in semantic analysis and supplemented by
runtime null/output checks.

## Problem

DO022 validated output pointer *types* and rejected null literals, but accepted
any parameter identifier as an output pointer. A parameter could contain a
pointer to released or reallocated heap storage, a copied/unknown pointer, or a
pointer whose lifetime had ended. Native helpers also initialized outputs before
validating every destination. A non-null pointer is not proof of writable
lifetime or ownership.

## Supported model

A writable output argument must be one of:

1. A direct `PointeurAdresse(...)` / `PointerAddress(...)` of a writable
   variable or parameter.
2. An existing output pointer parameter that is provably forwarded from a
   supported caller argument.

Forwarding is validated interprocedurally:

- Semantic analysis marks a parameter as writable-output when it is passed to a
  file/resource/string/input output position.
- Recorded call sites propagate output-parameter use to caller parameters.
- A fixpoint handles nested forwarding and recursion.
- Every recorded call argument for an output parameter must be a direct address
  or an approved forwarded output parameter.
- Public/mixed-language calls use the same canonical function identity.

The model preserves legitimate modular forwarding such as:

```c
function FileStatus writeSegment(Pointer<File> file, string text,
                                 Pointer<long> bytes) {
    return FileWrite(file, text, bytes);
}
```

with callers passing `PointerAddress(bytes)`.

## Rejected forms

| Form | Result |
|---|---|
| Null literal | Compile-time rejection |
| `Pointer<long>` variable holding an indirect address | `E-T0097` |
| Freed or reallocated heap pointer | `E-T0097` at the forwarding call |
| Member/index address | `E-T0097` |
| `PointerValue`/dereferenced pointer output | `E-T0097` |
| Unknown provenance/temporary | `E-T0097` |
| Incorrect pointer type | Existing type diagnostics |
| Null parameter reassigned inside callee | Runtime non-null guard / unsupported status |

Heap output pointers are intentionally unsupported in DO023. Valid live heap
storage may be read as content, but an output destination must be stack-backed
and reachable through the approved forwarding chain.

## Runtime ordering

- Output scalar initialization is null-guarded and happens before resource
  use, but only after the output pointer is statically accepted.
- Destination descriptors (owned text, file resources) are validated before
  opening files, consuming input or writing.
- Beginner path reading validates its destination before any open.
- Expected null/invalid destinations return a controlled status where the
  contract permits; corrupted ownership/lifetime invariants remain fatal.

## Limitations

- General pointer provenance for arbitrary dereference/arithmetic remains
  outside this model.
- Declaration-only/external functions cannot be assigned an output-parameter
  summary; unsupported external output forwarding is rejected by the absence of
  a body/summary rather than assumed safe.
- Collection `PointerValue` descriptor forms retain their pre-existing
  restrictions; they are not widened by DO023.
- Supported native architectures require the existing 64-bit `size_t` ABI.

## Permanent tests

- `writable_output_pointer_provenance_is_enforced` covers direct, nested,
  parenthesized, French, null, pointer-variable, freed-heap, reallocated-heap and
  member forwarding cases.
- Existing file-resource/string tests cover direct addresses, repeated writes,
  null-literal rejection, reassigned-null parameters and mixed-language
  forwarding.
- File/input runtime harnesses cover null output pointers and destination
  validation ordering.
