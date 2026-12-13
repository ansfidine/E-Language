# M04 — Semantic Analysis Implementation Plan

**Status:** **M04.1 and M04.2 implemented for the supported subset** (symbols,
scopes, resolution, signatures, primitive/pointer types, arithmetic, literals,
conversions, calls, Prelude integration, typed HIR). Runtime checks, include
resolution, dynamic strings and C code generation remain deferred.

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
├── semantic/   # scopes, symbols, resolution, type checker   (implemented M04.1/M04.2)
└── types/      # semantic types, IDs, signatures             (implemented M04.2)
```

Design constraints:

- No dependency cycles: `types` may depend on `ast`/`diagnostics`; `semantic`
  depends on both.
- One semantic engine for both language modes; localization uses the existing
  message-catalog architecture.
- No `unsafe`, std-only dependencies unless a new ADR approves otherwise.

### 4.1 Implemented in M04.1

- **`ec-types`**: stable `TypeId`, `TypeTable`, `TypeSlot::PendingSyntax`; every
  written type occurrence gets an ID while semantic type kinds remain gated.
- **`ec-semantic`**:
  - stable `SymbolId` / `ScopeId`,
  - program, function and block scopes,
  - symbol categories (variable, parameter, function, entry point),
  - declaration spans and optional type IDs,
  - duplicate declaration detection per scope,
  - identifier resolution through parent scopes,
  - undefined identifier diagnostics,
  - entry-point and function signature validation (parameter duplicates,
    entry-point parameter count/types),
  - resolved HIR with symbol/scope/type IDs and expression categories,
  - localized semantic diagnostics (`E-S0001`–`E-S0004`),
  - CLI integration: `ec check` now runs lexer → parser → semantic analysis.
- Known policy gaps (deliberately pending): shadowing policy, missing-entry-point
  requirement for library-style files, include/module resolution, type checking.
  Current behavior: shadowing of outer scopes is allowed; a file without an entry
  point is accepted; includes are retained but not resolved.

## 5. Typed representation

Two options were compared:

### Option A — Side tables over the existing AST

- Keep `ec_ast::Program` unchanged.
- Semantic results stored in maps keyed by node identity or span.
- Simpler migration; AST remains the canonical parser output.
- Risk: fragile node identity if ASTs are cloned or rewritten.

### Option B — Typed AST / HIR

- Lower the parser AST into a typed intermediate representation (fresh IDs,
  resolved symbols, explicit types).
- Cleaner for M05 and future optimisations; more code.

**Selected and implemented:** Option B. `ec-semantic` lowers the AST into a
fully typed `HirProgram` with symbol IDs, scope IDs, semantic type IDs, literals,
operators, calls, conversions, pointer operations, assignment targets and spans.
The parser AST remains immutable.

## 6. Work packages

### M04.1 — Symbols and scopes (implemented)

- Symbol table with lexical scopes (program, function, block).
- Declarations: variables, parameters, functions, entry point.
- Identifier resolution: locals → parameters → globals → builtins.
- Duplicate declaration detection in the same scope.
- Entry-point validation: `principal`/`main` must exist exactly once; no
  conflicting ordinary function with the same canonical name; parameter forms
  per LANGUAGE_SPEC §6 (untyped form still pending OQ-06).
- Function signatures: names, parameter types, array parameters, return types.
- Top-level declaration policy per OQ-12 (parser currently rejects).

### M04.2 — Type checking (implemented)

- Primitive type representation, interning of pointer types and function
  signatures.
- Variable initialization, assignment compatibility and return-type checks.
- Display expression validation, pointer compatibility and writable
  dereferencing.
- Function argument/count validation, forward references and recursion.
- Context-sensitive literal typing, range checking and minimum-integer folding.
- Checked constant arithmetic (overflow, division/remainder by zero,
  `INT_MIN / -1`, unary negation).
- Explicit conversions `convertir<T>` / `convert<T>` with constant validation.
- Integer Prelude declarations injected into a prelude scope and type-checked
  through ordinary resolution; bilingual aliases share one canonical symbol.
- Localized `E-T` diagnostics and fully typed HIR.

Runtime overflow checks, dynamic string ownership, include resolution and C
generation remain deferred.

### M04.3 — Diagnostics

- New stable namespaces: `E-S` (symbol/scope) and `E-T` (types).
- Localized FR/EN messages and notes, identical codes/spans/exit behavior.
- Suggested fixes where safe (e.g., closest declaration name).
- No semantic diagnostic may be emitted for a feature that is explicitly
  unsupported by the parser; the parser diagnostic remains authoritative.

### M04.4 — Integration (implemented for M04.1)

- `ec check` runs lexer → parser → semantic analysis; exit 1 on any error.
- Success wording: "no lexical, syntax or symbol-resolution errors" — it does
  not claim type checking.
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

**Implemented in M04.1:** symbol/scope/duplicate/undefined/signature tests, FR/EN
localized diagnostics, pointer resolution, HIR symbol/type IDs, deterministic
large symbol tables, and CLI integration tests. Type-checking tests remain
future work.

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
| ADR-018 library architecture | Prelude resolution, exports, includes, native dependencies |
| OQ-01/OQ-02/OQ-09/OQ-17/OQ-18 | Types, strings, null, characters |
| OQ-27 file writing | Boolean path writing implemented in DO019; advanced handles/reading remain pending |
| OQ-28 arithmetic implementation | Integer Prelude/type checking implemented; overloads/division details/C lowering pending |
| OQ-29 Prelude bootstrap/export metadata | Implemented in M05; package metadata format remains proposed |
| OQ-30 include resolution/native dependencies | Module resolution, FFI and compiler-managed C dependencies pending |

**M04.1 and M04.2 are implemented** for the supported subset. Remaining work is
runtime checked arithmetic, dynamic strings, include resolution and C generation
(M05), plus the decisions above.

## 9. Risks

- Over-implementing disputed semantics (forbidden by governance).
- Diverging FR/EN diagnostic behavior; mitigated by one engine and parity tests.
- Scope/identity confusion with side-table designs; prefer typed HIR.
- Type-system complexity creep; restrict M04 to the approved subset.
- Arithmetic semantics leaking into semantic analysis before approval.
- Deeply nested typed structures: reuse parser depth limits and test large
  programs.

## 10. Exit criteria

### M04.1 — achieved

- Symbol resolution and duplicate detection implemented and tested in both
  modes.
- Entry-point/function signature validation implemented for the approved subset.
- `ec check` performs semantic resolution on the supported subset.
- All implemented semantic diagnostics localized with stable `E-S` codes.
- FR/EN semantic code/behavior parity verified.
- Deterministic symbol/type IDs and large-table tests pass.
- No disputed type semantics implemented.

### M04.2 — achieved (supported subset)

- Approved type rules implemented; unsupported features remain explicit parser
  rejections.
- Assignment/return/display/pointer/function-call checks and Prelude resolution
  tested.
- Checked constant arithmetic, literal ranges and conversions tested.
- Fully typed HIR available for the supported subset.
- Full quality gates and three-platform CI expected/passed at the milestone head.
- Runtime checks and C generation remain explicitly M05.
