# Integration Plan — Development Order 009

- **Base:** M07 `931157f` on `feature/m07-aggregates`
- **Branch:** `feature/do009-case-keywords`
- **Status:** Phases A–E implemented locally; CI/owner review pending
- **Release discipline:** no merge, force-push, tag or publication

## Phase A — mandatory compiler corrections

| Requirement | Implementation | Evidence |
|---|---|---|
| Case-sensitive vocabulary | exact registry lookup; no normalization | lexer/parser/semantic/native tests |
| Useful capitalization diagnostics | `E-P0112` localized suggestions; `E-T0028` type suggestion | parser/semantic/CLI native tests |
| Keyword-like identifiers remain legal | identifier-position tests (`Define`, `Display`, `a`, `from`, `step`) | parser/semantic/native tests |
| Preserve pointer capitalization | exact `Pointeur`/`Pointer` tokens | lexer/parser tests |
| Centralized registry | single classified `REGISTRY` table | `keywords.rs`, `KEYWORDS.md` |

## Phase B — approved M08 aggregate semantics

The owner confirmed that the DO008 M07 aggregate slice (fixed arrays,
structures, nested aggregates, checked bounds, positional/default
initialization) satisfies Phase B. No additional aggregate semantics were
introduced.

## Phase C — registry audit

`docs/specification/KEYWORDS.md` now documents all eight required classes with
French/English spelling, identity, capitalization, classification, scope,
status, milestone and identifier conflicts. `boucle`/`loop` are the only new
globally reserved loop keywords; `de`/`from`, `a`/`to`, `pas`/`step` and
`compter`/`counter` remain contextual.

## Phase D — loop contract

Owner confirmed the recommended contract before implementation:

- inclusive endpoints, default step 1;
- positive step magnitude, automatic direction;
- zero/negative rejects; runtime `E-R0011` for dynamic non-positive steps;
- exactly-once source-order range evaluation;
- integer counters (explicit: all four integer types);
- read-only/lexically scoped counters;
- overflow-safe boundary termination;
- break/continue/return integration;
- no floating-point ranges.

## Phase E — implementation

| Requirement | Implementation |
|---|---|
| Lexer/contextual recognition | `TokenKind::Loop`; contextual header words stay identifiers |
| Parser/canonical AST | `SimplifiedLoopStmt`; `(range-loop ...)` canonical form |
| Semantic/type/scopes | `HirSimplifiedLoop`, `LoopCounter`, range/step checks |
| Control-flow/provenance | conservative flow + fixed-point pointer exits |
| Native C17/source mapping | checked scoped `for (;;)`, `ec_check_step_*`, `ec_step_fits_*`, continue label |
| Diagnostics | `E-P0112`, `E-T0038`…`E-T0042`, `E-R0011` |
| Examples | bilingual simplified-loop and student-management references |
| Regression | traditional loops, 337 M07 tests preserved and extended |

## Explicit deferrals

- floating-point ranges;
- negative step as a descending direction (rejected);
- pointer/aggregate counters;
- source translation;
- previously deferred M07 aggregate/pointer policies.

## Release discipline

DO009 remains on a separate branch from the M06 release candidate and M07.
No merge, tag or publication is authorized by this implementation.
