# ADR-015: Evaluation order and operator precedence

- **Status:** **Approved** — C17 precedence and deterministic evaluation order
  (Development Order 005)
- **Date:** 2026-12-10
- **Authority:** Development Order 002, §7
- **Supersedes:** —

## Context

C leaves operand evaluation order unspecified and carries a large precedence
table with historical quirks. E needs a documented, teachable rule before
expression parsing (M03) and type checking (M04) are implemented.

## Decision (proposed)

### Precedence — C17-compatible

From highest to lowest:

| Level | Operators | Associativity |
|---|---|---|
| 1 | postfix `()` `[]` `.` | left |
| 2 | unary `+ - ! ~ & *` (approved subset: intrinsic forms) | right |
| 3 | `* / %` | left |
| 4 | `+ -` | left |
| 5 | `<< >>` | left |
| 6 | `< <= > >=` | left |
| 7 | `== !=` | left |
| 8 | `&` | left |
| 9 | `^` | left |
| 10 | `\|` | left |
| 11 | `&&` | left |
| 12 | `\|\|` | left |
| 13 | `?:` (not approved for v1) | right |
| 14 | `=` (assignment) | right |

Operator **symbols** are already tokenized. Which operators are implemented is
a separate milestone decision; this ADR freezes the table used by the parser
once expressions are approved.

### Evaluation order — deterministic

- Operands and arguments are evaluated **left to right**.
- `&&` and `||` short-circuit left to right.
- Assignment evaluates the value expression before the store, once.
- Pointer intrinsics (`PointerAddress`, `PointerValue`) evaluate their operand
  left to right like any other expression.
- Function argument evaluation is left to right (unlike C's unspecified order).

This is a deliberate, documented divergence from C where C is unspecified. It
makes programs reproducible and teaching examples predictable.

### Parentheses

Parenthesized expressions override precedence and preserve an explicit AST node
for diagnostics and canonical printing.

## Lowering requirement (implementation clarification)

Generated C must preserve EC's left-to-right evaluation semantics explicitly:

- C does **not** specify the evaluation order of function arguments. Generated C
  must not rely on argument evaluation order to reproduce EC behaviour; use
  temporaries or sequenced statements where operand side effects are possible.
- `&&` and `||` map to C short-circuit operators and preserve left-to-right
  short-circuiting.
- Assignment evaluates the value expression once before the store; the lowering
  must not duplicate side effects.
- Pointer intrinsics and future arithmetic calls evaluate operands left to
  right like any other expression.
- The parser and type checker must not introduce implicit reordering. Any
  optimisation that reorders side effects is forbidden until proven
  semantics-preserving under this ADR.

## Consequences

- The parser can be implemented deterministically with recursive descent and a
  precedence-climbing loop.
- The E-to-C teaching material must explain where E is **stricter** than C
  (evaluation order, defined overflow) and why.
- Any future operator must be inserted into this table via a new ADR.

## Trade-offs and alternatives

| Alternative | Trade-off |
|---|---|
| Follow C evaluation order (unspecified) | Maximum C fidelity, but non-reproducible examples |
| Right-to-left evaluation | No benefit; confuses readers of `f(a(), b())` |
| Different precedence (e.g. Python-like) | Breaks the C-transition mission |

## Implementation status

The precedence table and deterministic left-to-right evaluation rule are
approved. M04.2 implemented arithmetic precedence/unary parsing and type
checking; M05 implemented explicit C lowering with sequencing. M06/DO007 adds
relational, equality, logical-AND and logical-OR precedence, unary logical
negation, and guarded short-circuit lowering. Bitwise/shift/conditional
operators remain deferred and are rejected by the parser.
