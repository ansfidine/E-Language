# E Language — Technical Report — Development Order 013

**Branch:** `feature/do013-dynamic-memory`  
**Base:** `cd290a7` (`feature/do012-null-pointers`)  
**Status:** implementation, local verification and report complete; tri-platform
CI and independent review remain pending at the time of writing. No merge, tag,
force-push or release publication has been performed.

## 1. Executive summary

DO013 had two parts. Phase A hardened the DO012 nullness analysis, reproducing
and correcting false definite-null rejections in unreachable code and across
side-effectful conditions. Phase B implemented the approved dynamic-memory
subset: one canonical `elib.memory` module, bilingual headers, restricted typed
allocation calls, native allocation/release, transactional typed reallocation, a
live-allocation registry active in debug and release, and bounded debug leak
reporting.

Local results: **461 tests pass**, including **94 native execution tests**;
formatting, clippy, workspace build and ASan/UBSan pass. The implementation is
split into a separate correction commit and dynamic-memory commits. Dynamic
memory is implemented only for the documented subset; pointer fields, pointer
arrays, pointer arithmetic/indexing, dynamic arrays, general generics and FFI
remain deferred.

## 2. Branch and baseline

- Base commit: `cd290a775f456cf521fdb0fa030840f751928e14` (`cd290a7`).
- Branch: `feature/do013-dynamic-memory`.
- Baseline verification before work: 436 automated tests and 82 native tests
  passed on the base.
- No duplicate project directory was created; all work is in the existing
  repository.

## 3. Owner-approved decisions

The following decisions were explicitly confirmed for DO013:

- allocation count types: `byte`, `short`, `integer`, `long`;
- constant negative counts are semantic errors; dynamic negative counts and
  checked size overflow are runtime diagnostics, not null-return failures;
- typed reallocation follows the approved special-case policy;
- detected debug leaks are reported but do not change exit status;
- `MemoryFree(null)` / `MemoireLiberer(nul)` accepts the direct null literal;
- allocation and release are explicit; no ownership/borrowing type is required;
- the live-allocation registry works in debug and release;
- debug leak reporting and optional instrumentation are approved.

## 4. Deferred scope

Deferred and not claimed by this report: pointer fields, pointer arrays, pointer
arithmetic/indexing, dynamic arrays, array decay, implicit pointer
initialization, general pointer equality, generics, ownership/borrowing types,
GC, `MemorySize/Copy/Move/Fill`, FFI, packages, file I/O, OOP and E Studio.

## 5. Phase A audit method

Each nullness candidate was reproduced against the baseline before being
classified as a defect. The audit distinguished:

- statically definite null dereferences that must remain rejected;
- unreachable statements that must not produce nullness diagnostics;
- reachability-aware state merges;
- conditions containing calls, which may mutate pointer state;
- loop-carried values from later iterations.

The mandatory runtime null check was never replaced by an assertion or removed
from generated C.

## 6. Reproduced defect 1 — unreachable null dereference

Baseline reproduction:

```e
@lang en;
function main() {
    define Pointer<integer> p = null;
    if (false) { display PointerValue(p); }
    return 0;
}
```

The baseline reported `E-T0049` even though the statement cannot execute. This
was a false compile-time rejection, not a runtime-safety defect.

## 7. Reproduced defect 2 — side-effectful condition

Baseline reproduction:

```e
@lang en;
function boolean bind(Pointer<Pointer<integer>> slot, Pointer<integer> value) {
    PointerValue(slot) = value;
    return true;
}
function main() {
    define integer age = 25;
    define Pointer<integer> ptr = null;
    if (ptr == null && bind(PointerAddress(ptr), PointerAddress(age))) {
        display PointerValue(ptr);
    }
    return 0;
}
```

The baseline reported `E-T0049` after the call could have changed `ptr`. The
call-aware refinement correction removes the false rejection; the runtime guard
remains in generated C.

## 8. Unreachable statement suppression

`analyze_block` now analyzes unreachable statements with nullness reporting
suppressed, then restores the incoming pointer-origin and nullness state. An
unreachable statement cannot:

- report a new definite-null dereference;
- change the reachable merge state for later code;
- hide a reachable runtime check.

