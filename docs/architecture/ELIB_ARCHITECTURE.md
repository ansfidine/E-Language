# ELib Architecture — Prelude, Standard Library and Bilingual Exports

**Status:** Proposal for review — the architectural direction is approved by
ADR-018; the details in this document remain subject to approval.

## 1. Principle

**The compiler defines the language. Libraries extend its capabilities.**

The compiler owns lexical/syntactic/semantic analysis, core operators, pointers,
display, IR and C17 generation. Libraries are written in E Language whenever
practical; C17 is used for native low-level functionality. The standard library
must not become a set of hardcoded Rust functions when equivalent functionality
can reasonably be written in E.

## 2. Layers

| Layer | Name | Provider | Availability |
|---|---|---|---|
| 1 | EC Core | Rust compiler | Always |
| 2 | ELib Prelude | E Language | Automatic (no import) |
| 3 | ELib Standard Library | E + C17 | Explicit import |
| 4 | Third-party ecosystem | E / compiled / native | Project or package |

## 3. ELib Prelude

Initial approved functions (ordinary E functions, not keywords):

```c
// elib/prelude/arithmetic.e (reference; future implementation)
@lang fr;

fonction entier addition(entier a, entier b) { returner a + b; }
fonction entier soustraction(entier a, entier b) { returner a - b; }
fonction entier multiplication(entier a, entier b) { returner a * b; }
fonction entier division(entier a, entier b) { returner a / b; }
fonction entier modulo(entier a, entier b) { returner a % b; }
```

- Automatically in the initial semantic environment.
- No `#inclure`/`#include` required.
- Integer-only reference until numeric types/overloads are approved.
- The Prelude must not add reserved keywords and must not duplicate the numeric
  rules implemented by core operators.
- The compiler may inline/constant-fold known Prelude functions only with
  observable equivalence.

### Prelude bootstrap

1. Build the core compiler with no Prelude available ("bootstrap mode").
2. Compile `elib/prelude/*.e` using core operators only, with Prelude imports
   disabled to avoid self-import.
3. Install the compiled Prelude declarations/objects and export metadata.
4. Compile ordinary programs with the Prelude in the initial environment.
5. Validate bootstrap determinism in tests and tri-platform native CI.

M05 implements this bootstrap for the integer Prelude: `arithmetic.e` is
validated against its metadata, analyzed without recursive Prelude injection and
lowered from typed HIR. The Prelude remains an initial environment, not a keyword
table.

## 4. Bilingual export resolution (proposal)

One implementation, two public language interfaces:

```text
French public:   soustraction
English public:  subtraction
Canonical symbol: elib.prelude.subtraction
```

Requirements:

- no duplicated mathematical implementation,
- stable canonical symbol identity,
- language-aware public names,
- deterministic resolution,
- explicit collision/shadowing rules,
- third-party compatibility,
- future source-translation tooling,
- localized diagnostics.

### Approaches compared

| Approach | Advantages | Risks |
|---|---|---|
| **A. Library export metadata (recommended)** | Single source of truth; canonical IDs; generated per-language headers; tooling/translation friendly; deterministic | Requires a metadata format and validation tooling |
| B. Bilingual header declarations | Familiar C-like model | Two declarations can drift; duplicate implementation risk |
| C. Source-level export aliases | Close to code | Requires new language syntax (not approved) |
| D. Package-level symbol mappings | Flexible for third parties | Resolution becomes package-configuration dependent; harder to audit |

**Recommendation:** A. Each module carries export metadata:

```toml
# illustrative metadata
[module]
canonical = "elib.prelude"

[[export]]
canonical = "elib.prelude.subtraction"
fr = "soustraction"
en = "subtraction"
signature = "(integer, integer) -> integer"
```

The compiler resolves the source-language public name to the canonical symbol,
then to exactly one implementation. Headers are generated/validated per
language. Collisions are errors; shadowing rules require approval.

Do **not** register library functions in the keyword registry.

## 5. Header organization (proposed)

| French | English | Responsibility |
|---|---|---|
| `math.eh` | `math.eh` | Advanced mathematics |
| `memoire.eh` | `memory.eh` | Memory management; allocation, release and typed reallocation implemented through the compiler-assisted `elib.memory` runtime. The authoritative contract is `elib/memory/module.toml`, embedded at compiler build time. |
| `fichier.eh` | `file.eh` | File operations |
| `texte.eh` | `string.eh` | String manipulation |
| `saisie.eh` | `input.eh` | Standard-input lines into owned text |
| `maths.eh` | `math.eh` | Mathematical operations, constants and statuses |
| `temps.eh` | `time.eh` | Date and time |
| `aleatoire.eh` | `random.eh` | Random generation |
| `reseau.eh` | `network.eh` | Networking |
| `systeme.eh` | `system.eh` | System operations |
| `collection.eh` | `collection.eh` | Collections |
| `lib.eh` | `lib.eh` | Optional umbrella header |

