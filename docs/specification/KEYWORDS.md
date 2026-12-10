# Bilingual Keyword Blueprint — v0.1 (draft)

**Status:** Draft for owner and architect review (Milestone M01).
**Machine-readable registry:** `compiler/lexer/src/keywords.rs` (single source
of truth for implemented keywords).
**Approved registry scope (audited under Development Order 003):** exactly
**38 approved entries** — 8 core (including console display and reserved file
writing) + 10 data types + 3 literal keywords + 5 conditional + 5 loop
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

## 2. Data types — Approved names

| French | English | C representation | Status notes |
|---|---|---|---|
| `entier` | `integer` | `int` | Width/signedness/overflow pending (`OQ-02`) |
| `decimal` | `decimal` | `float` | Precision pending |
| `double` | `double` | `double` | Precision pending |
| `caractere` | `character` | `char` | Unicode semantics pending (`OQ-18`) |
| `texte` | `string` | To be specified | Representation pending (`OQ-01`) |
| `booleen` | `boolean` | `bool` | Representation pending |
| `vide` | `void` | `void` | — |
| `octet` | `byte` | `uint8_t` | Signedness pending |
| `court` | `short` | `short` | Width pending |
| `long` | `long` | `long` | Width pending |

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

## 4. Conditional statements — Approved vocabulary

Grammar pending (`OQ-15`); not parseable until M06–M07.

| French | English |
|---|---|
| `si` | `if` |
| `sinon` | `else` |
| `choisir` | `switch` |
| `cas` | `case` |
| `defaut` | `default` |

## 5. Loops — Approved vocabulary

Grammar pending (`OQ-15`).

| French | English |
|---|---|
| `pour` | `for` |
| `tantque` | `while` |
| `faire` | `do` |
| `arreter` | `break` |
| `suivant` | `continue` |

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
| Logical and | `et` | `and` | Textual operators require final approval (`OQ-05`); symbols `&&` are approved |
| Logical or | `ou` | `or` | Same as above (`||`) |
| Logical not | `non` | `not` | Same as above (`!`) |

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