The unreachable-code warning `E-S0007` is still emitted.

## 9. Constant-condition branches

Conditions whose value is statically known (`true`, `false`, `!true`, and
parenthesized forms) mark the impossible branch unreachable. The impossible
branch is analyzed for diagnostics but cannot poison the reachable merge.

## 10. Contradictory nullness branches

A pure condition that contradicts the current nullness state (for example
`if (p != null)` when `p` is statically null) makes that branch unreachable.
This prevents both false positives and incoherent refinement.

## 11. Reachability-aware merging

The `if` merge now distinguishes four cases:

| Then completes | Else completes | Resulting nullness |
|---|---|---|
| yes | yes | merge of both branch states |
| yes | no | then state |
| no | yes | else state |
| no | no | incoming state |

Pointer origins use the same reachability filter. A branch that always returns,
breaks or continues no longer contributes an impossible state.

## 12. Side-effect-aware condition refinement

A condition containing a call does not apply null-equality refinements. The call
may mutate a pointer through an alias, so the conservative state is retained.
This applies to `if`, `while`, `do`/`for` conditions and to the left operand of
`&&`/`||` when either side contains a call.

## 13. Loop-carried nullness

Before analyzing repeated bodies (`while`, `do while`, `for`, simplified
`loop`), nullness is weakened. A pointer that is non-null on the first iteration
may be null on a later iteration after assignment or a call. This prevents a
loop-carried false non-null claim without weakening reachable runtime checks.

## 14. State restoration around unreachable analysis

Unreachable branches and statements are analyzed in a saved state and the saved
state is restored afterwards. Without this, an unreachable assignment could
incorrectly refine a later reachable dereference.

## 15. Provenance and runtime-null protection

Phase A preserves the DO012 guarantees:

- null is still pointer-context typed;
- statically definite null dereferences are still `E-T0049`;
- every remaining dereference still calls `ec_null_check` in debug and release;
- null checks precede right-hand-side side effects for checked writes;
- pointer provenance and local-address escape checks are unchanged.

## 16. Parser resource bounds

DO013 also bounded two parser growth paths:

- `MAX_FUNCTION_PARAMETERS = 1024`;
- `MAX_STRUCT_FIELDS = 4096`.

Exceeding either emits `E-P0113` and stops accumulating AST nodes. The
deep-nesting parser test runs on an 8 MiB stack, matching the CLI's main-stack
headroom, so it measures the parser limit rather than the test harness.

## 17. Phase A regression tests

Phase A adds:

- `nullness_ignores_unreachable_control_flow`;
- `nullness_refinement_is_invalidated_across_calls_and_merges_reachable_paths`;
- `loop_carried_nullness_and_side_effect_refinement_execute`;
- `oversized_parameter_and_field_lists_are_rejected_before_ast_growth`.

The two originally reproduced programs are covered, including native execution
of the loop-carried and side-effect cases.

## 18. Canonical module architecture

`elib.memory` is one canonical module with two language headers:

| Item | Value |
|---|---|
| Canonical identity | `elib.memory` |
| French header | `memoire.eh` |
| English header | `memory.eh` |
| Metadata | `elib/memory/module.toml` |
| Implementation | compiler-assisted native runtime |

The module contract is declared once in `compiler/semantic/src/memory.rs` and
shared by semantic analysis and code generation. The headers are real module
documentation and metadata, not textual substitution.

## 19. Header resolution

The compiler recognizes the two header basenames. Resolution does not depend on
the current working directory or repository include paths; a native test runs
from a temporary directory to prove this. Unrelated headers still produce the
existing unresolved-include warning and are rejected by native builds.

## 20. Module metadata

`elib/memory/module.toml` records:

- canonical identity and version;
- French/English headers;
- bilingual exports for allocate/free/reallocate;
- `requires_native_runtime = true`;
- `shared_implementation = true`;
- deferred `MemorySize/Copy/Move/Fill` names.

An integration test verifies that the metadata and the compiler contract agree.

## 21. Language matching and duplicate imports

- A French program including `memory.eh` gets `E-S0009`.
- An English program including `memoire.eh` gets `E-S0009`.
- A second memory-header import gets warning `E-S0008`.
- The canonical module and its symbols are loaded only once.
- All diagnostics are localized.

