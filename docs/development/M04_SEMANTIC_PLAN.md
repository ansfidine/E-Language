# M04 — Semantic Analysis Implementation Plan

**Status:** Planned — preparation document for Development Order 003 §17.
**No semantic-analysis code is implemented yet.** M04 remains gated by the
unresolved decisions listed in §8.

## 1. Goal

Add real semantic analysis to the E Language front end:

- symbol tables and lexical scopes,
- identifier resolution,
- duplicate-declaration detection,
- function signatures and entry-point validation,
- type checking of declarations, assignments, returns, display expressions and
  pointers,
- localized semantic diagnostics (`E-S`/`E-T`),
- a typed AST or intermediate representation ready for M05 code generation.

The front end must reject semantically invalid programs; it must never defer
invalid code to C generation.

## 2. Non-goals

M04 must **not** implement:

- C code generation (M05),
- file I/O (`ecrire`/`write`, OQ-27),
- arithmetic semantics before ADR-010/013/014/015/017 are approved,
- strings with unresolved ownership/lifetime rules (OQ-01/ADR-012),
- control flow, structures, constants or read statements whose grammar is not
  approved (OQ-07/08/14/15),
- OOP, packages, IDE or standard library.

## 3. Pipeline position

```text
source → lexer → parser/AST → [M04] semantic analysis + type checking
                              → typed representation → [M05] C17 codegen
```

Input: `ec_ast::Program` plus source spans and the parser's language mode.
Output: a semantically validated, typed representation and localized
diagnostics. The existing parser/AST API remains the single source of structure.

## 4. Proposed crates

```text
compiler/
├── semantic/   # scopes, symbols, resolution, validation   (new, M04)
└── types/      # type representation, type checker         (new, M04)
```

Design constraints:

- No dependency cycles: `types` may depend on `ast`/`diagnostics`; `semantic`
  depends on both.
- One semantic engine for both language modes; localization uses the existing
  message-catalog architecture.
- No `unsafe`, std-only dependencies unless a new ADR approves otherwise.

## 5. Typed representation

Two options must be compared before implementation:

### Option A — Side tables over the existing AST

- Keep `ec_ast::Program` unchanged.
- Semantic results stored in maps keyed by node identity or span.
- Simpler migration; AST remains the canonical parser output.
- Risk: fragile node identity if ASTs are cloned or rewritten.

### Option B — Typed AST / HIR

- Lower the parser AST into a typed intermediate representation (fresh IDs,
  resolved symbols, explicit types).
- Cleaner for M05 and future optimisations; more code.
- Recommendation: **lowering into a typed HIR** in M04, while keeping the parser
  AST immutable. The canonical AST parity tests remain valid for the parser
  stage; the semantic stage adds its own parity tests.

Either option must preserve source spans and expose stable identifiers for
diagnostics and M05.

## 6. Work packages

### M04.1 — Symbols and scopes

- Symbol table with lexical scopes (program, function, block).
- Declarations: variables, parameters, functions, entry point.
- Identifier resolution: locals → parameters → globals → builtins.
- Duplicate declaration detection in the same scope.
- Entry-point validation: `principal`/`main` must exist exactly once; no
  conflicting ordinary function with the same canonical name; parameter forms
  per LANGUAGE_SPEC §6 (untyped form still pending OQ-06).
- Function signatures: names, parameter types, array parameters, return types.
- Top-level declaration policy per OQ-12 (parser currently rejects).

### M04.2 — Type checking

- Type representation mirroring `ec_ast::TypeKind`, including nested pointers.
- Variable declaration: initializer type assignability.
- Assignment: target assignability and type compatibility.
- Return statements: match the declared return type; void functions return no
  value; non-void functions must return a value on reachable paths.
- Display statements: expression must be displayable (initial policy: integer,
  string; more types when approved).
- Pointer rules (ADR-005): `PointerAddress` requires a modifiable lvalue;
  `PointerValue` yields a typed lvalue; null typing per OQ-17.
- Literal range checking and literal typing (ADR-013).
- Conversions per ADR-014; conversion syntax is **not approved**, so no cast
  implementation.
- Arithmetic type resolution only after ADR-017/ADR-010/011/013/014/015 are
  approved; operators remain rejected by the parser until then.

### M04.3 — Diagnostics

- New stable namespaces: `E-S` (symbol/scope) and `E-T` (types).
- Localized FR/EN messages and notes, identical codes/spans/exit behavior.
- Suggested fixes where safe (e.g., closest declaration name).
- No semantic diagnostic may be emitted for a feature that is explicitly
  unsupported by the parser; the parser diagnostic remains authoritative.

### M04.4 — Integration

- `ec check` runs lexer → parser → semantics; exit 1 on any error.
- Distinct CLI wording once semantics exists ("no lexical, syntax or semantic
  errors").
- `ec build` remains out of scope until M05.

## 7. Testing strategy

Required for every semantic rule:

| Test type | French | English |
|---|---|---|
| Positive: accepted program | required | required |
| Negative: expected `E-S`/`E-T` code and span | required | required |
| Parity: equivalent programs produce equivalent semantic results/diagnostics | compared | compared |

Additional suites:

- scope shadowing and duplicate declarations,
- undefined identifiers,
- function/entry-point signature errors,
- return-path validation,
- assignment and conversion errors,
- pointer lvalue/type errors,
- display expression validation,
- literal boundaries (ADR-013),
- nested pointer types,
- semantic parity fixtures (FR/EN AST → semantic result),
- regression suite reuse from lexer/parser.

## 8. Dependencies on unresolved decisions

| Decision | Blocks |
|---|---|
| ADR-009 approval | Stable lexical/diagnostic baseline (mostly satisfied) |
| ADR-010 overflow model (checked vs wrapping vs explicit) | Integer constant folding and arithmetic checks |
| ADR-011 special values/division by zero | Float type checking/constant folding |
| ADR-012 string ownership/lifetime | String assignment, display, C interop |
| ADR-013 literal defaults/boundaries | Literal typing and boundary diagnostics |
| ADR-014 conversion policy/syntax | Assignment compatibility and explicit conversions |
| ADR-015 precedence/evaluation order | Expression typing and evaluation semantics |
| ADR-017 arithmetic architecture | Named math resolution and operator equivalence |
| OQ-01/OQ-02/OQ-09/OQ-17/OQ-18 | Types, strings, null, characters |
| OQ-27 file writing | `ecrire`/`write` semantics (remains `E-P0109`) |
| OQ-28 arithmetic implementation | Builtins vs ELib, overloads, errors |

M04.1 (scopes/symbols/resolution) can begin once M03.1 is approved, because it
does not depend on numeric/string semantics. M04.2 type checking must wait for
the type/arithmetic decisions it exercises.

## 9. Risks

- Over-implementing disputed semantics (forbidden by governance).
- Diverging FR/EN diagnostic behavior; mitigated by one engine and parity tests.
- Scope/identity confusion with side-table designs; prefer typed HIR.
- Type-system complexity creep; restrict M04 to the approved subset.
- Arithmetic semantics leaking into semantic analysis before approval.
- Deeply nested typed structures: reuse parser depth limits and test large
  programs.

## 10. Exit criteria for M04

- Symbol resolution and duplicate detection implemented and tested in both modes.
- Approved type rules implemented; disputed rules remain rejected with explicit
  diagnostics.
- `ec check` performs semantic validation on the supported subset.
- All semantic diagnostics localized with stable codes.
- FR/EN semantic parity fixtures pass.
- Full quality gates and three-platform CI pass.
- No C code generation claimed or started prematurely.
