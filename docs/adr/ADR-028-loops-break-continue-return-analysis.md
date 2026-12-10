# ADR-028: Loop lowering, break/continue and definite-return analysis

- **Status:** **Approved and implemented** — Development Order 007 §14–§21
- **Date:** 2026-12-12
- **Related:** ADR-015, ADR-025, ADR-026

## Context

Structured loops must preserve evaluation order, checked arithmetic, lexical
scope, break/continue behavior and native C warnings-as-errors.

## Decision

- Loop conditions are lowered inside the loop and re-evaluated every iteration;
  they are never hoisted.
- `while` is lowered as `for (;;) { <condition>; if (!condition) break; {body} }`.
  Native `continue` reevaluates the condition.
- `for` lowers its initializer in a surrounding block. The body is a nested block.
  `continue` jumps to a label before the update; the update runs before the next
  condition. `break` skips the update.
- `do ... while` executes the body first; `continue` jumps to the condition
  label; `break` exits without re-evaluating the condition.
- A continue label is emitted only when the loop body contains a continue that
  targets that loop, avoiding unused-label warnings.
- Break/continue outside loops are semantic errors (`E-T0021`).
- Nested loops use a loop stack in codegen; break/continue target the nearest
  loop.
- Definite-return analysis is last-statement based:
  - `return` guarantees return;
  - an `if` guarantees return only when both branches do;
  - `do` guarantees return when its body does;
  - `while`/`for` may execute zero times and are conservatively non-guaranteeing;
  - loops are never assumed to terminate.
- Recursion is supported; native stack exhaustion is not protected against.

## Consequences

- Conditions containing calls, checked arithmetic or logical guards execute
  correctly on every iteration.
- A non-void function that can reach its end is rejected (`E-T0014`).
- The lowering avoids relying on unspecified C evaluation order.
