# E Language — Technical Report — Development Order 012

**Branch:** `feature/do012-null-pointers`  
**Base:** `7dd91dff9cdc7857d194c6d85688ce46ec86edc5` (`feature/do011-memory-model`)  
**Status:** implementation, local verification and tri-platform CI complete
(final implementation/test commit `1a0dc24`); independent review, merge and
release remain pending. The final documentation head also passes CI.

## 1. Executive summary

DO012 corrected the independent DO011 audit findings in Phase A, then implemented
contextual null pointers and mandatory null-dereference protection in Phase B.
French `nul` and English `null` are one canonical token. Null is typed only by a
pointer context. Static definite-null dereferences are rejected; every remaining
dereference executes a real runtime guard in debug and release builds. Dynamic
allocation remains unimplemented and is deferred to DO013.

Local results: 436 automated tests pass (404 baseline preserved), including 82
native execution tests; formatting, clippy, workspace build and ASan/UBSan pass.
The three-platform CI run passed on `1a0dc24` (Ubuntu, macOS, Windows).
Independent review and owner authorization remain pending.

## 2. DO011 independent audit reconciliation

| Finding | Resolution |
|---|---|
| Host-dependent string layout (`usize`) | Replaced by authoritative 8-byte pointer/size_t and 16-byte string constants. |
| Missing array-wrapper ABI assertions | Size, alignment and `offsetof(data)` assertions emitted for every array wrapper. |
| Structure alignment assertion missing | `_Alignof` assertion added alongside size/offset checks. |
| Intermediate strings built before budget checks | Shared `BoundedText` writer; formatting writes directly against the limit. |
| Full-output duplication / late overflow | Function definitions append into the bounded translation unit; no join of all function text. |
| Function storage used host sizes | Uses semantic native layout and the authoritative 8-byte index/temporary size. |
| Block-scope lifetime escape through pointer parameters | Confirmed defect; parameter skip removed; regression test added. |
| Location temporary accounting preserved | Preserved; null checks reuse the already-spilled pointer temporary. |

## 3. Owner-approved memory decisions recorded

- `nul` (French) and `null` (English), case-sensitive.
- Explicit C-style memory management; no mandatory ownership types, move
  semantics, borrow checker, GC, reference counting, hidden allocation,
  automatic deep copy or implicit release.
- Future typed element-count allocation:
  `MemoireAllouer<T>(count)` / `MemoryAllocate<T>(count)`; count is elements.
- Allocation failure returns null; allocation size arithmetic must be checked.
- Freeing null is a no-op.
- Pointer-containing aggregates copy pointer values shallowly; no ownership
  transfer or hidden allocation/release.
- Null first; allocation later in DO013.

## 4. Remaining unapproved decisions

- Default initialization of uninitialized local pointers.
- Default initialization of pointer fields and arrays of pointers.
- Pointer equality between two non-null pointers.
- Null-to-null comparison and pointer ordering.
- Interior/repeated/dangling release behavior and optional allocation registry.
- Pointer arithmetic, dynamic arrays, FFI nullability.

## 5. Native ABI corrections

`ec-types` now defines one authoritative target layout:

| Representation | Size | Alignment |
|---|---:|---:|
| Pointer | 8 | 8 |
| Native size type | 8 | 8 |
| E string | 16 | 8 |
| Byte | 1 | 1 |
| Short | 2 | 2 |
| Integer | 4 | 4 |
| Long | 8 | 8 |
| Decimal | 4 | 4 |
| Double | 8 | 8 |
| Character | 4 | 4 |
| Boolean | 1 | 1 |

The compiler crate has a compile-time error on non-64-bit hosts and const
assertions for `usize`. Generated C asserts pointer, `size_t`, primitive,
boolean, string, aggregate and array-wrapper size/alignment. No host `usize`
or `align_of` is used to derive language layout.

## 6. Authoritative target-layout architecture

`NativeLayout` is computed solely from `TypeKind` plus the named target
constants. Strings are two native 64-bit fields. Fixed arrays multiply checked
element size. Structures use natural alignment, checked padding and a nesting
limit. Unsupported targets fail closed: the compiler cannot be built on a
non-64-bit host, and generated C cannot compile on an incompatible target.

## 7. Array-wrapper size and alignment assertions

Each generated wrapper now carries:

```c
typedef struct { int32_t data[3]; } ec_array_N;
_Static_assert(sizeof(ec_array_N) == 12, "EC array size mismatch");
_Static_assert(_Alignof(ec_array_N) == 4, "EC array alignment mismatch");
_Static_assert(offsetof(ec_array_N, data) == 0, "EC array data offset mismatch");
```

