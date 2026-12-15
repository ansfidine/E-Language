# Bilingual Keyword and Vocabulary Registry — v0.5

**Status:** DO009 §30–§31 audit. Case sensitivity is approved and enforced.
Simplified-loop vocabulary is implemented (ADR-035). DO012 moves `nul`/`null`
to implemented reserved vocabulary; the approved memory-library names remain
ELib APIs, not keywords.
**Machine-readable registry:** `compiler/lexer/src/keywords.rs` — one
centralized `REGISTRY` table. There is no second keyword dictionary.
**Lexical matching:** exact, case-sensitive string equality in the active
language mode.
**Invariant:** every registry entry has exactly one French spelling and one
English spelling. Token-bearing entries are unique per mode and map to one
`TokenKind`. Contextual, Prelude, future and proposed entries are never
tokenized.

## 1. Case sensitivity (approved, DO009 §30)

Case is significant for every vocabulary class:

- keywords, primitive/type names and compiler intrinsics;
- identifiers, function names, structure names and structure fields;
- built-in operations and ELib Prelude exports;
- future object-oriented constructs.

`definir`, `Definir` and `DEFINIR` are three distinct lexical spellings. Only
`definir` is the French keyword; the other two are ordinary identifiers where
an identifier is allowed. The same rule applies to `define`/`Define`/`DEFINE`.

Canonical capitalization is preserved exactly:

| French | English |
|---|---|
| `Pointeur` | `Pointer` |
| `PointeurAdresse` | `PointerAddress` |
| `PointeurValeur` | `PointerValue` |

Identifiers are never normalized to lowercase. `age` and `Age` are distinct
declarations, and `value` and `Value` are distinct structure fields.

### 1.1 Intelligent capitalization diagnostics

When an identifier differs from the officially specified keyword only by
capitalization **and occurs in a position that requires that keyword**, the
parser reports `E-P0112` with a localized suggestion:

- English: `Incorrect keyword: Define. Did you mean 'define'?`
- French: `Mot-clé incorrect : Definir. Vouliez-vous dire « definir » ?`

Legitimate identifiers are never rejected merely because they resemble a
keyword. These are all valid:

```c
define integer Define = 1;
define integer Display = 2;
Define = Display;          // assignment, not a keyword position
display Define;
```

The parser treats an identifier followed by `=`, `[` or `.` at statement start
as an assignment target, so `Define = 1;`, `Define[0] = 1;` and `Define.x = 1;`
remain legal. Unknown type names that differ only by capitalization from a
type keyword get `E-T0028` with a suggestion; if a structure with that exact
capitalization is declared, it resolves normally.

## 2. Classification model

| Class | Meaning |
|---|---|
| Globally reserved keyword | Reserved in the active language and tokenized. |
| Contextual keyword | Special meaning only in a designated grammar context; ordinary identifier elsewhere. |
| Contextual identifier | Compiler-provided binding in a context; ordinary identifier elsewhere. |
| Primitive type name | Type keyword (including pointer/type constructors). |
| Compiler intrinsic | Language-level operation implemented by the compiler/runtime. |
| ELib Prelude function | Ordinary library function, not a keyword. |
| Reserved future feature | Lexically reserved but grammar deferred and rejected until its milestone. |
| Proposed but unapproved | Not tokenized, not suggested, not implemented. |

Status legend:

| Status | Meaning |
|---|---|
| Implemented | Recognized and implemented by the current compiler. |
| Approved pending grammar | Approved vocabulary; implementation waits for its milestone or owner confirmation. |
| Reserved | Lexically reserved; grammar explicitly rejected. |
| Proposed | Not approved; must not be implemented or tokenized. |

## 3. Globally reserved keywords — implemented