## 22. Missing imports

Using `MemoryAllocate` without a memory header remains an undefined-identifier
error (`E-S0002`). The implementation does not inject memory exports globally or
as keywords.

## 23. AST typed-call syntax

`Expr::Call` carries optional type arguments, and `Stmt::Expression` represents
a void call statement. These are narrow additions for restricted ELib calls,
not a general generics representation.

## 24. Parser disambiguation

Typed calls are recognized only when `<...>` is followed by a call and the call
is used in an expression or terminated by `;` as a statement. This preserves:

- `a < b` relational parsing;
- `example() = 2` as an invalid assignment target (`E-P0111`);
- `foo();` as a void-call statement;
- `foo() + 1;` as an invalid statement rather than an accidental call.

## 25. HIR memory nodes

The typed HIR has three memory expression kinds:

- `MemoryAllocate { element_ty, count }`;
- `MemoryFree { pointer }`;
- `MemoryReallocate { element_ty, pointer, count }`.

The nodes carry resolved semantic types and are lowered once by codegen.

## 26. Semantic module contract

Memory exports are declared with dedicated symbol kinds, not ordinary function
signatures. The call checker dispatches them before signature lookup. This keeps
the API surface narrow and prevents typed calls from becoming general generics.

## 27. Typed call arity and type arguments

- allocate: exactly one type argument and one value argument;
- reallocate: exactly one type argument and two value arguments;
- free: zero type arguments and one value argument.

Wrong counts produce `E-T0054`/`E-T0005`; typed calls on non-memory functions
produce `E-T0055`.

## 28. Allocation element types

Allocatable types must have a non-empty native layout. Supported categories are
numeric primitives, boolean, character, string and structures. Rejected with
`E-T0051`:

- `void`;
- pointers;
- arrays;
- types without a native layout.

Pointer fields, pointer arrays and recursive types remain deferred.

## 29. Allocation count types

All four integer types are accepted: `byte`, `short`, `integer`, `long`.
Floating-point, boolean, character and aggregate counts are rejected with
`E-T0050`. Counts are converted to the runtime's 64-bit signed parameter exactly
once.

## 30. Constant negative counts

A constant negative count is rejected at compile time with `E-T0050`, including
unary-minus constants. The check uses the existing constant evaluator and does
not guess about dynamic values.

## 31. Dynamic negative counts

A dynamic negative count reaches the runtime and reports `E-R0015` with the
source file/line. It never wraps into a smaller allocation or returns a
misleading null.

## 32. Checked size arithmetic

The runtime checks:

- `count >= 0`;
- element size is non-zero;
- `count <= SIZE_MAX / element_size`;
- registry record capacity arithmetic.

Overflow and invalid counts are controlled runtime errors. There is no arbitrary
small heap limit.

## 33. Zero-count semantics

`MemoryAllocate<T>(0)` returns null without calling `malloc` and without creating
a registry record. `MemoryReallocate<T>(pointer, 0)` releases a live allocation
and returns null. `MemoryReallocate<T>(null, 0)` returns null.

## 34. Uninitialized storage

Allocation uses native `malloc`; storage is intentionally uninitialized. The
compiler does not insert zeroing, copying or hidden initialization. Users must
write before reading, as in C.

## 35. Allocation failure

A native allocation failure returns null. No registry record is created. Callers
must compare against null before dereference; the mandatory runtime null guard
remains if they do not.

## 36. Native lowering

Allocation lowers to a single `ec_memory_allocate` call with:

- the evaluated count;
- the element size and natural alignment;
- a type tag derived from the element type signature;
- the type name, source file and line.

Release and reallocation similarly lower to one runtime call. The memory runtime
is emitted only when `elib.memory` is imported.

## 37. Evaluation order

- The allocation count is evaluated exactly once.
- Reallocation evaluates the pointer exactly once, then the count exactly once.
- Release evaluates the pointer exactly once.
- Pointer and count values are spilled to temporaries before the runtime call, so
  C argument evaluation order cannot reorder user-visible effects.

## 38. Release semantics