The values are computed per type; the example is not hardcoded for unrelated
arrays. Structures similarly assert size, alignment and every field offset.

## 8. Generated-C budgeting improvements

- A `BoundedText` writer owns the 64 MiB budget and a sticky overflow flag.
- Formatting writes directly into the bounded buffer; large fragments are not
  assembled first.
- Prototypes and signatures are written piecewise.
- Function definitions write into the same translation-unit buffer; no
  `lines.join("\n")` duplication.
- Overflow aborts with `E-C0010`; partial output is never returned as success.
- The budget is test-configurable through a crate-internal limits value, not a
  production CLI switch.

## 9. Resource-limit regression evidence

Tests cover: generated-C budget, function-storage budget, source exactly at and
above 16 MiB, token limit, parser nesting/binary-chain/initializer limits,
semantic expression depth, 200-diagnostic cap, and controlled rejection without
truncated success. The 64 MiB output limit and 256 KiB per-function safeguard
are unchanged.

## 10. Function storage accounting

Storage reserves parameters, locals, aggregate copies, named-initializer
temporaries, expression temporaries, pointer locations and array index
temporaries using the authoritative layout. The 256 KiB budget remains an
implementation safeguard, not a guarantee against recursion, spill slots,
ABI storage or OS stack limits.

## 11. Pointer provenance preservation

DO011 provenance behavior is retained and rechecked: conditional reassignment,
loop-carried aliases, nested simplified loops, caller-owned aggregate addresses,
local aggregate addresses, dereference followed by member/index access, and
returning local-derived pointers. Null assignment sets provenance to unknown and
nullness to definite null without modifying other aliases.

## 12. Block-scope lifetime investigation

A confirmed defect existed for pointer parameters: assigning the address of an
inner-block local to a pointer parameter bypassed the lifetime check because
parameters were skipped. The parameter exception was removed. A pointer now
cannot outlive a shorter-lived block target even when the pointer itself is a
parameter. Regression: `block_scope_lifetime_expiration_is_rejected_for_pointer_parameters`
(`E-T0010`).

## 13. Null vocabulary implementation

`nul`/`null` moved from reserved-future to implemented reserved vocabulary and
produces `TokenKind::Null`. `Null`, `NUL` and `Nul` remain ordinary identifiers.
A failed resolution whose spelling differs only by case gets a case-sensitive
suggestion. Wrong-language spellings remain unresolved identifiers.

## 14. Contextual null typing

There is no public null primitive type. The AST has `NullLiteral`; semantic
analysis produces `HirExprKind::Null` only when the expected type is a pointer.
Valid contexts: pointer initializer, assignment, comparison with a typed
pointer, typed argument and pointer return. Standalone/null-into-non-pointer
contexts produce `E-T0047`. Unresolved null never reaches codegen.

## 15. Null comparison semantics

`==` and `!=` are implemented with exactly one typed pointer operand, in either
order. Null-to-null comparison, ordering (`< <= > >=`), null arithmetic and
comparisons with non-pointers are rejected (`E-T0047`/`E-T0048`). No integer zero
is interpreted as null.

## 16. Pointer assignment and aliasing

Null can replace a valid pointer and vice versa. Assigning null does not free
memory, modify the old target or invalidate other aliases. `first = null;
PointerValue(second) = 30;` leaves `age` at 30. Pointer copies remain ordinary
value copies; no ownership transfer exists.

## 17. Function argument and return semantics

A typed pointer parameter accepts null. A pointer-returning function can return
null. Null is contextually typed from the signature. Returning a pointer to
expired local storage remains rejected. Null crossing a function boundary is
not assumed non-null; runtime protection remains active.

## 18. Nullness analysis

Conservative states are `Null`, `NonNull` and `Uncertain`, separate from
provenance. Refinement recognizes `p == null`, `p != null`, `!`, `and`/`or`
short-circuit paths and branch true/false arms. Loops and arbitrary calls
weaken refined states conservatively. Only `Null` triggers a compile-time
rejection; `Uncertain` still receives the runtime guard.

## 19. AST and HIR changes

- `ast::Expr::NullLiteral`.
- Canonical rendering `(null)`, identical in French and English.
- `HirExprKind::Null` carrying a resolved pointer type.
- No `TypeKind::Null` and no public null primitive.

## 20. Native C17 lowering

