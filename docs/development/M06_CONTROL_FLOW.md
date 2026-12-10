# M06 — Structured control flow implementation record

**Status:** Implemented (Development Order 007) · **Date:** 2026-12-12

## Scope

- `si`/`if`, optional `sinon`/`else`, recursive `sinon si`/`else if`.
- `tantque`/`while`, `pour`/`for` (optional initializer/condition/update),
  `faire`/`do ... tantque`/`while`.
- `arreter`/`break`, `suivant`/`continue` targeting the nearest loop.
- Comparisons `== != < <= > >=`; boolean-typed results.
- Logical `et`/`and`/`&&`, `ou`/`or`/`||`, `non`/`not`/`!` with short-circuiting.
- Definite-return analysis and recursion.

## Pipeline changes

- AST: `IfStmt`, `ElseBranch`, `WhileStmt`, `ForStmt`, `ForInitializer`,
  `DoWhileStmt`, `BreakStmt`, `ContinueStmt`; comparison/logical `BinaryOp`
  variants and unary `Not`.
- Parser: C-like precedence chain `logical-or → logical-and → equality →
  relational → additive → multiplicative → unary → primary`; mandatory braces;
  canonical bilingual AST parity.
- Semantic HIR: structured statements, boolean conditions, comparison/logical
  typing, loop context, branch/loop scopes and conservative pointer-origin merge.
- Codegen: structured C17, re-evaluated loop conditions, guarded short-circuit
  blocks, labels for for/do continue, checked arithmetic retained.

## Semantics

- Conditions must be `boolean`; no C numeric truthiness.
- Boolean equality is allowed; boolean ordering is rejected.
- Character comparisons use Unicode scalar order; strings/pointers deferred.
- NaN follows IEEE-754.
- `continue` in `for` executes the update; in `do` re-evaluates the condition;
  break skips both.
- Definite returns: `if` requires all branches; `do` inherits its body;
  `while`/`for` are conservative.
- No switch, arrays, structures, dynamic strings, file I/O or pointer arithmetic.

## Evidence

- Unit tests: lexer keyword parity, parser precedence/control-flow, semantic
  typing/scopes/returns, codegen structure/short-circuit.
- Native tests: French/English control flow, while/do/for, break/continue,
  nested loops, factorial/Fibonacci, recursion, overflow in loops, division by
  zero in conditions, short-circuit skipping, debug/release.
- ASan/UBSan script includes a control-flow/recursion program and a loop overflow
  trap.
- Automated gate: **315 tests** (38 CLI integration, 42 native execution,
  20 codegen, 10 diagnostics, 72 lexer, 5 lexer parity, 35 parser, 6 parser
  parity, 82 semantic, 5 type-table).
- CI: hardening `be3c276` run `48604628402`; M06 `ae544ef` run `48605742373`;
  both green on Ubuntu, macOS and Windows.
- DO008 correction gate: 322 tests; conditional/loop provenance, shared
  control-flow outcomes and rollback recovery added (ADR-029/030).
- Examples: `examples/{en,fr}/factorial.e`, `fibonacci.e`, `control_flow.e`.