| French | English | Token / identity | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|
| `fonction` | `function` | `TokenKind::Function` | global | implemented | M03 | Function names are identifiers and remain case-sensitive. |
| `principal` | `main` | `TokenKind::EntryPoint` | global | implemented | M03 | `Principal`/`Main` are ordinary identifiers. |
| `definir` | `define` | `TokenKind::Define` | global | implemented | M03 | `Definir`/`Define` are not keywords. |
| `returner` | `return` | `TokenKind::Return` | global | implemented | M03 | Exact French spelling is `returner`. |
| `afficher` | `display` | `TokenKind::Display` | global | implemented | M03.1 | Console output only. |
| `convertir` | `convert` | `TokenKind::Convert` | global | implemented | M04.2 | `Convertir`/`Convert` are identifiers. |
| `vrai` | `true` | `TokenKind::True` | global | implemented | M04.2 | `Vrai`/`True` are identifiers. |
| `faux` | `false` | `TokenKind::False` | global | implemented | M04.2 | `Faux`/`False` are identifiers. |
| `si` | `if` | `TokenKind::If` | global | implemented | M06 | `Si`/`If` remain valid variable names. |
| `sinon` | `else` | `TokenKind::Else` | global | implemented | M06 | `Sinon`/`Else` remain identifiers. |
| `pour` | `for` | `TokenKind::For` | global | implemented | M06 | Traditional loop; preserved. |
| `tantque` | `while` | `TokenKind::While` | global | implemented | M06 | Traditional loop; preserved. |
| `faire` | `do` | `TokenKind::Do` | global | implemented | M06 | Traditional loop; preserved. |
| `arreter` | `break` | `TokenKind::Break` | global | implemented | M06 | Nearest enclosing loop. |
| `suivant` | `continue` | `TokenKind::Continue` | global | implemented | M06 | Nearest enclosing loop. |
| `et` | `and` | `TokenKind::AndAnd` (`&&`) | global | implemented | DO007 | Case-sensitive; symbolic form remains. |
| `ou` | `or` | `TokenKind::OrOr` (`||`) | global | implemented | DO007 | Case-sensitive; symbolic form remains. |
| `non` | `not` | `TokenKind::Bang` (`!`) | global | implemented | DO007 | Case-sensitive; symbolic form remains. |
| `structure` | `struct` | `TokenKind::Struct` | global | implemented | M07 | `Structure`/`Struct` are identifiers. |

## 4. Primitive and type names — implemented

| French | English | Token / identity | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|
| `entier` | `integer` | `TokenKind::TypeInteger` | type | implemented | M04.2 | `Entier`/`Integer` are valid structure names. |
| `decimal` | `decimal` | `TokenKind::TypeDecimal` | type | implemented | M04.2 | Same spelling in both modes. |
| `double` | `double` | `TokenKind::TypeDouble` | type | implemented | M04.2 | Same spelling in both modes. |
| `caractere` | `character` | `TokenKind::TypeCharacter` | type | implemented | M04.2 | Accent-free spelling is exact. |
| `texte` | `string` | `TokenKind::TypeString` | type | implemented | M04.2 | `Texte`/`String` are identifiers. |
| `booleen` | `boolean` | `TokenKind::TypeBoolean` | type | implemented | M04.2 | `Booleen`/`Boolean` are identifiers. |
| `vide` | `void` | `TokenKind::TypeVoid` | type | implemented | M04.2 | `Vide`/`Void` are identifiers. |
| `octet` | `byte` | `TokenKind::TypeByte` | type | implemented | M04.2 | `Octet`/`Byte` are identifiers. |
| `court` | `short` | `TokenKind::TypeShort` | type | implemented | M04.2 | `Court`/`Short` are identifiers. |
| `long` | `long` | `TokenKind::TypeLong` | type | implemented | M04.2 | Same spelling in both modes. |
| `Pointeur` | `Pointer` | `TokenKind::Pointer` | type | implemented | M04.2 | Capitalization is mandatory; `pointeur`/`pointer` are identifiers. |

## 5. Compiler intrinsics — implemented

| French | English | Token / identity | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|
| `PointeurAdresse` | `PointerAddress` | `TokenKind::PointerAddress` | global | implemented | M04.2 | Exact capitalization; lower-case variants are identifiers. |
| `PointeurValeur` | `PointerValue` | `TokenKind::PointerValue` | global | implemented | M04.2 | Exact capitalization; lower-case variants are identifiers. |

## 6. Contextual and reserved simplified-loop vocabulary — DO009

Only `boucle`/`loop` become new globally reserved loop keywords. The remaining
words are contextual and stay usable as ordinary identifiers. The execution
contract is confirmed and implemented in ADR-035.

| French | English | Token / identity | Class | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|---|
| `boucle` | `loop` | `TokenKind::Loop` | reserved keyword | loop header | implemented | DO009 | `Boucle`/`Loop` remain ordinary identifiers. |
| `de` | `from` | loop-start marker | contextual keyword | loop header | implemented | DO009 | Ordinary identifier outside a loop header. |
| `a` | `to` | loop-end marker | contextual keyword | loop header | implemented | DO009 | **Must remain an ordinary identifier**, including `integer a`. |
| `pas` | `step` | step marker | contextual keyword | loop header | implemented | DO009 | Ordinary identifier outside a loop header. |
| `compter` | `counter` | implicit loop counter | contextual identifier | automatic loop body | implemented | DO009 | Ordinary identifier outside automatic loops; implicitly shadowed inside. |

