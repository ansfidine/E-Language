# ADR-029: Structured control-flow state analysis

- **Status:** **Approved and implemented** — Development Order 008 §2–§5
- **Date:** 2026-12-12
- **Related:** ADR-015, ADR-024, ADR-025, ADR-028

## Context

M06 used last-statement return checks and loop provenance merging that did not
model continue/break states or fixed-point loop-carried pointer state. DO008
requires one structured control-flow model shared by semantic validation and the
C backend.

## Decision

A conservative outcome model (`ec-semantic::flow`) records:

- `normal` — can reach the next statement;
- `returns`;
- `breaks`;
- `continues`;
- `diverges`.

Sequential statements compose only while `normal` holds. `if` merges branch
outcomes; `while`/`for` account for zero iterations/break; `do` accounts for its
first execution and break/continue. A non-void function guarantees return only
when the body cannot complete normally and can return without escaping through
break/continue.

Unreachable statements remain parsed, typed and present in HIR, but:

- semantic analysis emits warning `E-S0007`;
- code generation skips their C emission;
- pointer-state propagation stops at non-completing statements.

Pointer provenance uses the same outcomes:

- conditional branches capture incoming state, analyze independently, restore
  before the alternative and merge only reachable normal states;
- `if` without `else` merges with the incoming state;
- loops compute a bounded fixed point over condition/body/update/continue/break
  states (32-iteration cap; non-convergence becomes `MayLocal`);
- `for` follows initializer → condition → body → update; `do` follows
  body → condition;
- branches that only return/break/continue do not reach the merge point.

## Consequences

- `choosePointer(condition, external)` with one local-address branch is rejected
  on return (`E-T0010`).
- Both-branch caller pointers remain valid.
- Loop-carried aliases and continue states are conservatively tracked.
- Unreachable source is validated but not emitted; native compilers do not see
  unreachable C statements.
- This is a conservative may-analysis, not a proof of termination or complete
  alias safety.
