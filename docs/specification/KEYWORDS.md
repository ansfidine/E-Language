# Bilingual Keyword Blueprint — v0.1 (draft)

**Status:** Draft for owner and architect review (Milestone M01).
**Machine-readable registry:** `compiler/lexer/src/keywords.rs` (single source
of truth for implemented keywords).
**Approved registry scope (DO007):** exactly **42 approved entries** — 8 core
(including console display and reserved file writing) + 1 conversion keyword
+ 10 data types + 3 literal keywords + 5 conditional + 5 loop + 3 logical
+ 4 data-structure + 3 pointer keywords. A test enforces the count, and no
proposed or deferred vocabulary is registered.
**Invariant:** every registered entry has exactly one French spelling and one
English spelling, and both map to the same internal token kind. Tests enforce
this (`cargo test -p ec-lexer`).

Status legend:

| Status | Meaning |
|---|---|
| **Approved** | Frozen vocabulary; may be implemented. Grammar may still be pending. |
| **Proposed** | Not approved; must not be implemented or presented as final. |
| **Deferred** | Reserved for a future milestone; not implemented. |

Reserved does not mean implemented: a keyword whose grammar is pending is
recognised by the lexer but rejected by the compiler until its milestone.

## 1. Core keywords — Approved

| French | English | Token kind | Notes |
|---|---|---|---|
| `fonction` | `function` | Function | Function declarations |
| `principal` | `main` | EntryPoint | Entry point name |
| `definir` | `define` | Define | Variable declarations |
| `returner` | `return` | Return | Preserve the exact spelling **returner** |
| `afficher` | `display` | Display | Console output (ADR-016) |
| `ecrire` | `write` | Write | File writing, reserved; rejected until file I/O is specified (ADR-016) |
| `lire` | `read` | Read | Input grammar pending (`OQ-08`) |
| `fixe` | `const` | Const | Declaration grammar pending (`OQ-07`) |

`afficher` / `display` and `ecrire` / `write` are **not aliases**. Console
output uses `afficher`/`display`; `ecrire`/`write` must never silently print to
the console.

Entry-point parameter names `argumentC` (argument count) and `argumentV`
(argument vector) are **documentation conventions, not keywords** (Development
Order 002).

### 1.1 Conversion keyword — Approved (ADR-014)

| French | English | Token kind | Notes |
|---|---|---|---|
| `convertir` | `convert` | Convert | Explicit conversion: `convertir<entier>(x)` / `convert<integer>(x)` |

## 2. Data types — Approved and implemented

| French | English | C representation | Status notes |
|---|---|---|---|
| `entier` | `integer` | `int32_t` | Signed 32-bit (ADR-010) |
| `decimal` | `decimal` | `float` | IEEE-754 binary32 (ADR-011) |
| `double` | `double` | `double` | IEEE-754 binary64 (ADR-011) |
| `caractere` | `character` | `uint32_t` | Unicode scalar value (ADR-018) |
| `texte` | `string` | `{const char*, size_t}` | Immutable UTF-8; dynamic ownership pending (ADR-012) |
| `booleen` | `boolean` | `bool` | Storage ABI not guaranteed |
| `vide` | `void` | `void` | Cannot be a variable type |
| `octet` | `byte` | `uint8_t` | Unsigned 8-bit (ADR-010) |
| `court` | `short` | `int16_t` | Signed 16-bit (ADR-010) |
| `long` | `long` | `int64_t` | Signed 64-bit (ADR-010) |

The English integer keyword is `integer`, **not** `int`. `int`, `float`,
`char`, `bool` are not keywords and are therefore ordinary identifiers.

## 3. Literal values — Approved

| French | English | Token kind |
|---|---|---|
| `vrai` | `true` | True |
| `faux` | `false` | False |
| `nul` | `null` | Null |

`nul` / `null` is the null pointer literal; exact typing is pending
(`OQ-17`).

## 4. Conditional statements — `si`/`if` implemented

`si`/`if`, optional `sinon`/`else` and `sinon si`/`else if` are implemented
(ADR-025). Curly braces are mandatory. `choisir`/`switch`, `cas`/`case` and
`defaut`/`default` remain deferred and are rejected.

| French | English | Status |
|---|---|---|
| `si` | `if` | Implemented (M06) |
| `sinon` | `else` | Implemented (M06) |
| `choisir` | `switch` | Deferred |
| `cas` | `case` | Deferred |
| `defaut` | `default` | Deferred |

## 5. Loops — implemented

`tantque`/`while`, `pour`/`for`, `faire`/`do ... tantque`/`while`,
`arreter`/`break` and `suivant`/`continue` are implemented (ADR-025/028).
Break/continue target the nearest enclosing loop.

