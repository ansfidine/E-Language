# DO013 Allocation and Release Proposal

**Status:** Historical design proposal prepared under DO012 §33–§34. The
approved subset — typed allocation, release and reallocation — is now
implemented; see `docs/development/DO013_TECHNICAL_REPORT.md` and
`docs/architecture/MEMORY_LIBRARY.md`. Decisions in this proposal that were not
approved remain unimplemented.

**Related:** ADR-039, ADR-040, ADR-041, ADR-042, ADR-044.

## 1. Scope

DO013 may implement:

- typed element-count allocation;
- explicit release;
- allocation-failure handling via null;
- the approved ELib memory headers;
- controlled runtime diagnostics for size overflow and invalid release where
  approved.

DO013 must not implement:

- general generics, function overloading or type classes;
- mandatory ownership types, move semantics or a borrow checker;
- pointer fields, arrays of pointers or recursive structures;
- pointer arithmetic, pointer ordering, casts or dynamic arrays;
- GC, reference counting or automatic scope-based release;
- FFI, package management or E Studio.

## 2. Why a narrow typed-call mechanism

`MemoryAllocate<T>(count)` needs `T` at compile time to compute element size and
alignment, but the language does not have general generics. The recommended
approach is a **narrow compiler-recognized typed library call**, not a new
general type-argument system:

1. The callee is an approved ELib declaration from `memoire.eh`/`memory.eh`.
2. The compiler recognizes the declaration's typed-allocation contract.
3. The explicit type argument is resolved through the existing `TypeRef`
   parser and semantic type table.
4. The result is `Pointer<T>`.
5. Code generation passes native size/alignment to the ELib runtime entry point.

This mechanism must not make arbitrary library calls generic. It should be
limited to the approved allocation surface and independently reviewed.

## 3. Public surface

| French | English | Shape |
|---|---|---|
| `MemoireAllouer<T>(count)` | `MemoryAllocate<T>(count)` | `Pointer<T>` or null |
| `MemoireReallouer<T>(ptr, count)` | `MemoryReallocate<T>(ptr, count)` | `Pointer<T>` or null |
| `MemoireLiberer(ptr)` | `MemoryFree(ptr)` | `void`; null is a no-op |
| `MemoireTaille(ptr)` | `MemorySize(ptr)` | proposed size query; approval required |
| `MemoireCopier(dst, src, bytes)` | `MemoryCopy(dst, src, bytes)` | proposed; approval required |
| `MemoireDeplacer(dst, src, bytes)` | `MemoryMove(dst, src, bytes)` | proposed; approval required |
| `MemoireRemplir(dst, value, bytes)` | `MemoryFill(dst, value, bytes)` | proposed; approval required |

These are ELib names, not lexer keywords. Header registration and module
resolution are part of DO013, not DO012.

## 4. Type resolution and ABI

For `MemoryAllocate<T>(count)`:

- resolve `T` using the normal type parser and semantic table;
- reject `void`, error, function, incomplete and unsupported types;
- obtain `size = TypeTable::native_layout(T).size`;
- obtain `alignment = TypeTable::native_layout(T).alignment`;
- reject layouts that are not fixed 64-bit native-compatible;
- produce HIR that records `T`, element size and alignment explicitly;
- lower to a native runtime call with `count`, `size`, `alignment` and a
  source location.

The ELib wrapper must not re-derive `sizeof(T)` from a C type name. The compiler
is the authority for semantic layout; the runtime receives plain integers.

## 5. Count arithmetic and limits

Recommended contract:

- `count` is an unsigned element count after checking the source integer;
- negative counts are rejected at compile time when constant, otherwise at
  runtime before conversion;
- `count * element_size` uses checked multiplication;
- addition of allocator metadata/alignment uses checked arithmetic;
- a proposed maximum single allocation is checked before calling the native
  allocator (owner must choose the limit; a conservative default such as the
  existing aggregate/function budget is recommended for education);
- overflow is a controlled runtime failure (`E-R0013` proposed), not
  wraparound;
- allocation failure returns null and does not terminate the process.

## 6. Zero-sized allocation

Recommended policy: `count == 0` allocates nothing and returns null. This is
consistent with “allocation failure returns null” and avoids implementation-
defined native behavior. It remains an owner decision; DO013 must not silently
choose a non-null unique pointer.

## 7. Initialization and reading

Recommended contract:

- allocated storage is **uninitialized** native storage;
- the language does not implicitly zero it;
- writing before reading is the programmer's responsibility;
- reading uninitialized storage is unsupported behavior and is not detected by
  default;
