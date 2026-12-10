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
- Examples: `examples/{en,fr}/factorial.e`, `fibonacci.e`, `control_flow.e`.