Null lowers to standard `NULL` from `<stddef.h>`. Comparisons lower to ordinary
pointer comparisons. No pointer-to-integer conversion is generated. A dereference
is lowered to a null-check call followed by `*pointer`.

## 21. Runtime null-check architecture

```c
EC_RUNTIME_FN void *ec_null_check(void *pointer, const char *file, int line) {
    if (pointer == NULL) {
        ec_runtime_fail(EC_R_NULL_DEREFERENCE, file, line);
    }
    return pointer;
}
```

The check is a real call, not an assert or debug macro. The pointer expression is
spilled once; the guard uses that temporary. It is emitted for reads, writes,
member access, array element access, nested dereferences and address-through-
dereference. Assignment destinations are checked before the RHS is evaluated.

## 22. Localized diagnostics

- `E-T0047` — null requires a pointer context.
- `E-T0048` — null comparison requires one typed pointer and `==`/`!=`.
- `E-T0049` — statically definite null dereference.
- `E-R0012` — runtime null pointer dereference, file/line, non-zero exit.
- English and French wording is implemented. No generated C variable name is
  exposed.

## 23. Evaluation-order verification

Tests verify left-to-right/exactly-once evaluation and that a failing pointer
assignment destination is checked before RHS side effects. The generated C for
`PointerValue(getNull()) = sideEffect()` contains the guard before the call and
does not print `SIDE`.

## 24. Debug and release equivalence

Null checks are emitted regardless of optimization profile. Native tests run the
same null program with `--debug` and `--release` and compare output. Sanitizer
builds run at `-O1` with ASan/UBSan.

## 25. French, English and traditional C17 examples

Implemented references:

- `examples/en/null_pointers.e`
- `examples/fr/null_pointers.e`
- `examples/reference/c17/null_pointers.c` (pedagogical equivalent)

Both E programs execute and produce equivalent output with localized empty-pointer
text.

## 26. Actual generated C17 examples

Dereference shape (illustrative; names vary):

```c
int32_t* ec_t_0 = ec_fn_getNull_10();
(void)ec_null_check((void*)ec_t_0, "program.e", 4);
(*ec_t_0) = ec_fn_sideEffect_11();
```

Null comparison shape:

```c
int32_t* ec_t_0 = ec_v_11;
int32_t* ec_t_1 = NULL;
bool ec_t_2 = (ec_t_0 == ec_t_1);
```

## 27. Native execution transcripts

Dynamic null read:

```text
program.e:5: runtime error[E-R0012]: null pointer dereference
```

Null assignment target with a side-effecting RHS prints no RHS output before the
same `E-R0012` failure. French output:

```text
Pointeur vide
25
-1
30
```

## 28. Updated ELib memory architecture

The approved API names are recorded in ADR-041 and
`docs/architecture/MEMORY_LIBRARY.md`: `MemoireAllouer`/`MemoryAllocate`,
`MemoireReallouer`/`MemoryReallocate`, `MemoireLiberer`/`MemoryFree`,
`MemoireTaille`/`MemorySize`, `MemoireCopier`/`MemoryCopy`,
`MemoireDeplacer`/`MemoryMove`, `MemoireRemplir`/`MemoryFill`. They are ELib
library names, not keywords. `memoire.eh`/`memory.eh` and implementation are
DO013.

## 29. Ownership model reconciliation

ADR-039/041 no longer require unique owning pointer types, move operations,
borrow syntax, clone operations or compile-time ownership tracking. Ordinary
`Pointeur<T>` remains a C-style pointer. Ownership is a programming
responsibility. Optional future ownership abstractions require separate
approval.

## 30. Updated ADR status

- ADR-038 — approved/implemented; DO012 corrections recorded.
- ADR-039 — partially approved; null implemented; allocation deferred.
- ADR-040 — approved/implemented except pointer defaults.
- ADR-041 — architecture approved; implementation deferred to DO013.
- ADR-042 — shallow-copy contract approved; pointer fields deferred.
- ADR-043 — proposed; no implementation.
- ADR-044 — approved/implemented 64-bit native ABI.

## 31. Actual automated test counts

**436 passed, 0 failed.** Baseline 404 preserved; 32 tests added.

| Target | Passed |
|---|---:|
| CLI unit | 3 |
| CLI integration | 38 |
| Native execution | 82 |
| Codegen unit | 36 |
| Diagnostics unit | 12 |
| Lexer unit | 79 |
| Lexer parity | 5 |
| Parser unit | 46 |
| Parser parity | 9 |
| Semantic unit | 118 |
| Type-table unit | 8 |

