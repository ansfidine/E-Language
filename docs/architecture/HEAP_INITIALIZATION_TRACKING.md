# Heap Initialization Tracking — DO018 Investigation

**Status:** Investigation only. No mandatory initialization-checking policy is
enabled in production programs. Every design below is a proposal unless marked
implemented.

## 1. Current behavior

`MemoryAllocate<T>(count)` returns uninitialized storage, like `malloc`.
`MemoryReallocate<T>` preserves existing bytes and exposes new uninitialized
storage. `MemoryFill` initializes a validated destination range; `MemoryCopy`
and `MemoryMove` copy source representations, including representation copied
from uninitialized source elements. Dynamic-array append/resize initialize the
elements they logically expose. Direct heap reads remain the programmer's
responsibility.

Reproduction: the following program is accepted and reads uninitialized heap
storage. It is intentionally not run as a successful reference.

```c
@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(5);
    if (numbers == null) { return 1; }
    display numbers[0]; /* uninitialized read */
    MemoryFree(numbers);
    return 0;
}
```

ASan/UBSan do not universally detect uninitialized reads; MemorySanitizer can,
but is platform/toolchain limited and not part of the current workflow.

## 2. Threat and correctness model

The current model guarantees allocation identity, type/layout, range, null,
bounds and registry checks. It does not guarantee that a typed value was
written before it is read. A future tracker must distinguish:

- allocation storage exists;
- an element has a valid typed value;
- a structure field was explicitly written;
- padding bytes are representation, not semantic fields;
- a copy from uninitialized source does not create an initialized destination.

False positives (rejecting valid programs) and false negatives (missing real
reads) must be documented. Initialization metadata is not ownership metadata.

## 3. Alternative models

| Model | Memory overhead | Runtime overhead | Compiler complexity | Alias/partial aggregate handling | Reallocation | Copy/move propagation | Bounded? | Main risk |
|---|---|---|---|---|---|---|---|---|
| Static tracking | none | none | high | flow/alias/field-sensitive analysis required | facts must be reset/grown | precise only in simple cases | yes | misses aliases and external effects; false negatives |
| Per-element bitmap | 1 bit/element | hash-free O(1) test/set for direct indices | medium | element-level only; fields need masks | bitmap realloc; new bits clear | copy/move bitmap ranges | yes | aliasing through raw pointers; bitmap allocation failure |
| Range list | O(number of intervals) | O(intervals) lookup; sparse writes can grow unbounded | medium | coarse ranges only | extend/split intervals | range copy/move | requires explicit cap | worst-case fragmentation; false positives when merging |
| Hybrid | static + bounded bitmap/range | low for static, bounded runtime | high | static facts + conservative fallback | combined metadata transaction | conservative merge | yes | complexity and divergence between analyses |
| Debug-only instrumentation | debug only | debug only | low/medium | same as chosen runtime model | debug metadata only | debug only | yes | release semantics remain unchecked; users may assume guarantees |

## 4. Granularity

A single “initialized allocation” bit is insufficient. Assigning one structure
field does not initialize sibling fields, and padding bytes are not semantic
fields. A future design must choose:

- byte representation (too strict for padding, too weak for typed validity);
- element-level initialization (adequate for primitive arrays);
- field-sensitive initialization for aggregates;
- nested aggregate paths.

The initial recommendation is element-level tracking for primitive/string
elements and explicit all-fields initialization for aggregates. A structure
copy may initialize all fields only when every source field is initialized.
Partial writes leave the aggregate conservatively partially initialized.

## 5. Reallocation and failure atomicity

Successful growth preserves initialized prefixes and marks new elements
uninitialized. Shrink preserves metadata for the retained logical prefix or may
discard the removed tail. Failed growth preserves both storage and metadata.
Moving/same-address simulation must not alter facts beyond the successful
transaction.

Any bitmap/range metadata allocation must be prepared **before** native
reallocation, alongside the memory registry. No fallible tracking allocation is
allowed after successful native reallocation. Metadata preparation failure
must leave the original allocation and descriptor usable.

Same-address simulation remains bookkeeping-only and is not proof of native C17
lifetime behavior.

## 6. Extended memory operations

- `MemoryFill` marks the complete validated destination range initialized only
  when the fill value itself is fully initialized (or is a literal/known value).
- `MemoryCopy` marks destination elements initialized only where source
  elements were initialized. Overlap is rejected.
- `MemoryMove` must snapshot source facts before movement; overlapping source
  facts must not be destroyed before propagation.
