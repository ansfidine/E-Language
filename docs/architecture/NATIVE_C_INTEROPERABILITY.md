# Native C Interoperability — DO018 Architecture Proposal

**Status:** Proposed design only. DO018 does not implement external declarations,
native linking, dynamic loading, pointer casts or foreign callbacks. All syntax
below is unimplemented and requires owner approval.

## 1. Objective

Allow E programs to call deliberate C boundaries without abandoning bilingual
typing or the memory-safety model. Keep one C17 translation unit for E code;
external libraries are linked as normal native dependencies, not by rewriting
E semantic types into strings.

## 2. Boundary model

Every foreign entity must declare:

- E-visible name and bilingual spelling;
- native symbol/header association;
- exact ABI signature;
- ownership/lifetime classification;
- side effects and error convention;
- allowed platform/library linkage.

Four resource classes are distinguished:

1. E-owned registered allocation.
2. Borrowed native memory valid for a declared call/lifetime.
3. C-owned memory with an explicit release callback.
4. Native opaque handles that never become ordinary E pointers.

Unknown external effects are conservative: a foreign call may mutate borrowed
storage and may release/reallocate native resources. It never silently becomes a
registered E allocation.

## 3. Primitive compatibility

| E Language | Native C representation | Notes |
|---|---|---|
| `octet`/`byte` | `uint8_t` | exact |
| `court`/`short` | `int16_t` | exact |
| `entier`/`integer` | `int32_t` | exact |
| `long` | `int64_t` | exact |
| `decimal` | `float` | IEEE binary32 |
| `double` | `double` | IEEE binary64 |
| `booleen`/`boolean` | `bool` | representation asserted |
| `caractere`/`character` | `uint32_t` | Unicode scalar; not `char` |
| `texte`/`string` | E `{const char*, size_t}` | not NUL-terminated by contract |
| `Pointeur<T>`/`Pointer<T>` | typed native pointer | only at approved boundary |
| `DynamicArray<T>` | internal descriptor | **not a public C ABI** |
| nominal structure | `extern`-compatible layout | opt-in layout audit required |

C `char*` is not automatically an E string. Conversion requires an explicit
borrowing or copy operation with length/NUL policy.

## 4. Proposed declaration direction (unimplemented)

Possible bilingual forms:

```c
@lang fr;
externe fonction entier abs(entier valeur) depuis "stdlib.h";
```

```c
@lang en;
external function integer abs(integer value) from "stdlib.h";
```

Alternative metadata-only declarations attached to an ELib module are also
possible. Do not approve syntax until ownership, effects and linker policy are
settled.

## 5. Calling conventions and linkage

- Default platform C ABI for the supported x86_64/arm64 targets.
- Static libraries first; shared-library loading deferred.
- Explicit link names and search paths in an approved build manifest, not
  inferred from arbitrary source text.
- No implicit system-wide search. No network resolution.
- Windows/MSVC, macOS/clang and Linux/GCC/Clang must be tested before any
  implementation claim.
- C variadic calls and callbacks are deferred.

## 6. Ownership and memory registry

- Do not auto-register arbitrary external pointers.
- Checked heap indexing continues to require exact E registry identity.
- Borrowed pointers carry a declared lifetime scope and may not be stored/returned
  beyond it.
- C-owned memory requires an explicit release callback and a handle type; calling
  `MemoryFree` on foreign memory is invalid.
- E-owned memory passed to C is borrowed unless ownership transfer is explicitly
  declared. A foreign call must not free it unless that exact transfer contract
  is approved.
- Native reallocation invalidates borrowed pointers under C17 rules.

## 7. Effects and errors

External declarations must state conservative effects:

- reads/writes borrowed memory;
- allocates/releases native resources;
- may retain pointers;
- thread/reentrancy restrictions;
- error convention (`errno`, return code, out-parameter, handle).

No exceptions or general `Result<T>` are introduced. A future error model can
use explicit native error codes plus E diagnostics.

## 8. Security model

- Validate arity/types/ABI at compile time; never rely solely on metadata text.
- Forbid implicit pointer casts and array decay.
- Validate string length and NUL policy at the boundary.
- Foreign callbacks require non-capturing function pointers or explicit context
  ownership; deferred.
- Native pointers cannot become E allocation bases by casting.
- Dynamic library loading and arbitrary symbol lookup are security-sensitive and
  deferred.

## 9. Initial recommended subset

If approved later:

1. Static primitive-only function calls with scalar arguments/results.
2. Borrowed `Pointer<T>` to primitive or approved layout-audited structures.
3. Explicit C string borrow/copy operations.
4. Error-code returns and out-parameters.
5. No callbacks, variadics, shared-library loading or ownership transfer.

## 10. Deferred

General FFI, native callbacks, variadics, arbitrary linking, dynamic loading,
native pointer casts, external allocation adoption, external object compilation,
package distribution and native debugger integration remain deferred.

## 11. Decisions requiring owner approval

Syntax, linkage manifest, type matrix details, string conversion, borrowed
lifetime syntax, ownership-transfer syntax, external effects, error conventions,
callback policy, platform matrix and security review.
