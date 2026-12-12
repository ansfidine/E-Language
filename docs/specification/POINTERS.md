# E Language Pointers — v0.3 (DO012 null pointers)

**Status:** Approved syntax and intrinsic semantics (ADR-005); implemented
through DO012 for typed pointers, addressability, local-lifetime checks, null
equality and mandatory null-dereference guards. Pointer arithmetic, ordering,
casts, pointer fields and dynamic allocation remain pending.

Pointers are a **fundamental feature**. E simplifies pointer *syntax* without
removing the concept of memory addresses.

## 1. Vocabulary (approved)

| French | English | C equivalent |
|---|---|---|
| `Pointeur<T>` | `Pointer<T>` | `T *` |
| `PointeurAdresse(x)` | `PointerAddress(x)` | `&x` |
| `PointeurValeur(p)` | `PointerValue(p)` | `*p` |

Traditional C notation (`*`, `&`, `T*`) is **outside the approved initial
syntax**. It must not be implemented as an alternative spelling.

## 2. Reference program

French:

```c
@lang fr;

definir entier nombre = 100;

definir Pointeur<entier> ptr = PointeurAdresse(nombre);

PointeurValeur(ptr) = 200;

afficher nombre;
```

English:

```c
@lang en;

define integer number = 100;

define Pointer<integer> ptr = PointerAddress(number);

PointerValue(ptr) = 200;

display number;
```

Expected output:

```text
200
```

Equivalent C:

```c
int nombre = 100;
int *ptr = &nombre;

*ptr = 200;

printf("%d\n", nombre);
```

The example doubles as an aliasing test: reading `nombre` after writing through
the pointer must observe `200`.

## 3. Intrinsic semantics

### 3.1 `PointerAddress(x)` / `PointeurAdresse(x)`

- **Type:** `Pointer<T>` where `x` has type `T`.
- **Operand requirement:** `x` must be a **modifiable lvalue** (a storage
  location whose address can be taken). In the initial implementation this
  means a variable identifier; expanding to fields/elements is pending.
- **Effect:** yields the address of `x`; no copy is made.
- **Errors:** passing a literal or a temporary value is a type error.
- **C lowering:** `&x`.

### 3.2 `PointerValue(p)` / `PointeurValeur(p)`

- **Type:** `T` where `p` has type `Pointer<T>`.
- **Result kind:** an **lvalue** — it may be read and assigned to:

```c
PointeurValeur(ptr) = 20;   // write through the pointer
definir entier n = PointeurValeur(ptr);   // read through the pointer
```

- **Errors:** applying it to a non-pointer is a type error.
- **Null pointers:** a statically definite null dereference is rejected
  (`E-T0049`); every other dereference emits a mandatory runtime guard
  (`E-R0012`) in debug and release builds. The check runs before the native
  load/store and reports the source file/line.
- **C lowering:** an explicit `ec_null_check` guard followed by `*p`.

### 3.3 Builtin status

`PointeurAdresse` and `PointeurValeur` are **compiler intrinsics**, not user
functions:

- They are typed by the compiler, not by the standard library.
- User redefinition of these names is an error (intrinsics are reserved
  keywords; M04.2 type checking validates their use).
- They must not be lowered as ordinary function calls.

## 4. Type composition

- Pointers nest in the type grammar: `Pointeur<Pointeur<entier>>`.
- Parsing note: `Pointeur<...>` uses `<` and `>` in type position; the parser
  splits a `ShiftRight` (`>>`) token into two closing angles, implemented and
  tested in M03. Pointer arithmetic, comparisons, casts, void pointers and
  `const`/`fixe` pointers remain **PENDING** (`OQ-16`).
- Pointer arithmetic, pointer comparison, casting, `void` pointers and
  `const`/`fixe` pointers are **PENDING** (`OQ-16`, `OQ-07`). Do not implement
  them early.

## 4.1 Aggregate integration (M07)

- `Pointer<Struct>` is a normal typed pointer. `PointerAddress` accepts
  variables, parameters, structure fields and array elements, including nested
  lvalues (DO010/ADR-037). Address-of a temporary is rejected with `E-T0010`.
- `PointerValue(pointer).field` reads and writes a structure member through a
  pointer and participates in expression/assignment typing.
- Structures and arrays may be local values; pointer fields, arrays of pointers
  and array-to-pointer decay remain deferred because pointer default
  initialization is not approved. Null pointers themselves are implemented.
- A pointer to a local structure is still subject to the local-escape rules:
  returning it from the declaring function is rejected.