- Zero-count operations change no initialization facts.
- Pointer-containing aggregates remain unsupported by copy/fill in DO018.
- Strings are immutable values; a valid string value may be treated as
  initialized as a whole.

## 7. Prototype

`tests/research/heap_initialization_benchmark.c` is an isolated C17 prototype,
built by `scripts/heap_initialization_benchmark.sh`. It compares untracked,
per-element bitset and bounded sorted-range models for:

- sequential fill/read;
- sparse writes/reads (about 1,024 ranges at 1M elements);
- resize;
- copy/move;
- pointer-free structure arrays;
- 64 simultaneous allocations.

It is not compiler-generated code and is not a language contract.

Timing limitations: the benchmark uses `clock_gettime(CLOCK_MONOTONIC)` and
best-of-three runs. The 1,000-element timings (0.0000–0.0040 ms) are below
reliable wall-clock resolution and are retained only to show scale, not for
model selection. Allocation and cleanup are included in each workload.
`volatile sink` keeps results observable, but the compiler may still optimize
individual loop mechanics. Sparse ranges are capped at 2,048 intervals, so the
prototype does not model unbounded interval growth. No result is a production
guarantee.

Environment: Apple M4, 32 GiB RAM, macOS 27.0.1 arm64, Apple clang 21.0.0,
`-std=c17 -O2`, best of three runs. Times are milliseconds and include
allocation, tracking, workload and cleanup.

| Workload | Size | Untracked | Bitmap | Ranges |
|---|---:|---:|---:|---:|
| Sequential | 1,000 | 0.0000 | 0.0040 | 0.0010 |
| Sequential | 100,000 | 0.0270 | 0.4290 | 0.0600 |
| Sequential | 1,000,000 | 0.3150 | 3.4780 | 0.5970 |
| Sparse | 100,000 | 0.0030 | 0.0020 | 0.3860 |
| Sparse | 1,000,000 | 0.0020 | 0.0090 | 0.3840 |
| Resize | 1,000,000 | 0.1670 | 2.6190 | 0.0530 |
| Copy/move | 1,000,000 | 0.8280 | 2.5170 | 0.1840 |
| Structures | 1,000,000 | 0.8420 | 2.6950 | 0.7570 |
| 64 allocations | 1,000,000 | 0.0870 | 2.0290 | 0.0610 |

Observations:

- Bitmap has predictable O(1) checks but substantial per-operation overhead in
  this prototype (roughly 8–11× on dense 1M workloads).
- Range tracking is cheap for dense/coalescing ranges but degrades sharply with
  many sparse intervals (sparse 100k: 0.386 ms versus 0.003 ms untracked).
- The prototype is deliberately simple; production optimization, branch
  prediction, compiler inlining and metadata cache locality would change
  absolute numbers. These results must not be presented as universal
  guarantees.

## 8. Recommendation

1. Do **not** enable a mandatory release-mode initialization checker in DO018.
2. Continue with the current documented programmer obligation.
3. If owner approval follows, prefer a hybrid:
   - static “definitely initialized” facts for straight-line/local cases;
   - a bounded runtime bitset only for heap allocations that opt into the
     checked build policy;
   - conservative aggregate field masks or “partial” state;
   - metadata limits and recoverable metadata allocation integrated with the
     registry transaction.
4. Offer a debug-only diagnostic mode first, with no release semantic change,
   and measure false positives on the reference corpus.
5. Treat any diagnostic (`E-T0076` proposal) as a controlled compile/runtime
   diagnostic, never silent zeroing or `calloc` substitution.

## 9. Proposed metadata limits (unapproved)

- Maximum tracked elements per allocation: 16,777,216.
- Maximum tracker metadata: 2 MiB per allocation / 64 MiB per program.
- Maximum range intervals: 4,096 per allocation, then merge conservatively.
- Bitmap growth must be prepared before native reallocation.
- Tracking metadata allocation failure is recoverable for collection operations
  and fatal only for established public memory contracts if a mandatory policy
  is later approved.

## 10. Decisions requiring owner approval

- Whether initialization checking is mandatory, opt-in or debug-only.
- Element vs field granularity and aggregate policy.
- Static/runtime/hybrid model.
- Diagnostic code and compile-time vs runtime behavior.
- Metadata limits and failure policy.
- Interaction with `MemoryCopy`/`MemoryMove` from partially initialized source.
- Whether string values are always considered initialized.
- Release-mode performance budget.
- Whether the tracking state is observable by libraries or only by the compiler.