Canonical internal identities (never public keywords):
`RangeStart` (`de`/`from`), `RangeEnd` (`a`/`to`), `RangeStep`
(`pas`/`step`) and `ImplicitCounter` (`compter`/`counter`). Parser and semantic
code retrieve these spellings from the registry; no contextual spelling pairs
are hardcoded outside the registry.

Collision policy (implemented and tested):

- ordinary `counter`/`compter` identifiers are allowed outside automatic loops;
- the implicit counter shadows an enclosing ordinary identifier;
- redeclaring the implicit counter in its own scope is rejected;
- nested automatic loops shadow the counter; the outer binding is restored on
  exit;
- `a`, `de`, `pas`, `from`, `to` and `step` remain ordinary identifiers outside
  their designated header positions.

## 7. ELib Prelude functions — ordinary library functions

These are automatically imported functions, **not keywords** and never
tokenized by the lexer.

| French | English | Identity | Class | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|---|
| `addition` | `addition` | Prelude export `addition` | Prelude function | Prelude | implemented | M05 | May be shadowed by a local declaration. |
| `soustraction` | `subtraction` | Prelude export `subtraction` | Prelude function | Prelude | implemented | M05 | May be shadowed. |
| `multiplication` | `multiplication` | Prelude export `multiplication` | Prelude function | Prelude | implemented | M05 | May be shadowed. |
| `division` | `division` | Prelude export `division` | Prelude function | Prelude | implemented | M05 | May be shadowed. |
| `modulo` | `modulo` | Prelude export `modulo` | Prelude function | Prelude | implemented | M05 | May be shadowed. |

The superseded verb names (`additionner`, `add`, etc.) are not registered.

## 8. Reserved future features — tokenized and rejected

These spellings are reserved so programs cannot silently use them with a
different meaning. Most grammar is rejected with a dedicated `E-P` diagnostic
until the relevant milestone; `ecrire`/`write` now parse only as the implemented
`elib.file` operation and still require its explicit header.

| French | English | Token / identity | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|
| `nul` | `null` | `TokenKind::Null` | global | reserved | DO012 | Contextual pointer literal; implemented. `Null`/`NUL` are ordinary identifiers. |
| `choisir` | `switch` | `TokenKind::Switch` | global | reserved | M06+ | Switch deferred. |
| `cas` | `case` | `TokenKind::Case` | global | reserved | M06+ | Switch deferred. |
| `defaut` | `default` | `TokenKind::Default` | global | reserved | M06+ | Switch deferred. |
| `enumeration` | `enum` | `TokenKind::Enum` | global | reserved | M09 | Enums deferred. |
| `union` | `union` | `TokenKind::Union` | global | reserved | M09 | Unions deferred. |
| `alias` | `alias` | `TokenKind::Alias` | global | reserved | M09 | Aliases deferred. |
| `ecrire` | `write` | `TokenKind::Write` | global | implemented (file module) | DO019/DO020 | File writing only; requires `fichier.eh`/`file.eh`; never console output. File resources, modes and statuses are ordinary ELib names, not keywords. |
| `lire` | `read` | `TokenKind::Read` | global | implemented (file module) | DO022 | Complete-file read into owned text; console input remains separate. |
| `fixe` | `const` | `TokenKind::Const` | global | reserved | OQ-07 | Constant grammar pending. |

## 9. Proposed but unapproved — not tokenized, not implemented

These words are ordinary identifiers until an owner-approved ADR registers
them. They are excluded from capitalization suggestions.