## 32. Actual native execution test counts

82 native tests (68 baseline + 14 new). New coverage includes array-wrapper ABI
for every primitive/aggregate category, bilingual null declaration/comparison/
reassignment, aliasing, function boundaries, short-circuiting, dynamic read/
write/member failures, RHS ordering, debug/release equivalence, and the bilingual
null reference programs.

## 33. Sanitizer results

`./scripts/sanitizers.sh` passes with ASan+UBSan on the local macOS host. New
cases: `tests/native/sanitizer_null.e` (valid pointer access, comparisons, alias,
aggregate member) and `tests/native/sanitizer_null_deref.e` (controlled `E-R0012`,
not a sanitizer-detected invalid access). Windows sanitizers remain a documented
platform limitation.

## 34. Exact commit SHAs

- Phase A layout/budget/provenance correction: `21dc358`
- Phase A ABI/resource/lifetime tests: `d008f27`
- Null language/runtime implementation: `d9ea715`
- Null bilingual/native/ASan coverage: `0c590aa`
- Compiler module documentation: `f17b9dc`
- Bilingual reference programs and native test: `eff0594`
- Architecture/specification/ADR documentation: `202a93c`
- CI-evidence documentation: `c70af8e`
- Loop/nested null coverage and final counts: `1a0dc24`
- Final CI-record metadata commit: the commit immediately following `1a0dc24`
  on `feature/do012-null-pointers`.

## 35. Cross-platform CI run links

Green run on final implementation/test commit `1a0dc24`:

- https://github.com/ansfidine/E-Language/actions/runs/48737062403

All three `Quality` jobs passed: Ubuntu, macOS and Windows, covering formatting,
clippy, workspace tests, build and Linux/macOS ASan/UBSan. The earlier run on
`8286907` (`48736456067`) also passed. The final CI-record commit is
documentation-only and is verified by its own run on the same workflow. Earlier
DO011 CI is not used as evidence.

## 36. Updated integration plan

- Stack base: DO011 `7dd91df`.
- DO012 branch: `feature/do012-null-pointers`.
- Merge order: DO012 after independent review and green tri-platform CI, before
  DO013 allocation.
- Expected conflicts: ADR-038…044, specification status tables, PROJECT_STATUS,
  CHANGELOG and README. Null code is isolated to lexer/AST/parser/semantic/codegen.
- Do not merge DO013, pointer fields, pointer arithmetic, dynamic arrays or ELib
  memory headers into the DO012 integration.
- `v0.1.0-alpha.1` remains unpublished.

## 37. Remaining limitations

- No complete invalid/dangling/freed-pointer detection beyond fixed arrays.
- No pointer arithmetic, ordering, casts or general pointer equality.
- No default pointer initialization, pointer fields or pointer arrays.
- No dynamic allocation/release.
- No formal proof of lifetime analysis; block-scope and direct escapes are
  conservative checks only.
- Null-check elimination is intentionally absent.
- Cross-platform CI and independent architectural verification are pending.

## 38. DO013 allocation implementation proposal

Detailed proposal: `docs/development/DO013_ALLOCATION_PROPOSAL.md`.

1. Approve a narrowly scoped typed library-call mechanism for
   `MemoryAllocate<T>(count)` without general generics.
2. Resolve `T` at compile time, compute `count * sizeof(T)` with checked
   arithmetic and pass element size/alignment to the ELib runtime.
3. Return `Pointer<T>` or null on failure; zero-size policy must be finalized.
4. Implement `MemoryFree` with null as a no-op; document/reject interior and
   repeated release unless an optional registry is approved.
5. Add `memoire.eh`/`memory.eh` registration and module resolution.
6. Keep pointer fields, arrays of pointers, recursive structures, pointer
   arithmetic and dynamic arrays out of DO013.

## 39. Owner decisions required before DO013

- Final zero-size allocation policy.
- Whether any allocation registry/debug instrumentation is approved.
- Invalid/interior/repeated release behavior.
- Typed allocation type-argument surface and error behavior on unsupported
  element types.
- Whether pointer fields/default pointer initialization enter DO013 or a later
  milestone.
- Whether allocation limits are specified beyond checked size arithmetic.

## 40. Final completion assessment

Phase A audit corrections and Phase B null-pointer implementation are complete,
locally verified and green on tri-platform CI at `1a0dc24`. DO012 is **not yet closed**:
independent architectural verification and owner merge authorization remain.
Dynamic allocation remains unimplemented. No merge, tag or release publication
was performed.
