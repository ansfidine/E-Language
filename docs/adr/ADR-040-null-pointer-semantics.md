# ADR-040: Null pointer semantics

- **Status:** **Approved and implemented (DO012)** — pointer defaults remain pending
- **Date:** 2026-12-12
- **Related:** ADR-005, ADR-024, ADR-039

## Decision

- `nul`/`null` is contextually typed as any pointer type.
- It is not an integer zero, boolean false, or empty string.
- Pointer equality with null is allowed (`==`, `!=`); pointer ordering and
  pointer arithmetic remain unsupported.
- `PointerValue(null)` is rejected at compile time when statically known.
- Every other dereference carries a mandatory runtime null check in debug and
  release builds (`E-R0012`), with file/line and localized wording.
- Null lowers to standard C17 `NULL`.
- Pointer fields and local implicit defaults remain **pending**; this ADR does
  not approve silent default initialization.
- DO013 allocation returns an uncertain pointer that may be null; callers must
  check it before dereference, and the mandatory runtime guard remains in
  generated C.
- Null may cross function boundaries; callees must check before dereference.
- No implicit conversion from integers/strings to pointers.

### French

```c
definir Pointeur<entier> ptr = nul;

si (ptr == nul) {
    afficher "Pointeur vide";
}
```

### English

```c
define Pointer<integer> ptr = null;

if (ptr == null) {
    display "Null pointer";
}
```

### Traditional C17 equivalent (pedagogical)

```c
int *ptr = NULL;

if (ptr == NULL) {
    printf("Null pointer\n");
}
```

These examples are implemented. French `nul` and English `null` are the same
canonical token; `Null`, `NUL` and `Nul` are ordinary identifiers.

## Resolved decisions

- Generated representation: `NULL` (no integer-to-pointer conversion).
- Equality: `==` and `!=` only, with one typed pointer operand.
- Runtime checks: mandatory in debug and release; no check elimination in DO012.
- Static rejections: definite null and null-to-null/ordering comparisons.

## Open questions

- Default pointer initialization in locals and pointer fields.
- Pointer equality between two non-null pointers.
- Interaction with FFI nullability.

## Consequences

Null enables allocation-failure handling and optional pointers. The approved
typing, comparison and mandatory runtime-check rules are implemented; pointer
defaults and general pointer equality remain open.
