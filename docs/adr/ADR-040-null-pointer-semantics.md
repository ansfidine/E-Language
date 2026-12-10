# ADR-040: Null pointer semantics

- **Status:** **Proposed** — owner approval required; not implemented
- **Date:** 2026-12-12
- **Related:** ADR-005, ADR-024, ADR-039

## Proposed decision

- `nul`/`null` is contextually typed as any pointer type.
- It is not an integer zero, boolean false, or empty string.
- Pointer equality with null is allowed (`==`, `!=`); pointer ordering and
  pointer arithmetic remain unsupported.
- `PointerValue(null)` is rejected at compile time when statically known;
  non-constant null dereference should abort with a localized runtime
  diagnostic when checks are enabled.
- Pointer fields (once approved) default to null; local pointer declarations
  still require an initializer unless defaults are separately approved.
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

These examples are proposals, not implemented functionality.

## Open questions

- Null representation in generated C (`NULL` vs typed null constant).
- Whether pointer equality is allowed beyond null comparisons.
- Default pointer initialization in locals and pointer fields.
- Runtime check policy and its overhead.
- Interaction with FFI nullability.

## Consequences

Null enables safe allocation failure and optional pointers, but requires
explicit typing/comparison rules and runtime behavior before implementation.