| French | English | Identity | Class | Scope | Status | Milestone | Identifier conflicts |
|---|---|---|---|---|---|---|---|
| `modele` | `blueprint` | semantic: class blueprint | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `nouveau` | `new` | semantic: allocation expression | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `constructeur` | `constructor` | semantic: constructor member | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `destructeur` | `destructor` | semantic: destructor member | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `ceci` | `this` | semantic: receiver reference | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `public` | `public` | semantic: visibility modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `prive` | `private` | semantic: visibility modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `protege` | `protected` | semantic: visibility modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `herite` | `extends` | semantic: inheritance clause | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `interface` | `interface` | semantic: interface declaration | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `abstrait` | `abstract` | semantic: abstract modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `virtuel` | `virtual` | semantic: virtual member | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `redefinir` | `override` | semantic: override modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `statique` | `static` | semantic: static storage modifier | proposed | future | proposed | v2.0 | Ordinary identifier. |
| `MemoireAllouer` | `MemoryAllocate` | library API: memory allocate | approved ELib API | future | proposed keyword | DO013 | Not a language keyword; ordinary identifier; imported by the implemented `elib.memory` module. |
| `MemoireReallouer` | `MemoryReallocate` | library API: memory reallocate | approved ELib API | future | proposed keyword | DO013 | Not a language keyword; ordinary identifier; imported by the implemented `elib.memory` module. |
| `MemoireLiberer` | `MemoryFree` | library API: memory free | approved ELib API | future | proposed keyword | DO013 | Not a language keyword; ordinary identifier; imported by the implemented `elib.memory` module. |
| `MemoireTaille` | `MemorySize` | library API: memory size | approved ELib API | implemented | ELib API | DO017 | Not a language keyword; ordinary identifier exported by `elib.memory`. |
| `MemoireCopier` | `MemoryCopy` | library API: memory copy | approved ELib API | implemented | ELib API | DO017 | Not a language keyword; ordinary identifier exported by `elib.memory`. |
| `MemoireDeplacer` | `MemoryMove` | library API: memory move | approved ELib API | implemented | ELib API | DO017 | Not a language keyword; ordinary identifier exported by `elib.memory`. |
| `MemoireRemplir` | `MemoryFill` | library API: memory fill | approved ELib API | implemented | ELib API | DO017 | Not a language keyword; ordinary identifier exported by `elib.memory`. |

## 10. Directives — approved syntax, not keyword tokens

| French | English | Identity | Case rule |
|---|---|---|---|
| `@lang fr;` | `@lang en;` | language directive | `@lang` exact; `fr`/`en` exact |
| `#inclure<...>` | `#include<...>` | include directive | exact spelling; inactive-mode keyword is an error |

## 11. Registry maintenance rules

1. There is one `REGISTRY` table in `compiler/lexer/src/keywords.rs`; do not
   create a second keyword dictionary in the parser, semantic analyzer, backend
   or documentation tooling.
2. Add/update the registry entry and this document in the same change.
3. Add positive and negative French/English tests in the same change, including
   capitalization variants.
4. Never register a spelling twice in one mode; never map two token kinds to
   one spelling.
5. Token entries are matched case-sensitively. Contextual and Prelude words are
   not tokenized.
6. Proposed vocabulary may not be tokenized, suggested or implemented without
   explicit owner approval and an ADR.
7. Adding a globally reserved keyword requires owner approval and a grammar
   update; contextual words must not silently become global keywords.


## DO017 collection vocabulary

`TableauDynamique`/`DynamicArray` and `TableauCreer`/`ArrayCreate`,
`TableauAjouter`/`ArrayAppend`, `TableauTaille`/`ArrayLength`,
`TableauCapacite`/`ArrayCapacity`, `TableauRedimensionner`/`ArrayResize` and
`TableauLiberer`/`ArrayFree` are ELib collection API names, not lexer keywords.
They require an explicit `collection.eh` import. `DynamicArray<T>` /
`TableauDynamique<T>` is the only accepted restricted generic type; other
generic applications are rejected.


## DO024 native C declaration vocabulary

`externe`/`extern` are contextual only at the start of a top-level declaration
block followed by the ABI string `"C"`; they remain ordinary identifiers
elsewhere. `symbole`/`symbol` are contextual aliases inside an external
function declaration. No C type or library vocabulary is tokenized.

## DO023 mathematical vocabulary

The fourteen beginner and seven advanced `Math*` names, `MathPi`, `MathE` and
the five `MathStatus` constants are ordinary ELib identifiers. They are not
lexer keywords and require `maths.eh`/`math.eh`. `MathAbs`/`MathMin`/`MathMax`
use restricted same-type dispatch; all other mathematical operations are
decimal-only.

## DO022 standard-input vocabulary

`saisir`/`input` are ordinary `elib.input` API names, not lexer keywords. They
require an explicit `saisie.eh`/`input.eh` header plus the owned-text
`texte.eh`/`string.eh` header. `lire`/`read` remain the separate path-reading
operation.

## DO021 owned text vocabulary

`TexteDynamique`/`DynamicString` and the eight `elib.string` operations are
ordinary ELib identifiers resolved after `#inclure<texte.eh>`/`#include<string.eh>`.
They are not global keywords. `Mode*`/`FileStatus` restrictions from DO020 are
unchanged.