`MemoryFree(pointer)` validates that the pointer is a live base allocation with a
matching type tag, removes the record, then calls native `free`. Release does not
null the caller's variable and does not invalidate other aliases statically.

## 39. Freeing null

`MemoryFree(null)` / `MemoireLiberer(nul)` is accepted as a direct null literal
and is a runtime no-op. A typed null pointer variable is also a no-op.

## 40. Static automatic/interior release rejection

When provenance shows that a pointer comes from automatic or interior storage,
`MemoryFree`/`MemoryReallocate` is rejected with `E-T0052`. Provenance that
crosses a function boundary is conservatively unknown at compile time and is
validated by the registry at runtime.

## 41. Live-allocation registry

Each live allocation records:

- base address;
- requested byte size;
- element count and element size;
- natural alignment;
- non-cryptographic type tag and type name;
- source file and line.

The registry is a linear-scan array in DO013. It is raw-address bookkeeping, not
a complete temporal-safety system.

## 42. Registry in debug and release

Registry insertion, validation and removal are compiled in both profiles. Only
the leak-report hook is debug-only. A release native test confirms double free
is still `E-R0013` without a leak report.

## 43. Double free, interior release and unrecognized pointers

The registry rejects:

- double free (`E-R0013`);
- interior pointers that are not a recorded base (`E-R0013`);
- automatic storage passed through a function boundary (`E-R0013`);
- reallocation of an unrecognized base or mismatched type (`E-R0014`).

These are controlled diagnostics, never silent behavior.

## 44. Reallocation policy

`MemoryReallocate<T>(pointer, count)`:

| Input | Behavior |
|---|---|
| null pointer | allocation |
| zero count | release and null |
| same size | normal reallocation |
| different size | normal reallocation, first elements preserved |
| incompatible `T` | compile-time type error when known |
| unrecognized pointer | `E-R0014` |
| allocation failure | null, original preserved |
| size overflow | `E-R0015`, original preserved |

## 45. Reallocation transaction

The runtime finds the record first, checks the type tag, computes the checked
size, calls native `realloc`, and only then updates the record. A failed
`realloc` leaves the record untouched.

## 46. Reallocation failure preservation

`realloc` failure returns null while the original block stays allocated. A native
test forces failure with an address-space-sized request, verifies the original
value is still readable, frees it, and confirms no leak report. This directly
exercises the preservation contract.

## 47. Reallocation special cases

- Reallocating null behaves like allocation.
- Reallocating to zero releases the record and returns null.
- Same-size reallocation follows normal native behavior.
- A mismatched element type is rejected at compile time when statically known,
  and by the registry type tag otherwise.
- Assigning a failed null result back to the only handle loses the preserved
  allocation; this remains the programmer's responsibility and is documented.

## 48. Debug leak reporting

With `EC_DEBUG=1`, an `atexit` hook reports unreleased allocations on stderr:

- total allocation count and requested bytes;
- at most eight records with file, line, type, count and bytes;
- a bounded summary for the remainder.

Reporting does not free memory, mutate the registry or change exit status.

## 49. Leak report exit status

A leaking program that returns 0 still exits 0. The report is advisory
instrumentation. The owner explicitly rejected making leaks fatal in DO013.

## 50. Release-mode leak behavior

Release builds do not install the leak hook. They still compile and use the
registry for double-free/interior/reallocation validation. This keeps release
safety checks while avoiding an unexpected stderr report.

## 51. Debug/release equivalence

Native tests execute null, memory and reallocation cases in both profiles. The
program-visible values are identical; only the debug leak hook differs. Registry
errors remain active in release.

## 52. Generated-C integration and limits

The memory runtime is appended through the shared bounded writer only when the
module is imported. The 64 MiB generated-C budget is unchanged. The runtime uses
only already-required C17 headers (`stdint.h`, `stddef.h`, `stdio.h`,
`stdlib.h`, `stdbool.h`, `inttypes.h`, `limits.h`, `float.h`). No new link
library is required.

## 53. Diagnostics catalogue