- Null equality/inequality (`==`, `!=`) with one typed pointer operand is
  implemented. Pointer ordering, pointer-to-pointer equality and all pointer
  arithmetic remain unsupported. Array indexing is checked separately and does
  not create a pointer.
- Simplified-loop counters are read-only; taking their address is rejected with
  `E-T0042` so the read-only contract cannot be bypassed (`ADR-035`).

## 4.1 Pointer fields (implemented)

Structures may declare typed pointer fields, including self and mutually
recursive references. Pointer fields require explicit null or compatible-pointer
initialization; implicit default construction is rejected. Field access,
assignment and addressability use the existing pointer syntax. Copies are
shallow. See ADR-048/049/050.

## 4.2 Heap-pointer indexing (implemented)

`pointer[index]` is a checked language operation for an exact live registered
allocation base. It is zero-based; base and index evaluate once in that order;
null, registry, canonical type/layout, negative-index, bounds and offset checks
run in debug and release. Indexed element addresses are interior pointers and do
not create allocations or registry entries. Unrestricted pointer arithmetic,
ordering, subtraction and decay remain deferred. See ADR-051.

## 4.3 Pointer arrays (implemented)

Fixed-size arrays of typed pointers are supported with explicit null/compatible
pointer initialization and shallow-copy semantics. Pointer arrays may be nested,
stored in structures, passed and returned under existing aggregate rules. See
ADR-052.

## 5. Memory management (implemented)

Dynamic memory is implemented in DO013 through the canonical `elib.memory`
module with typed element-count allocation `MemoireAllouer<T>(count)` /
`MemoryAllocate<T>(count)`, explicit `MemoireLiberer` / `MemoryFree` and typed
`MemoireReallouer<T>(pointer, count)` / `MemoryReallocate<T>(pointer, count)`.
These are ELib API names, not language keywords. The live-allocation registry is
active in debug and release; debug leaks are reported on stderr without changing
exit status. No garbage collector, reference counting or mandatory ownership
type is planned.

Implemented null protection:

- statically definite null dereference (`E-T0049`);
- dynamic null dereference (`E-R0012`, debug and release).

Implemented allocation diagnostics (DO013):

- double free and interior release (`E-R0013`),
- invalid reallocation (`E-R0014`),
- invalid allocation size (`E-R0015`),
- bounded debug leak reporting.

Still not guaranteed: uninitialized-pointer detection, use after free after
address reuse, pointer arithmetic/indexing, out-of-bounds native accesses beyond
fixed arrays, dangling pointers escaping the registry and pointers crossing the
C FFI boundary.

**Do not claim complete memory safety unless formally demonstrated.**

## 6. Implementation status

| Component | Status |
|---|---|
| Lexer: `Pointeur`, `PointeurAdresse`, `PointeurValeur` tokens | Implemented, parity-tested |
| Parser: typed pointer declarations and intrinsic calls | Implemented (M03) |
| Semantic analysis: pointer identifier resolution | Implemented (M04.1) |
| Semantic analysis: address-of/deref/pointer compatibility checks | Implemented (M04.2) |
| Code generation: `&` / `*` lowering | **Implemented** (M05) |
| Pointer-to-structure member access | **Implemented** (M07) |
| Pointer fields / arrays of pointers / aggregate address-of | Deferred (M07) |
| Direct local/parameter address return | Rejected (`E-T0010`) |
| Local-address aliases and nested-pointer aliases | Rejected (`E-T0010`, ADR-024) |
| Inner-scope address stored in outer-scope pointer | Rejected (`E-T0010`, ADR-024) |
| Caller-owned/parameter pointer returned | Allowed |
| Null declaration/assignment/equality, static rejection, runtime guard | Implemented (DO012) |
| Pointer arithmetic, ordering, casts, general pointer equality, dynamic allocation | Not implemented |
| Array element/field address-of, pointer arithmetic over aggregates | Deferred (M07) |
| Branch-sensitive/arbitrary indirect escape, general lifetime safety | Not proven; no safety claim |


## DO017 typed descriptor pointers

`Pointer<DynamicArray<T>>` / `Pointeur<TableauDynamique<T>>` is the restricted
mutable-reference form for collection operations. It may be a function
parameter or local pointer, but descriptors themselves cannot be passed or
returned by value. `PointerAddress(descriptor)` is permitted only for approved
mutable collection operations or initialization/passing of a descriptor
pointer. Persistent addresses of dynamic-array elements are rejected.
