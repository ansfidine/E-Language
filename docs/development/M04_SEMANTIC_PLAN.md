# M04 — Semantic Analysis Implementation Plan

**Status:** **M04.1 implemented** (semantic infrastructure: symbols, scopes,
resolution, signatures, HIR, localized diagnostics). **M04.2 planned** and
gated by the unresolved type/arithmetic/library decisions.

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
├── semantic/   # scopes, symbols, resolution, validation   (implemented M04.1)
└── types/      # type representation, type checker         (type IDs M04.1; checking M04.2)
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

**Selected and implemented in M04.1:** Option B. `ec-semantic` lowers the AST
into `HirProgram` with symbol IDs, scope IDs, pending type IDs, expression
categories and assignment targets while keeping the parser AST immutable. The
semantic type kinds remain pending for M04.2.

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

### M04.2 — Type checking (planned)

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
| OQ-27 file writing | `ecrire`/`write` semantics (remains `E-P0109`) |
| OQ-28 arithmetic implementation | Prelude vs intrinsic details, overloads, errors |
| OQ-29 Prelude bootstrap/export metadata | Automatic Prelude availability and bilingual library symbols |
| OQ-30 include resolution/native dependencies | Module resolution, FFI and compiler-managed C dependencies |

**M04.1 is implemented** and does not depend on numeric/string semantics. M04.2
type checking must wait for the type/arithmetic decisions it exercises.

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

### M04.2 — pending

- Approved type rules implemented; disputed rules remain rejected with explicit
  diagnostics.
- Assignment/return/display/pointer type checking and Prelude resolution tested.
- Full quality gates and three-platform CI pass.
- No C code generation claimed or started prematurely.