| Code | Meaning |
|---|---|
| `E-S0008` | Duplicate memory-module import (warning) |
| `E-S0009` | Memory header language mismatch |
| `E-T0050` | Invalid allocation count |
| `E-T0051` | Unsupported allocation element type |
| `E-T0052` | Static automatic/interior release |
| `E-T0053` | Non-void expression statement |
| `E-T0054` | Wrong number of type arguments |
| `E-T0055` | Typed call on a non-memory export |
| `E-R0013` | Invalid release |
| `E-R0014` | Invalid reallocation |
| `E-R0015` | Invalid allocation size |
| `E-R0016` | Registry metadata failure |

All messages are available in French and English.

## 54. Bilingual examples and traditional C17

Added:

- `examples/en/dynamic_memory.e`;
- `examples/fr/dynamic_memory.e`;
- `examples/reference/c17/dynamic_memory.c`.

The C17 file is pedagogical, hand-written documentation, not compiler output.
Generated C17 remains a separate artifact produced by `ec translate --to c`.
The examples execute as:

```text
25
21
```

## 55. Automated test counts

Local `cargo test --workspace` result: **461 tests pass, 0 failures**.

Breakdown:

| Suite | Tests |
|---|---:|
| CLI integration | 38 |
| CLI unit | 3 |
| Memory-module contract | 2 |
| Native execution | 94 |
| Codegen unit | 38 |
| Diagnostics unit | 12 |
| Lexer unit | 79 |
| Lexer parity | 5 |
| Parser unit | 48 |
| Parser bilingual parity | 9 |
| Semantic unit | 125 |
| Type-table unit | 8 |

The DO012 baseline was 436 total; Phase A added 4 tests and the memory feature
added 21.

## 56. Native execution test counts

**94 native execution tests pass.** New coverage includes:

- bilingual allocation/reallocation/release and structure allocation;
- zero count and free-null no-ops;
- debug leak report content and bounding;
- release-mode silent leaks with registry checks still active;
- double free, interior release and automatic-storage release;
- dynamic negative and overflowing counts;
- count evaluation exactly once;
- failed reallocation preserving the original allocation;
- temporary-directory module resolution;
- compile-time automatic-storage release rejection.

## 57. Sanitizer results

`scripts/sanitizers.sh` passes with ASan and UBSan. New cases:

- allocation, reallocation, release, free-null, zero count and structure
  allocation;
- double free (`E-R0013`);
- invalid reallocation (`E-R0014`);
- invalid dynamic count (`E-R0015`).

The existing arithmetic, bounds, loop, conversion, aggregate and null cases all
remain green.

## 58. Exact implementation commits

| Commit | Content |
|---|---|
| `da8fd0f` | Phase A nullness corrections and parser resource bounds |
| `64d262b` | Typed `elib.memory` module, runtime, registry, docs and examples |
| `f919fe9` | Memory sanitizer coverage |

The final documentation commit is recorded by the branch history; no merge or
tag was created.

## 59. Cross-platform CI

The branch is pushed to `origin/feature/do013-dynamic-memory`. CI run
[`48760684468`](https://github.com/ansfidine/E-Language/actions/runs/48760684468) passed on implementation/report head `6492834` on all three
platforms:

| Job | Result |
|---|---|
| Quality (ubuntu-latest) | success |
| Quality (macos-latest) | success |
| Quality (windows-latest) | success |

Each job ran formatting, clippy, workspace tests, build and sanitizers. The
documentation-only evidence update that records this result does not change
compiler or test code.

## 60. Remaining limitations and completion assessment

Implemented and verified locally: Phase A nullness corrections, parser resource
bounds, canonical bilingual memory module, typed allocation/release/reallocation,
checked size arithmetic, zero-count null, null-free no-op, registry validation in
debug and release, transactional reallocation failure preservation, bounded debug
leak reporting and bilingual examples.

Not implemented: pointer fields, pointer arrays, pointer arithmetic/indexing,
dynamic arrays, array decay, implicit pointer initialization, general pointer
equality, general generics, ownership/borrowing types, GC,
`MemorySize/Copy/Move/Fill`, FFI, packages, file I/O, OOP and E Studio. The
registry does not guarantee use-after-free detection after address reuse, and
pointers escaping to native C may bypass its visibility.

Independent review, owner authorization, tri-platform CI confirmation and any
merge or release decision remain pending.
