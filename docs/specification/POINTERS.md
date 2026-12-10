# E Language Pointers — v0.2 (M07 aggregate integration)

**Status:** Approved syntax and intrinsic semantics (ADR-005). Implementation
is scheduled after the initial compiler milestone; full pointer support may be
implemented after the first end-to-end compiler milestone per the Master
Specification §6.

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
- **Null pointers:** dereferencing `nul` is undefined behavior; the compiler
  should emit an educational diagnostic where it can be detected statically
  (planned).
- **C lowering:** `*p`.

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
  and array-to-pointer decay are deferred because null-pointer initialization is
  not defined.
- A pointer to a local structure is still subject to the local-escape rules:
  returning it from the declaring function is rejected.
- Pointer arithmetic, pointer comparisons, casts and null pointers remain
  unsupported. Array indexing is checked separately and does not create a
  pointer.
- Simplified-loop counters are read-only; taking their address is rejected with
  `E-T0042` so the read-only contract cannot be bypassed (`ADR-035`).

## 5. Memory management (future)

Manual memory management arrives in Phase 4 (Master Specification §10) with
proposed intrinsics such as `MemoireAllouer` / `MemoryAllocate`. That vocabulary
is **proposed**, not approved (`OQ-22`). No garbage collector is planned.

Educational diagnostics planned for Phase 4:

- null dereference (where statically detectable),
- uninitialized pointers,
- double free, use after free,
- memory leaks (tooling-assisted),
- invalid pointer arithmetic,
- out-of-bounds access (tooling-assisted),
- dangling pointers.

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
| Pointer arithmetic, comparisons, casts, null pointers, dynamic allocation | Not approved/implemented |
| Array element/field address-of, pointer arithmetic over aggregates | Deferred (M07) |
| Branch-sensitive/arbitrary indirect escape, general lifetime safety | Not proven; no safety claim |
