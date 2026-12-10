# ADR-027: Boolean logical operators and short-circuit evaluation

- **Status:** **Approved and implemented** — Development Order 007 §13
- **Date:** 2026-12-12
- **Related:** ADR-015, ADR-026

## Context

DO007 approves textual logical operators and their symbolic equivalents while
preserving deterministic evaluation.

## Decision

| French | English | Symbol |
|---|---|---|
| `et` | `and` | `&&` |
| `ou` | `or` | `\|\|` |
| `non` | `not` | `!` |

- Operands must be `boolean`; invalid operands report `E-T0023`.
- Named and symbolic forms produce the same token kind and canonical AST.
- Precedence from highest to lowest: unary `non`/`!`, comparisons, equality,
  `et`/`&&`, `ou`/`||`. Arithmetic precedence is unchanged.
- Evaluation is left-to-right and short-circuiting:
  - `false && rhs` does not evaluate `rhs`;
  - `true || rhs` does not evaluate `rhs`.
- The right operand is evaluated exactly once when required.
- Code generation must not eagerly materialize both operands. It emits a guarded
  block around the right operand.
- The result is `boolean`; `non`/`!` yields `boolean`.

## Consequences

- Logical expressions can guard checked runtime operations and function calls.
- Skipped operands produce no display, side effect or runtime error.
- Debug and release builds share the same lowering.
