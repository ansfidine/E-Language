# ADR-017: Bilingual Mathematical Functions and Arithmetic Operators

- **Status:** **Approved** (Development Order 005); ELib Prelude is the primary
  named-arithmetic architecture. M04.2 integrates Prelude signatures and the
  bilingual aliases; native lowering/bootstrap is M05.
- **Date:** 2026-12-10 (revised)
- **Authority:** Development Order 003 §7; Development Order 004 §2, §3, §5
- **Supersedes:** The previous recommendation that compiler-recognized
  intrinsics be the primary public implementation of named arithmetic functions

## Context

The named mathematical operations were approved with noun forms. The first
revision of this ADR recommended compiler-recognized intrinsics as the primary
mechanism. Development Order 004 supersedes that recommendation: the compiler
defines the language, libraries extend it, and the standard library must not
become a collection of hardcoded Rust functions when equivalent functionality
can reasonably be written in E Language.

## Decision (approved surface)

| Operation | French | English | Traditional operator |
|---|---|---|---|
| Addition | `addition(a, b)` | `addition(a, b)` | `+` |
| Subtraction | `soustraction(a, b)` | `subtraction(a, b)` | `-` |
| Multiplication | `multiplication(a, b)` | `multiplication(a, b)` | `*` |
| Division | `division(a, b)` | `division(a, b)` | `/` |
| Remainder | `modulo(a, b)` | `modulo(a, b)` | `%` |

- The names are **ordinary functions provided by ELib Prelude**, automatically
  available to ordinary programs without imports.
- They are **not reserved keywords** and are not registered in the lexer
  keyword dictionary.
- The superseded verb names (`additionner`, `soustraire`, `multiplier`,
  `diviser`, `add`, `subtract`, `multiply`, `divide`) remain unregistered.
- Both named functions and traditional operators are approved language surface
  and must have equivalent arithmetic semantics: type checking, conversions,
  evaluation order and error behavior.

## Implementation architecture (revised)

1. **Core arithmetic operators** are implemented by compiler semantics
   (lexer/parser/AST/type checking/lowering) and share one numeric model.
2. **Named arithmetic functions** are provided by **ELib Prelude**, written in
   E Language, for example:

```c
fonction entier addition(entier a, entier b) {
    returner a + b;
}
```

3. The compiler may recognize, inline or constant-fold known prelude functions
   as an optimisation, **provided observable behavior remains equivalent** to
   the ordinary E implementation.
4. There must be **one arithmetic semantics**. The compiler must not maintain
   two independent arithmetic engines (one for operators, one for functions).
5. Function resolution for prelude names is ordinary semantic resolution; the
   prelude is part of the program's initial environment. Collision and
   shadowing rules must be specified before implementation.
6. The Prelude must be compilable **without recursively importing itself**
   (bootstrap mode, see ADR-018 and `docs/architecture/ELIB_ARCHITECTURE.md`).

## Consequences

- No keyword-registry change from this ADR: the registry remained at 39 entries
  at DO005 time; M06/DO007 later adds the three textual logical operators,
  bringing it to 42.
  (38 before the independently approved conversion keyword from ADR-014).
- Arithmetic remains unimplemented until the numeric semantics and Prelude
  bootstrap are approved; the parser still rejects binary operators and
  ordinary function calls.
- Future arithmetic work must deliver: Prelude source, bootstrap build mode,
  Prelude availability in semantic analysis, type/overload rules, and operator
  equivalence tests.
- The reference arithmetic programs require **no include**: the Prelude is
  automatically available once implemented.
- If Prelude resolution is unavailable (for example while bootstrapping), core
  operators must still work; named functions are simply not available in that
  restricted mode.

## Open decisions (implementation semantics pending)

- Overload policy across integer and floating types (ADR-010/011/013/014).
- Name resolution, collision and shadowing with user definitions.
- Division/modulo semantics for negative operands and division by zero.
- Overflow behavior and error mechanism.
- Constant evaluation and inlining guarantees.
- C lowering and runtime trap strategy.
- Diagnostics for wrong arity and invalid operand types.

## Implementation status

The naming and dual-syntax architecture are approved. M04.2 injects the integer
Prelude signatures/aliases into a prelude scope and type-checks calls; native
Prelude lowering, overloads and C runtime behavior remain M05.