- optional debug instrumentation may poison/fill storage, but must not become a
  correctness guarantee;
- pointer values inside allocated aggregates are not automatically initialized
  in DO013 because pointer fields remain deferred.

## 8. Native allocator integration

Recommended layering:

| Layer | Responsibility |
|---|---|
| Compiler | resolve `T`, size/alignment, checked count arithmetic, typed HIR |
| Generated C | call the ELib runtime entry point with checked arguments |
| ELib runtime | call native `malloc`/`realloc`/`free`; implement null/failure behavior |
| ELib E source | public bilingual API, documentation and validation |
| Native C library | actual allocator and platform behavior |

Use `malloc` for new storage (uninitialized), `realloc` for resizing, and `free`
for release. Do not use hidden `calloc` initialization unless the owner
explicitly approves zero-initialized allocation. Alignment is at least natural
element alignment; a future over-aligned API requires separate approval.

## 9. Failure and diagnostics

| Situation | Proposed behavior |
|---|---|
| count negative | compile-time error if constant; runtime diagnostic otherwise |
| count multiplication overflow | controlled runtime error (`E-R0013` proposed) |
| allocation failure | return null; caller compares with null |
| zero count | return null (owner decision) |
| free(null) | no-op |
| invalid/interior/repeated free | proposal below; not silently promised |
| reallocation failure | original allocation preserved; return null |

No hidden abort on ordinary allocation failure. Null is already implemented and
can cross function boundaries.

## 10. Release semantics

Recommended initial policy:

- `MemoryFree(ptr)` accepts a pointer returned by `MemoryAllocate`/
  `MemoryReallocate` or null;
- freeing null is a no-op;
- freeing an interior pointer is unsupported and may be diagnosed only by
  optional instrumentation;
- freeing automatic/static storage is unsupported;
- repeated free is unsupported unless optional instrumentation detects it;
- after release, all aliases are dangling; the compiler does not automatically
  null the variable or invalidate aliases;
- reallocation invalidates aliases to the old allocation on success;
- no automatic release at scope exit.

## 11. Optional debug allocation registry

A debug-only registry may record base pointer, size, alignment and live/freed
state. It can detect some double frees, interior frees and leaks at exit. It
must be:

- opt-in or debug-profile-only where approved;
- documented as partial;
- disabled in ordinary release unless the owner explicitly requires it;
- unable to guarantee detection for pointers escaping to C;
- careful about thread safety, metadata overhead and ABI boundaries.

DO013 must not make null safety or ordinary allocation correctness depend on
this registry.

## 12. Headers and module resolution

Implement `memoire.eh` / `memory.eh` as ordinary ELib modules. The compiler may
recognize typed allocation contracts, but must not hardcode the entire library
or register API names as keywords. Include resolution and header registration
must be completed as part of DO013; DO012 deliberately leaves them unresolved.

## 13. Ownership reconciliation

- Ordinary `Pointer<T>` carries no mandatory owner type.
- `MemoryFree` does not consume a static owner token.
- Copying a pointer does not transfer ownership.
- No move/clone/borrow syntax is introduced.
- Ownership remains a documented responsibility and an optional future
  abstraction, not a condition for using pointers.

## 14. Testing plan

- FR/EN typed allocation of every supported primitive and aggregate type;
- element-count, not byte-count, verification;
- checked multiplication and count-limit boundaries;
- allocation failure returning null;
- zero-size policy;
- null free no-op;
- reallocation success/failure, preservation and alias invalidation;
- invalid/interior/repeated free behavior as approved;
- header import and bilingual API parity;
- generated-C inspection for size/alignment arguments and no hidden casts;
- ASan/UBSan and leak-check runs where supported;
- tri-platform CI on Ubuntu, macOS and Windows.

## 15. Owner decisions required before implementation

1. Approve the narrow typed-library-call mechanism.
2. Choose zero-size allocation behavior.
3. Choose the maximum single-allocation and total-process limits.
4. Decide whether any allocation registry is required in debug/release.
5. Decide invalid/interior/repeated release behavior and whether it is
   diagnosed or documented as unsupported.
6. Decide whether `MemorySize`, copy/move/fill are part of DO013 or later.
7. Confirm pointer fields/default initialization remain outside DO013.

## 16. Completion gate

DO013 starts only after DO012 is independently reviewed and the owner
authorizes the next milestone. This document is a proposal, not an
implementation claim.