Both language headers resolve to the same logical module. DO016 registers
standard modules through a reusable resolver; `elib.memory` is the first entry.
The Prelude remains automatic and header-free. Package management, public
re-exports and umbrella contents remain pending.

## 6. Custom libraries (illustrative, unapproved grammar)

```text
MonProjet/
├── principal.e
├── finance.eh
└── finance.e
```

```c
// finance.eh (illustrative)
@lang fr;
fonction decimal calculerTVA(decimal montant, decimal taux);
```

```c
// finance.e (illustrative)
@lang fr;
fonction decimal calculerTVA(decimal montant, decimal taux) {
    returner montant * taux / 100.0;
}
```

```c
// principal.e (illustrative)
@lang fr;
#inclure "finance.eh"

fonction principal() {
    definir decimal tva = calculerTVA(1000.0, 20.0);
    afficher tva;
    returner 0;
}
```

The build system must explicitly select implementation files/libraries. A
header must not be assumed to imply a matching source file.

## 7. Native dependency management

The compiler infers native dependencies from semantic usage and emits the
required C headers/linker inputs. Users do not import ordinary C headers for
normal EC functionality.

| Functionality | Native dependency |
|---|---|
| Console display | `stdio.h` |
| Runtime termination | `stdlib.h` |
| Fixed-width integers | `stdint.h` |
| Boolean | `stdbool.h` |
| Portable integer formatting | `inttypes.h` |
| String length | `stddef.h` |
| Integer/floating limits | `limits.h`, `float.h` |
| Advanced mathematics (future) | `math.h` + math library |
| Native strings (future) | `string.h` |
| Time (future) | `time.h` |

Linking requirements are part of the same manifest; the current M05 runtime
needs no external math library. Third-party native code requires a documented FFI
boundary. M05 implements automatic header emission and an empty current linker
manifest; include resolution and user libraries remain future work.

## 8. Repository architecture (long-term)

```text
E-Language/
├── compiler/
│   ├── cli/
│   ├── diagnostics/
│   ├── lexer/
│   ├── ast/
│   ├── parser/
│   ├── types/
│   ├── semantic/
│   └── codegen/
├── elib/
│   ├── prelude/
│   ├── include/
│   │   ├── fr/
│   │   └── en/
│   ├── core/
│   ├── native/
│   └── tests/
├── examples/
├── tests/
├── docs/
└── tools/
```

Responsibilities: compiler in Rust; Prelude/high-level ELib in E; native
interfaces and backend in C17; toolchains supplied by the platform. Components
are added progressively; no empty placeholder implementations.

## 9. Status

| Item | Status |
|---|---|
| Four-layer architecture | **Approved** (ADR-018) |
| Automatic Prelude availability | **Approved**; integer signatures integrated in M04.2 |
| Prelude E source | **Compiled natively from `arithmetic.e`** (M05) |
| Bilingual export metadata | **Proposed format**; minimal canonical-signature mapping implemented |
| Header organization | **Proposed** |
| Include/module resolution | **Proposed**; unresolved includes are explicit warnings |
| Custom library build selection | **Proposed** |
| Native dependency resolution | **Implemented** (M05) |
| Prelude bootstrap | **Implemented** (M05; metadata validation + typed HIR lowering) |


## DO018 unified metadata

`elib/memory/module.toml` and `elib/collection/module.toml` share one validated
schema and one build-time parser/validator; DO019/DO020/DO021 add
`elib/file/module.toml` and `elib/string/module.toml` with their beginner/advanced
exports through the same schema. DO022 adds `elib/input/module.toml` with the
approved beginner line-input export; DO023 adds `elib/math/module.toml` with
fourteen beginner and seven advanced exports. Generated metadata drives
standard-module header resolution, bilingual operation names, descriptor type
names, arity/return contracts, implementation classification, status and runtime
capabilities. The Prelude remains E-authored and automatic. See ADR-070 and
`ELIB_MODULE_METADATA.md`. Internal collection capability includes the memory
runtime but never exposes memory source names without an explicit import.

## DO017 standard modules

`elib.memory` now implements seven exports: allocate, free, reallocate, size,
copy, move and fill. `elib.collection` is the second registered standard module.
Both are compiler-assisted native modules with one bilingual contract, one
canonical identity and one shared runtime. Collection names remain ordinary
library identifiers; there is no global collection keyword and no general
user-defined generic registry.
