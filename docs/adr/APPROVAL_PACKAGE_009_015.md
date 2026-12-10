# Approval Package — ADR-009 through ADR-015

**Status:** Prepared for owner decision (Development Order 004 §15).
This document summarizes the architect recommendations; the ADRs themselves are
authoritative.

## 1. Summary table

| ADR | Subject | Architect recommendation | Owner decision required |
|---|---|---|---|
| 009 | Lexical conventions | Approve as documented | Confirm UTF-8 behavior, diagnostics localization, case sensitivity, directive validation, recovery |
| 010 | Integer arithmetic | Fixed widths + **checked arithmetic by default**; explicit wrapping later | **Select overflow model (A/B/C)** |
| 011 | Floating point | IEEE-754 binary32/binary64; no fast-math | Confirm special values, division by zero, rounding |
| 012 | Strings | Immutable UTF-8 with explicit length | Approve ownership/lifetime/allocation/C-interop rules |
| 013 | Literal typing | Context-typed literals, deterministic defaults, range checks | Confirm default types and min-integer/unary-minus rule |
| 014 | Conversions | Value-preserving implicit only; explicit narrowing | **Choose conversion syntax** and approve behavior |
| 015 | Evaluation order | C17 precedence; left-to-right; short-circuit; explicit C lowering | Confirm order semantics |

## 2. ADR-009 — Lexical conventions

Recommendation: **approve**. Preserves UTF-8 handling, localized diagnostics,
stable codes, invalid-UTF-8 source errors, exit status 1, case sensitivity,
deterministic recovery, nested pointer parsing. Clarifies that a fallback
diagnostic locale never validates a missing/invalid directive and that
`afficher`/`display` vs `ecrire`/`write` are distinct keyword entries.

## 3. ADR-010 — Integer arithmetic (revision required)

Recommendation: fixed widths (i16/i32/i64/u8) and **checked arithmetic by
default** (Option A):

| Option | Behavior | Recommendation |
|---|---|---|
| A | Checked overflow: compile-time error for constants, runtime trap for dynamic values | **Recommended** |
| B | Defined two's-complement wrapping | Rejected as default (silent errors) |
| C | Checked default + explicit wrapping operations | Future option; needs vocabulary approval |

Required checks: addition/subtraction/multiplication overflow, division by
zero, `INT_MIN / -1`, unary negation overflow, remainder behavior, narrowing
conversions. Generated C must never rely on undefined signed overflow.

## 4. ADR-011 — Floating point

Recommended: IEEE-754 binary32 (`decimal`) and binary64 (`double`),
round-to-nearest-even, no fast-math. Proposed special-value behavior:
NaN/∞ representable; NaN unordered; signed zero distinct; division by zero
yields IEEE infinity/NaN (not a trap unless the owner chooses otherwise).
Owner approval required for trap-vs-IEEE choice.

## 5. ADR-012 — Strings

Recommended: immutable UTF-8 `{const char *data; size_t length;}`.

Open decisions that block implementation:

- Ownership and lifetime of runtime-allocated strings.
- Allocation/deallocation responsibility (no undocumented GC).
- Borrowed vs owned string APIs.
- Byte length vs character count (depends on OQ-18).
- C interoperability and NUL-terminated conversion.
- Embedded NUL semantics.
- Future mutable strings/builders.

## 6. ADR-013 — Literal typing

Recommended: context-typed literals; default integer type `entier` (i32) with
range error otherwise; default float type `double`; no suffixes initially.
Minimum signed values and unary negation require a compile-time folding rule.
Boundary tests are required before implementation.

## 7. ADR-014 — Conversions

Recommended policy: value-preserving implicit conversions only; narrowing and
float→integer require explicit syntax.

Proposed syntax (not approved, not registered):

```c
definir entier resultat = convertir<entier>(valeur);
```

```c
define integer result = convert<integer>(value);
```

Owner must choose between this form, C-style casts, a library conversion
function or another syntax. Conversion semantics (range errors, rounding,
pointer conversions) require approval.

## 8. ADR-015 — Evaluation order

Recommended: C17 operator precedence; left-to-right operand evaluation with
short-circuit `&&`/`||`; explicit preservation of EC semantics when lowering to
C (no reliance on C's unspecified function-argument order; temporaries where
needed). Owner confirmation requested.

## 9. Decisions requested

1. Approve ADR-009.
2. Select ADR-010 overflow model (A recommended).
3. Confirm ADR-011 special-value/division behavior.
4. Approve ADR-012 string rules or identify required changes.
5. Confirm ADR-013 defaults/boundary rule.
6. Choose ADR-014 conversion syntax.
7. Confirm ADR-015 evaluation semantics.

Until these decisions are recorded, M04.2 type checking and all arithmetic/code
generation remain gated.
