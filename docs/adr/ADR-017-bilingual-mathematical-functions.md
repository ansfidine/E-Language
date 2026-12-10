# ADR-017: Bilingual mathematical functions and arithmetic operators

- **Status:** **Approved naming and dual-syntax decision**; implementation
  semantics remain **Proposed** (pending owner approval)
- **Date:** 2026-12-10
- **Authority:** Development Order 003 §7 and §12
- **Supersedes:** The earlier verb-based naming proposal (`additionner`,
  `soustraire`, `multiplier`, `diviser`, `add`, `subtract`, `multiply`,
  `divide`)

## Context

The language needs a clear, teachable naming convention for arithmetic and must
keep the traditional operators. The owner approved mathematical **nouns** for
named operations and requires both named functions and operators.

## Decision (approved)

| Operation | French | English | Traditional operator |
|---|---|---|---|
| Addition | `addition(a, b)` | `addition(a, b)` | `+` |
| Subtraction | `soustraction(a, b)` | `subtraction(a, b)` | `-` |
| Multiplication | `multiplication(a, b)` | `multiplication(a, b)` | `*` |
| Division | `division(a, b)` | `division(a, b)` | `/` |
| Remainder | `modulo(a, b)` | `modulo(a, b)` | `%` |

- The names are **functions or compiler-recognized intrinsics, not reserved
  keywords**. They are not added to the keyword registry.
- The superseded verb names must **not** be registered as aliases.
- Both syntaxes are approved language surface:

```c
definir entier a = division(10, 5);
definir entier b = 10 / 5;
```

```c
define integer a = division(10, 5);
define integer b = 10 / 5;
```

- They must eventually have **equivalent arithmetic semantics**, including type
  checking, conversions, evaluation order and error behavior.
- There must be **one arithmetic engine**, not separate implementations for
  operators and named functions.

## Implementation architecture (proposed)

Two candidate strategies were compared:

| Approach | Advantages | Risks |
|---|---|---|
| **A. ELib standard-library functions** | Ordinary functions; no compiler magic; simple namespace story; C backend can emit calls | Must be declared/imported; constant evaluation needs special knowledge; overload/type resolution must match operators |
| **B. Compiler-recognized intrinsics** | Available without imports; can share the operator lowering and constant folding directly; precise diagnostics | Hidden language surface; must be documented as builtins; namespace/shadowing rules needed; user redefinition policy required |

**Recommendation:** implement the five names as **compiler-recognized builtins
resolved in the semantic stage**, exposed through the same operation set used by
the operators, and later documented/declared by ELib for tooling. The choice
does not change the approved surface; it changes where resolution occurs.

Open design points before implementation:

- Type checking and numeric overloads (integer/float families, promotions per
  ADR-013/014).
- Name resolution and collisions with user-defined functions (shadowing or
  reserved builtins).
- Constant evaluation and division-by-zero diagnostics.
- Integer overflow policy (ADR-010) and floating-point behaviour (ADR-011).
- Operand evaluation order (ADR-015).
- C code generation strategy and avoidance of duplicate arithmetic engines.
- Division semantics: integer division truncation direction, `modulo` sign
  behaviour, and division by zero handling.
- Incorrect argument count and invalid operand types must produce localized
  diagnostics.

## Consequences

- No keyword registry changes are required; the registry remains at 38 entries.
- Arithmetic is **not** implemented yet. The arithmetic reference programs are
  stored under `examples/reference/` and are explicitly not parser-supported.
- The parser continues to reject binary operators (`E-P0106`) and ordinary
  function calls until the expression/arithmetic milestones are approved.
- Tests for named-vs-operator equivalence, negative operands, boundaries,
  division by zero, modulo semantics, invalid types, wrong arity, evaluation
  order and overflow are required when implemented.

## Approval required

Approve the implementation architecture (ELib function vs compiler intrinsic),
overload/name-resolution rules, division/modulo semantics and error behavior
before arithmetic implementation begins. The naming and dual-syntax decision is
already approved.
