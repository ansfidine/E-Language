# ADR-004: Variable declaration grammar

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §7.1
- **Supersedes:** Earlier exploratory declaration syntaxes (colon form, angle
  form) — explicitly rejected.

## Context

Several declaration forms were explored in design discussions. The language
needs exactly one grammar to keep parsing, error recovery and teaching material
unambiguous.

## Decision

```text
declaration = DEFINE type identifier "=" expression ";" ;
```

French: `definir entier age = 19;`
English: `define integer age = 19;`

Mandatory rules:

- Type before variable name.
- Initialization and assignment use `=`.
- Equality comparison uses `==`.
- Statements end with `;`.
- Blocks use `{ }`.

The following forms are rejected and **must not** be implemented:

```text
definir age : 19;
definir age<entier> = 19;
definir age:entier = 19;
```

Whether declarations may omit the initializer is an open question (`OQ-26`) and
must not be implemented before approval.

## Consequences

- The type-first style mirrors C's `int x = 1;` and eases the E-to-C transition.
- The colon form cannot be reintroduced without superseding this ADR.
- `=` vs `==` confusion is a deliberate teaching point with dedicated
  diagnostics planned (M04).
- Constant declarations (`fixe`/`const`) need a separate approved grammar
  (`OQ-07`).

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| `definir age : 19;` (colon + inferred type) | Weak typing contradicts the static typing mission |
| `definir age<entier> = 19;` | Confusing with pointer generics; unusual reading order |
| `definir age:entier = 19;` | Colon syntax conflicts with future labels/struct fields |
