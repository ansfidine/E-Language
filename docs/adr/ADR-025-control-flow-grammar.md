# ADR-025: Control-flow grammar and statement model

- **Status:** **Approved and implemented** — Development Order 007 §9–§18
- **Date:** 2026-12-12
- **Related:** ADR-015, ADR-020

## Context

The lexer already reserved `si/sinon`, `tantque`, `pour`, `faire`,
`arreter`, `suivant`, but the parser rejected all control flow. DO007 approves
the first complete structured control-flow subset.

## Decision

- Conditions are parenthesized expressions and must have type `boolean`.
- Curly braces are mandatory for every branch and loop body.
- `si`/`if` supports optional `sinon`/`else`; `sinon si` / `else if` is a
  recursive else-if chain.
- `tantque`/`while`, `pour`/`for` and `faire`/`do ... tantque`/`while` are
  supported.
- `arreter`/`break` and `suivant`/`continue` target the nearest enclosing loop.
- `switch`/`case`/`default` remain deferred.
- French and English use one AST, one token universe and one semantic model.
- Branch and loop bodies introduce lexical scopes. A `for` header has its own
  scope covering initializer, condition, update and body.
- A `for` initializer may be a declaration or assignment. Condition, update and
  initializer may be omitted: `for (;;)` is an infinite loop.
- `do ... while (condition);` requires the trailing semicolon and executes the
  body at least once.
- There are no increment/decrement operators or compound assignments yet.

## Consequences

- Canonical AST rendering and bilingual parity include control-flow nodes.
- Conditions cannot use C numeric truthiness.
- Break/continue outside loops are rejected (`E-T0021`).
- Control-flow statements are part of HIR and are lowered structurally, never
  by source-text replacement.