| French | English | Status |
|---|---|---|
| `pour` | `for` | Implemented (M06) |
| `tantque` | `while` | Implemented (M06) |
| `faire` | `do` | Implemented (M06) |
| `arreter` | `break` | Implemented (M06) |
| `suivant` | `continue` | Implemented (M06) |

## 6. Data structures — Approved vocabulary

Grammar pending (`OQ-14`).

| French | English |
|---|---|
| `structure` | `struct` |
| `enumeration` | `enum` |
| `union` | `union` |
| `alias` | `alias` |

## 7. Pointers — Approved

Specified in `POINTERS.md` (ADR-005). Implemented once the parser and semantic
analyzer exist; the reference syntax is frozen.

| French | English | C equivalent |
|---|---|---|
| `Pointeur` | `Pointer` | Pointer type |
| `PointeurAdresse` | `PointerAddress` | `&` |
| `PointeurValeur` | `PointerValue` | `*` |

## 7.1 Mathematical functions — approved naming (not keywords)

Per ADR-017, the following function names are approved:

| Operation | French | English |
|---|---|---|
| Addition | `addition(a, b)` | `addition(a, b)` |
| Subtraction | `soustraction(a, b)` | `subtraction(a, b)` |
| Multiplication | `multiplication(a, b)` | `multiplication(a, b)` |
| Division | `division(a, b)` | `division(a, b)` |
| Remainder | `modulo(a, b)` | `modulo(a, b)` |

These are **standard-library functions provided by ELib Prelude**, automatically
available without imports, and they are **not reserved keywords**; they are not
registered in the machine-readable registry. Traditional operators
(`+ - * / %`) remain part of the language; both syntaxes must eventually share
one arithmetic semantics. The compiler may inline known Prelude functions only
with observable equivalence.

The previously proposed verb names (`additionner`, `soustraire`, `multiplier`,
`diviser`, `add`, `subtract`, `multiply`, `divide`) are **superseded** and must
not be registered as aliases. Detailed arithmetic semantics are pending.

## 8. Directives — Approved syntax

| French | English | Purpose |
|---|---|---|
| `@lang fr;` | `@lang en;` | Language mode (mandatory first token) |
| `#inclure<path>` | `#include<path>` | Header inclusion |

Include path validation and search rules are pending (`OQ-13`). The include
keyword of the inactive mode is an error (`E-L0110`), not an identifier.

## 9. Proposed vocabulary — NOT registered

| Concept | French | English | Notes |
|---|---|---|---|
| Logical and | `et` | `and` | Approved DO007; maps to `&&` |
| Logical or | `ou` | `or` | Same as above (`||`) |
| Logical not | `non` | `not` | Approved DO007; maps to `!` |

These words currently lex as identifiers. Implementing them without approval
would change program meaning; do not register them early.

## 10. Deferred vocabulary — v2.0 (NOT registered)

Object-oriented programming is a mandatory long-term objective but must not be
implemented before the procedural foundation is stable (Master Specification
§11, ADR-006).

| French | English |
|---|---|
| `modele` | `blueprint` |
| `nouveau` | `new` |
| `constructeur` | `constructor` |
| `destructeur` | `destructor` |
| `ceci` | `this` |
| `public` | `public` |
| `prive` | `private` |
| `protege` | `protected` |
| `herite` | `extends` |
| `interface` | `interface` |
| `abstrait` | `abstract` |
| `virtuel` | `virtual` |
| `redefinir` | `override` |
| `statique` | `static` |

## 11. Later-phase proposals — NOT registered

Memory-management intrinsics proposed for Phase 4 (Master Specification §10):

| French | English |
|---|---|
| `MemoireAllouer` | `MemoryAllocate` |
| `MemoireReallouer` | `MemoryReallocate` |
| `MemoireLiberer` | `MemoryFree` |
| `MemoireTaille` | `MemorySize` |
| `MemoireCopier` | `MemoryCopy` |
| `MemoireDeplacer` | `MemoryMove` |
| `MemoireRemplir` | `MemoryFill` |

They require explicit approval before implementation (`OQ-22`).

## 12. Registry rules

1. Add a row to this document **and** an entry to
   `compiler/lexer/src/keywords.rs` in the same change.
2. Add French and English positive and negative tests in the same change.
3. Never register a spelling twice in one mode; never map two kinds to one
   spelling.
4. Capitalisation is significant: `Pointeur` is a type keyword; `pointeur`
   would be an identifier.
5. Vocabulary changes are language changes: owner approval is required.
