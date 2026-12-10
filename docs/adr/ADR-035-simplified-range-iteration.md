# ADR-035: Simplified range iteration (`boucle` / `loop`)

- **Status:** **Approved and implemented** — Development Order 009 §32
- **Date:** 2026-12-12
- **Owner confirmation:** recommended contract confirmed before implementation
- **Related:** ADR-001, ADR-010, ADR-025, ADR-028, ADR-029, ADR-034

## Context

E keeps the traditional C-style loops but needs a small, readable range
construct for common iteration. The feature must be native compiler syntax,
not an ELib function, macro or textual keyword replacement, and must not
compromise checked arithmetic at integer boundaries.

## Decision

### Syntax

```c
boucle (de 0 a 4) { afficher compter; }
boucle (definir entier i de 0 a 10 pas 2) { afficher i; }

loop (from 0 to 4) { display counter; }
loop (define integer i from 0 to 10 step 2) { display i; }
```

- `boucle`/`loop` is the only new globally reserved loop keyword.
- `de`/`from`, `a`/`to`, `pas`/`step` are contextual loop-header words and
  remain ordinary identifiers elsewhere. `a` explicitly remains usable as a
  variable.
- `compter`/`counter` is a contextual identifier for the implicit counter.
- The previous `boucle.compter`/`loop.counter` spelling is rejected.

### Semantics (owner-confirmed)

- Both endpoints are inclusive; the default step magnitude is one.
- Direction is derived automatically: ascending when start ≤ end, descending
  otherwise. Equal endpoints execute exactly once.
- Custom steps are strictly positive magnitudes. Zero/negative constants are
  compile-time errors (`E-T0040`); non-constant non-positive steps abort at
  runtime (`E-R0011`). Negative magnitudes do not reverse direction.
- Start, end and step are evaluated exactly once, in source order, before the
  body. Values are captured; later body side effects cannot change the range.
- The implicit counter is `integer`. Explicit counters support `byte`, `short`,
  `integer` and `long`; all range expressions are checked/coerced to the counter
  type (`E-T0038` for invalid counter types, `E-T0039` for a non-integer step).
- Counters are read-only: assignment is `E-T0041`, address-taking is `E-T0042`.
- The counter shares the body block scope: redeclaration is `E-S0001`, nested
  loops shadow correctly, outer bindings are restored, and no implicit counter
  survives the loop.
- `break` exits the nearest loop; `continue` jumps to the advancement step;
  `return` returns from the enclosing function.
- Floating-point ranges are not implemented.

### Native lowering and overflow safety

The loop lowers to a scoped `for (;;)` with:

- captured start/end/step temporaries and a boolean direction;
- a runtime step check (`ec_check_step_*`, `E-R0011`);
- a condition `ascending ? counter > end : counter < end`;
- a continue label placed **before** advancement;
- an overflow-free advance:
  `if (!ec_step_fits_*(counter,end,step,ascending)) break;`
  then add/subtract the step.

`ec_step_fits_*` compares the positive step against the unsigned distance
between the current value and the endpoint before any arithmetic. A loop ending
at `INT_MAX`/`INT_MIN`, or a custom step that would cross the endpoint, stops
without an overflowing increment. Checked arithmetic for range expressions is
unchanged.

### Analysis integration

- Parser/AST: contextual header recognition, explicit counter declaration,
  canonical AST (`range-loop`) and bilingual parity.
- Semantic/HIR: typed `HirSimplifiedLoop`, scoped `LoopCounter` symbol,
  read-only checks, step checks.
- Control flow: conservative normal completion; returns propagate.
- Pointer provenance: fixed-point body/continue/break analysis like a
  do-while loop.
- Codegen: scoped C17 lowering, source mapping, continue label and runtime
  helpers.

## Consequences

Simplified loops are deterministic, overflow-safe and bilingual, while
traditional loops remain fully supported. The contextual design avoids
reserving common identifiers (`a`, `from`, `to`, `step`) globally.
