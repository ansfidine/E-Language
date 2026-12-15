# E Language — DO024 Technical Report
**Development Order:** 024 — runtime safety consolidation and scalar native C interoperability  
**Branch:** `feature/do024-c-interoperability`  
**Baseline:** `a7f852089cb16bd56a46e034f4e238d3e9f911ab`  
**Implementation head:** `719b442`  
**Gate H head:** `719b442`  
**Date:** 2026-12-16  
**Status:** Prepared for independent review. No merge, tag, release, force-push or
branch deletion occurred.

---

## 1. Report identity

This is the DO024 Gate I technical report for E Language / EC (Easy C). It is
prepared for independent architectural and implementation review. It records the
eight DO023 audit dispositions, the approved scalar native C interoperability
contract and its implementation, cross-platform verification evidence and the
remaining limits. It does not authorize merge, tag, release or DO025.

## 2. Exact baseline SHA

`a7f852089cb16bd56a46e034f4e238d3e9f911ab` on
`feature/do023-runtime-math`. The branch was created directly from this commit
after ancestry and clean-tree verification.

## 3. Final implementation SHA

Stage A/B consolidation: `9c399e8`. Gate C package: `c6ce1b3`. Stage A/B
evidence: `8b15f43`. Scalar interoperability implementation: `b95d92f`.
Platform linking corrections: `e7c9cf7`, `1afe587`, `c7fb586`, `83351cd`,
`4bd3875`, `3796e55`. Final implementation/Gate H head: `719b442`. The report
commit and its own CI evidence are recorded in the delivery note after the
report commit.

## 4. Final branch identity

`feature/do024-c-interoperability`, created directly from the exact DO023
baseline. No merge, tag, release, force-push, branch deletion or DO025 work
occurred.

## 5. Owner-approved decisions

Gate C approved the frozen interoperability contract: top-level
`extern "C"`/`externe "C"` declaration blocks; scalar ABI mapping
`integer -> int32_t`, `long -> int64_t`, `decimal -> float`,
`boolean -> C17 bool`, `void -> void`; optional `symbol`/`symbole` aliases;
trusted header verification; approved CLI options; default calling convention;
left-to-right exactly-once argument evaluation; impure calls that are never
folded, removed or reordered across observable effects; and the IEEE
signed-zero correction for `MathPow`. The A1 output-parameter restriction
(`E-T0105`) and A4 selective math runtime were approved with the same package.

## 6. Baseline reconciliation

| Figure | DO023 baseline | DO024 final |
|---|---:|---:|
| Workspace tests | 663 | **678** |
| Executable documentation entries | 60 | **63** |
| Traditional C17 reference programs | 32 | **33** |
| ELib modules | 6 | **6** |
| ELib operations | 52 | **52** |
| File status constants | 12 | **12** |
| Mathematical status constants | 5 | **5** |

## 7. Scope and non-goals

In scope: the eight independent DO023 findings, runtime safety and performance
consolidation, the approved scalar native C ABI, headers, aliases, CLI linking,
security validation, call semantics, bilingual/mixed/C17 references, Gate H
verification and this report. Out of scope: pointers, strings, callbacks,
variadics, structs by value, native ownership transfer, C++, dynamic loading,
general FFI, packages, OOP, automatic memory management, numeric text conversion
and DO025.

## 8. Requirement traceability

| Requirement | Evidence |
|---|---|
| Resolve eight DO023 findings | Sections 9–29; `DO024_AUDIT_DISPOSITIONS.md` |
| Preserve bilingual/semantic parity | Native EN/FR tests, parser/semantic parity suites |
| Implement approved extern syntax | Sections 35–50 |
| Implement scalar ABI and aliases | Sections 38–40, 57–62 |
| Implement headers and linking | Sections 43, 66–78 |
| Source/link security | Sections 67, 77 |
| Side-effect semantics | Sections 44, 60–61, 87 |
| Cross-platform verification | Sections 89–98 |
| Final report | This document |

## 9. Eight-finding audit overview

| Finding | Subject | Disposition |
|---|---|---|
| A1 | Writable-output reassignment/escape | Corrected, `E-T0105` |
| A2 | Nested parenthesized forwarding | Corrected |
| A3 | Mathematical signed zero | Corrected after Gate C |
| A4 | Unnecessary math runtime/`-lm` | Corrected |
| A5 | Numerical reference precision | Corrected with fixtures |
| A6 | Math header documentation | Corrected |
| A7 | Benchmark evidence | Recorded |
| A8 | DO023 report reconciliation | Recorded |

## 10. A1 writable-output parameter reproduction

A parameter could be classified as a writable output, accepted from a caller's
direct address, then reassigned to null or a heap pointer before the output
call. The callee then wrote through the new value while the caller's provenance
assumption still described the original address. Direct `null` and
`MemoryAllocate` variants reproduced the defect.

## 11. A1 provenance architecture

The analyzer records direct and indirect parameter writes and address-taking.
A parameter classified as a writable output is rejected for the whole function
if it is reassigned or has its address taken. The diagnostic is `E-T0105`.
Runtime null guards remain as defence in depth, not as the primary correction.

## 12. A1 forwarding and compatibility

Direct caller addresses and approved nested forwarding remain accepted. The
correction rejects only functions that invalidate the output identity they were
given. Previously accepted programs that reassign output parameters are now
compile-time errors; this is the approved compatibility consequence. Tests cover
direct null assignment, heap assignment, conditional assignment, address escape,
French diagnostics and valid nested forwarding.

## 13. A2 nested parenthesized forwarding

Three or more nested parentheses around a forwarded output parameter were
normalized by direct validation but not by propagation. The caller parameter was
therefore not marked, while the callee accepted the forwarded address. The
defect was a propagation inconsistency, not a missing runtime check.

## 14. A2 normalization implementation

`forwarded_parameter_symbol` recursively strips parentheses and is shared by
propagation, direct validation and argument validation. No check was weakened.
`nested_parenthesized_output_forwarding_is_equivalent` covers multiple nesting
levels in English and French.

## 15. A3 signed-zero reproduction

`MathTryPow(-0.0, 3.0, &out)` returned success with `-0` (`0x80000000`) while
the DO023 contract stated that a zero base with positive exponent returns `+0`.
The implementation followed `powf`; the contract was wrong for odd integral
exponents.

## 16. A3 approved correction

Gate C approved IEEE-compatible signed zero: `(+0)^positive = +0`;
`(-0)^odd positive integral = -0`; `(-0)^even positive integral = +0`; zero
exponent yields `1`; zero base with negative exponent is a pole. The contract,
runtime, C17 harness and fixture were updated together.

## 17. A3 tests and fixtures

The C17 harness checks negative and positive zero with odd, even and negative
exponents and output preservation. The high-precision fixture records expected
bit patterns, including `(-0)^3 = -0`, instead of a formatted `+0`. Existing
exponentiation, overflow and underflow tests remain green.

## 18. A4 selective runtime reproduction

Before correction, importing `math.eh` emitted the complete math runtime and
linked `-lm`, even for an unused import or constants only. This enlarged
generated C and imposed a native library dependency unrelated to the program's
operations.

## 19. A4 capability architecture

Semantic analysis records `math_core` and `math_decimal` capabilities.
Codegen emits the core runtime for integer/status operations, emits decimal
helpers only for decimal operations, emits nothing for unused imports or
constants only, and links `-lm` only when decimal helpers are present.

## 20. A4 runtime emission evidence

| Program | Generated C | Math core | Decimal helpers | `<math.h>` |
|---|---:|---|---|---|
| No specialized module | 25,739 | no | no | no |
| Unused math import | 25,747 | no | no | no |
| Constants only | 25,766 | no | no | no |
| Integer math | 28,492 | yes | no | no |
| Decimal math | 35,693 | yes | yes | yes |
| Advanced integer | 29,351 | yes | no | no |

## 21. A5 numerical reference gap

DO023 numerical evidence relied on formatted output and the same native library
family under test, which could not expose binary32 rounding disagreements. An
independent, bit-exact reference was required.

## 22. A5 high-precision fixture design

`tests/research/do024_math_reference.py` computes references with Python
`decimal` precision 80 and `ROUND_HALF_EVEN`, rounds directly to binary32
without a binary64 double-rounding stage, and records explicit input and
expected bit patterns. `do024_math_reference_fixtures.tsv` stores operation,
input bits, second input bits, expected bits, status and provenance.

## 23. A5 fixture validation

The fixture validator checks coverage and format. The generator is a
development-only tool; no arbitrary-precision dependency enters the compiler or
runtime. Residual risk: not every theoretical rounding boundary is enumerated;
the E/C17 tolerance tests remain the runtime verification layer.

## 24. A6 documentation header defect

E examples in the mathematical contract used traditional `<math.h>` instead of
the E module form. The examples were not executable, so the documentation suite
could not detect the drift.

## 25. A6 contract example repair

E examples now use `#include<math.eh>`; traditional C17 examples keep
`<math.h>`. `examples/contracts/math_contract_en.e`, `math_contract_fr.e` and
`math_contract_advanced_en.e` are manifest-owned and marker-verified. The
documentation suite validates complete architecture-contract examples.

## 26. A7 benchmark evidence

`DO024_BENCHMARKS.md` records paired measurements for file reading, file
writing, standard input, mathematical microbenchmarks, registry scalability,
compiler check/translate/build, generated C size, executable size and native
call overhead. Measurements are local macOS indicators, not cross-platform
guarantees.

## 27. A7 read-delivery optimization

The beginner reader delivers 64 KiB chunks and advances a buffer offset instead
of moving retained bytes on every delivery. Recovery, transactional commit,
UTF-8 validation and EOF behavior remain green. Controlled beginner read
throughput rose from 167.1 to 680.9 MiB/s while preserving the read contract.

## 28. A8 DO023 report reconciliation

`DO023_REPORT_RECONCILIATION.md` records final DO023 commit `a7f8520`, final CI
`49155557083`, the historical report commit/CI and the actual final counts. The
historical report is preserved; the subsequent evidence commit is explicitly
reconciled rather than rewritten.

## 29. Stage A/B acceptance evidence

| Item | Evidence |
|---|---|
| Pointer reassignment | ADR-122, `E-T0105`, semantic tests |
| Nested forwarding | recursive normalization, EN/FR tests |
| Signed zero | ADR-132, C17 harness, TSV bits |
| Selective runtime | ADR-123, codegen tests, size table |
| Numerical fixtures | generator, TSV, validator |
| Documentation headers | contract examples, docs suite |
| Benchmarks | `DO024_BENCHMARKS.md` |
| Report reconciliation | `DO023_REPORT_RECONCILIATION.md` |

## 30. Runtime safety consolidation

Stage B preserved the DO023 runtime contracts: checked integer arithmetic,
pointer provenance, file/read recovery, registry accounting, allocation failure
behavior and debug/release parity. The full workspace suite remained green
through Stage A/B and the interoperability implementation.

## 31. Compatibility consequences

Two intentional changes alter previously accepted behavior: output parameters
that are reassigned or have their address taken are rejected, and `MathPow`
now follows IEEE signed zero. Both were approved before implementation. No
other public syntax, diagnostic, runtime representation or CLI behavior was
removed.

## 32. Gate A/B exact-commit CI

Stage A/B and the Gate C package commit `c6ce1b3` ran CI `49485586974`, green
on Ubuntu, macOS and Windows. Stage A/B evidence was then recorded at
`8b15f43` under CI `49486138405`, also green.

## 33. Gate C decision package

`C_INTEROPERABILITY_CONTRACT_DO024.md` proposed exact syntax, ABI mapping,
pointer/string/ownership disposition, aliases, headers, CLI options, platform
matrix, call semantics, diagnostics, signed-zero correction, examples and
deferred features. ADR-126–132 record the individual decisions.

## 34. Gate C explicit owner approval

The owner checked all thirteen approval boxes: syntax, type mapping, boolean
policy, scalar-only boundary, aliases, headers and limitations, CLI names and
behavior, path/library validation, calling convention, evaluation/side-effect
rules, diagnostics, trust/ownership, signed-zero correction, compatibility and
deferred features. The contract is frozen for DO024.

## 35. Approved external declaration syntax

English `extern "C" { function integer doubler(integer value); }`; French
`externe "C" { fonction entier doubler(entier valeur); }`. The block contains
declarations only. `symbol "native_name"` and `symbole "nom_natif"` are
optional aliases. The ABI string must be exactly `"C"`.

## 36. External block placement rules

Blocks are top-level only, non-empty and declaration-only. Local blocks, nested
declarations, function bodies, statements inside the block and other ABI strings
are rejected by the parser.

## 37. Optional symbol aliases

The default native symbol is the E function name unchanged and case-sensitive.
The alias must match `[A-Za-z_][A-Za-z0-9_]*`. Generated E-side identifiers are
prefixed to avoid collisions with runtime and user names.

## 38. Approved scalar ABI mapping

| E type | C17 type | Width/representation |
|---|---|---|
| `integer` | `int32_t` | fixed 32-bit signed |
| `long` | `int64_t` | fixed 64-bit signed |
| `decimal` | `float` | IEEE binary32 |
| `boolean` | `bool` | C17 `_Bool`, strict true/false |
| `void` | `void` | return only |

Native C `long`, `int`, `double` and `size_t` are not assumed to match E types.

## 39. Boolean ABI policy

Only C17 `bool`/`_Bool` is accepted. Integer-based boolean conventions, bitfields
and packed flags are deferred. E `true`/`false` map to the C boolean values
without implicit integer conversion.

## 40. Scalar-only boundary

Pointers, native strings, owned text, arrays, structures, unions, callbacks,
function pointers, variadics, vectors and aggregates by value are rejected in
the initial ABI. `E-T0106` reports the unsupported type at the declaration.
No E-owned file, string, collection or registry descriptor is exposed.

## 41. Deferred native capabilities

Deferred: C++, general C header parsing, binding generation, unrestricted or
typed native pointers, native strings, struct-by-value, embedded C, runtime
dynamic loading, general FFI, packages, OOP and automatic memory management.
Each requires a separate approved contract.

## 42. Trust and ownership boundary

Native C executes with full process privileges and can corrupt memory, terminate
the process or perform arbitrary OS operations. EC does not sandbox native code
and does not claim memory safety across the boundary. No allocation,
deallocation, ownership transfer, copy, GC or resource destruction crosses
implicitly. Native allocations are not releasable through E memory operations.

## 43. Header verification strategy

`--native-header PATH` emits `#include "PATH"` before generated external
declarations so the C compiler checks conflicting prototypes. EC does not parse
C headers or preprocess arbitrary C. Successful linking alone does not prove
signature compatibility; trusted headers or native source/ABI evidence are
required for that claim.

## 44. External call semantics

Arguments evaluate left-to-right exactly once. Calls are impure and
side-effecting: no constant folding, dead-call elimination or reordering across
observable effects. Return representation must match the approved mapping; no
implicit truncation, widening or pointer reinterpretation. Calls may appear in
expressions, loops and conditions under existing statement rules.

## 45. External diagnostics model

Parser: `E-P0114` invalid ABI, `E-P0115` expected declaration, `E-P0116`
body not allowed, `E-P0117` alias string expected. Semantic: `E-T0106`
unsupported ABI type, `E-T0107` duplicate declaration, `E-T0108` invalid alias,
`E-T0109` empty block, `E-T0112` conflicting signature across modules.
`E-T0105` remains the output-parameter restriction.

## 46. Gate C contract freeze

The approved contract is the sole source of truth for DO024 native
interoperability. No unapproved syntax, ABI type, calling convention, CLI
option, library behavior or ownership rule was added during implementation.

## 47. Lexer contextual keywords

`externe`/`extern` are contextual identifiers, not reserved tokens. The lexer
registry records one contextual global identity and leaves the words usable as
ordinary identifiers elsewhere. Token-keyword counts remain 43 with 21 reserved
keywords; lexical tests and bilingual parity pass.

## 48. Parser external block grammar

At top level, an identifier whose source text is the active language's
`extern`/`externe` word followed by a string literal is parsed as an external
block. The parser validates the `"C"` ABI string, requires at least one
declaration, accepts only `function`/`fonction` declarations, rejects bodies and
requires a string after `symbol`/`symbole`.

## 49. AST representation

`ExternalBlock` and `ExternalFunctionDecl` preserve the E name, native alias,
parameter types, return type and source spans. Canonical printing and
bilingual-parity paths were extended so external declarations survive
formatter, canonicalization and parity tests without semantic drift.

## 50. Parser diagnostics

`external_declarations_parse_bilingually_with_aliases` covers English, French,
aliases, multiple declarations and scalar types.
`external_declarations_reject_bodies_and_invalid_abi_or_alias` covers bodies,
invalid ABI strings, missing alias strings and malformed declarations with
`E-P0114`–`E-P0117`.

## 51. Semantic external declarations

External functions are registered as declarations with a native symbol,
parameter list, return type and source index. They participate in name
resolution and call checking like ordinary functions but carry no E body.
Redeclaration rules distinguish compatible duplicates from conflicts.

## 52. Duplicate and conflict detection

Identical repeated declarations are accepted only when their signatures agree.
`E-T0107` reports duplicate/conflicting declarations in one unit; `E-T0112`
reports incompatible external signatures across modules. Mixed-language and
modular wrappers verify the module path.

## 53. ABI type validation

Every parameter and return type is checked against the five approved scalar
types. Pointers, strings, arrays, structures, unions, callbacks, variadics and
other numeric widths produce `E-T0106`. `void` is restricted to the return
position.

## 54. Alias validation

Aliases must be non-empty and match `[A-Za-z_][A-Za-z0-9_]*`. Invalid aliases
produce `E-T0108`. The alias is emitted exactly and is not translated with the
E source language.

## 55. External calls in expressions

Calls are checked for arity, argument types and return type. A `void` call is
allowed only as a statement. Scalar returns participate in the same expression
and conversion rules as ordinary calls. No overload resolution or implicit
numeric widening was added.

## 56. HIR representation

`HirExternalFunction` records symbol, E name, native symbol, parameters, return
type, span and source index. `ExternalCall` records the resolved external
function and argument expressions. HIR keeps external declarations separate from
ordinary function definitions so codegen can emit declarations without bodies.

## 57. Module-aware external signatures

External declarations are collected per program after module linking. The same
native symbol may be declared in different modules only with compatible
signatures; calls resolve to the canonical declaration. Mixed-language and
reverse-module tests exercise both directions.

## 58. Generated declaration emission

Generated C emits `#include` directives for requested native headers before
`extern` declarations. Declarations use fixed-width C types and the native
symbol, for example `extern int32_t doubler(int32_t);`. No C header parsing or
prototype synthesis beyond the approved mapping occurs.

## 59. Generated call emission

Calls use the native symbol directly with typed argument temporaries where
needed. No generated wrapper, callback trampoline, dynamic lookup or ownership
shim is inserted. The call site remains an ordinary C function call under the
platform-default convention.

## 60. Argument evaluation order

Arguments are lowered to temporaries in left-to-right source order and each is
evaluated exactly once before the call. The evaluation-order test uses
side-effecting E helpers and a native counter to prove order and single
evaluation.

## 61. Side-effect and optimization rules

External calls are impure. They are not constant-folded even with literal
arguments, not removed when the return value is unused, and not reordered across
observable E or native effects. Existing pure runtime helpers keep their
separate treatment.

## 62. Return-value representation

Returns are assigned directly from the C call to the mapped E representation:
`int32_t`, `int64_t`, `float`, `bool` or `void`. No pointer reinterpretation,
truncation or widening is implicit. Display formatting follows existing E rules,
including `vrai`/`false` language output.

## 63. Source mapping

External call sites retain their E source spans in generated diagnostics and
runtime source maps. Native compiler and linker failures preserve the failing
command context where useful without exposing shell strings.

## 64. Runtime selection integration

External declarations do not select mathematical, file, string or memory
runtimes. A program with only scalar external calls emits no math runtime and
links no `-lm`. The A4 capability selection remains independent of the ABI.

## 65. C17 portability

Generated C includes `stdint.h`, `stddef.h`, `stdio.h`, `stdlib.h`, `stdbool.h`,
`inttypes.h`, `limits.h` and `float.h` as needed, and `string.h` only for the
runtime families that require it. External declarations rely only on the
approved fixed-width types and C17 `bool`.

## 66. CLI option surface

```text
--c-source PATH            native C source, repeatable
--native-header PATH       generated-C include for signature checking, repeatable
--native-include DIR       native header search directory, repeatable
--native-library NAME      link NAME; Unix -lNAME, MSVC NAME.lib, repeatable
--native-library-path DIR  library search directory, repeatable
```

`check` accepts no native build options. `translate` accepts only
`--native-header`. `build` and `run` accept the full set.

## 67. CLI validation rules

Sources and headers must be existing files; include and library directories must
be existing directories. Library names are restricted to
`[A-Za-z0-9_.+-]+`, must be non-empty and must not start with `-`. Arguments are
passed as structured arrays, never shell strings. No arbitrary native flag
passthrough, dependency download or runtime dynamic loading exists.

## 68. `check` behavior

`ec check` validates E declarations and semantics only. Native build options are
not accepted by its parser, so a check cannot accidentally compile or link
native code. External declarations and calls are still fully name- and
type-checked.

## 69. `translate` behavior

`ec translate --to c` emits native header includes, external declarations and
call sites, but does not compile native sources or link libraries. Passing
sources, libraries or library paths is a controlled usage error. This keeps
translation reproducible without a native toolchain.

## 70. `build` behavior

`ec build` generates one C17 translation unit, compiles it with the native E
sources, adds include directories, compiles and links static or shared native
inputs, and produces the executable. Debug and release profiles remain
available. `--keep-c` preserves the generated source.

## 71. `run` behavior

`ec run` builds into a temporary workspace and executes the result, forwarding
the program exit status. Native sources and headers are accepted. The execution
test covers scalar calls and confirms the expected stdout.

## 72. Native source compilation

Native `--c-source` files are compiled with the same C17 toolchain policy as the
generated unit, using structured argument arrays. Missing or non-file sources
are rejected before invocation. The static-library test compiles an object and
archives it explicitly.

## 73. Native include paths

`--native-include` directories are passed to the native compiler and are
required to exist. Header paths are validated and emitted with forward slashes;
relative paths are resolved against the invocation directory so the generated C
does not depend on the build process's working directory.

## 74. Static library linking

Unix uses `-L<dir> -l<name>`; MSVC resolves a `.lib` candidate in the first
library search directory and passes the explicit file to the linker. The
fixture builds `doubler.lib` with `lib.exe` and verifies the archive exists
before linking.

## 75. MSVC library handling

Windows CI exposed two issues: `lib` could resolve to a non-MSVC tool, and a
`.lib` passed bare could fail LIBPATH resolution. The fixture now invokes
`lib.exe`, and the toolchain forms an explicit path in the supplied library
directory. Both corrections are committed and verified by the Windows job.

## 76. Path normalization

Native header include paths use absolute forward-slash text and strip the
Windows extended-path prefix `//?/`. Source, include and library directories are
normalized against the invocation directory before toolchain invocation. This
fixed MSVC include and static-library failures without changing the approved CLI.

## 77. Build security

The implementation never interpolates user values into a shell command. Library
names cannot begin with `-`, preventing option injection. Control characters,
NUL and ambiguous values are rejected by structured parsing. There is no
arbitrary flag passthrough and no network fetch.

## 78. Native build diagnostics

Missing sources/headers/directories, invalid library names, conflicting native
headers, missing symbols and missing libraries produce controlled nonzero
failures with the failing input identified. Native compiler output is preserved
where useful. Successful link alone is not presented as signature proof.

## 79. English native references

`examples/en/native_scalar.e` declares integer, long, decimal, boolean and void
functions with aliases and prints `42`, `42`, `10.5`, `true`. It is executed by
`native_references.rs` with `examples/native/scalar.c` and `scalar.h`.

## 80. French native references

`examples/fr/natif_scalaire.e` mirrors the English program with `externe "C"`,
`fonction`, `entier`, `booleen`, `vide`, `symbole` and French output `vrai`.
Expected output is `42`, `42`, `10.5`, `vrai`.

## 81. Mixed-language references

`examples/modular/mixed/native_interop/main.e` imports a French module and calls
a native scalar function through the module boundary. The reference runner
builds and executes it with the native fixture.

## 82. Reverse mixed-language references

`examples/modular/mixed/native_interop_reverse/principal.e` exercises the
reverse direction: a French entry module over an English module exposing the
native declaration. Both directions produce `42`.

## 83. Traditional C17 reference

`examples/reference/c17/native_scalar.c` declares the same prototypes with
fixed-width types and calls them directly. It is part of the 33-program C17
suite and proves the fixture ABI independently of the E compiler.

## 84. Native scalar program

`tests/native/sanitizer_native_interop.e` and `.c` exercise integer calls, a
stateful void call and a total query. Expected output is `42` then `1`, and the
pair is compiled under ASan/UBSan by `scripts/sanitizers.sh`.

## 85. Native test suite

`compiler/cli/tests/native_interop.rs` contains seven tests: bilingual scalar
calls, controlled dependency/header failures, static-library linking, mixed and
reverse modules, evaluation order/side effects, check/translate behavior and
`run` support. `native_references.rs` adds the canonical reference test.

## 86. Negative dependency tests

The suite covers missing native source, missing header, missing include
directory, conflicting header prototype, missing symbol, missing library,
invalid library name, invalid directory and unsupported pointer ABI. Failures
are nonzero and controlled; no test accepts an unchecked link as proof.

## 87. Evaluation-order test

`external_calls_preserve_evaluation_order_and_side_effects` uses E helper calls
that append to an observable sequence and a native function that records its
argument. It proves left-to-right order, exactly-once evaluation and that an
unused external call is not eliminated.

## 88. Sanitizer coverage

`scripts/sanitizers.sh` compiles the native scalar program with ASan/UBSan and
the generated C, runs it and diffs the expected output. The existing math,
overflow and runtime sanitizer checks remain. The sanitizer script passed
locally after the interoperability changes.

## 89. Cross-platform compiler matrix

The CI matrix covers Ubuntu, macOS and Windows with the workspace's native
toolchain policy. Local verification used macOS arm64 with Apple clang 21.0.0,
Rust/Cargo 1.100.1. Linux and Windows are verified by exact-commit CI rather
than inferred from macOS.

## 90. Windows verification

The Windows job exercises the full workspace suite, including native header
normalization, `lib.exe` archive creation, explicit `.lib` linking and the
sanitizer-independent scalar tests. The linking corrections in sections 73–76
exist specifically because earlier Windows runs exposed platform differences.

## 91. Test-count reconciliation

678 workspace tests pass: 38 CLI integration, 11 CLI unit, 8 modular audit, 1
C17 reference test over 33 programs, 10 documentation, 1 ELib runtime, 2
file-module, 5 file-writing, 8 file-resource, 5 dynamic-string, 6 file-reading,
5 standard-input, 3 dynamic-text-writing, 5 mathematical integration, 1
math-runtime fault, 1 math-reference fixture, 7 native interoperability, 1
native reference, 1 string-runtime fault, 1 file-runtime fault, 1 input-runtime
fault, 1 collection fault, 1 extended-memory fault, 2 memory-module, 1
memory-runtime fault, 1 linked-list fault, 134 native execution, 44 codegen, 12
diagnostics, 80 lexer, 5 lexer parity, 52 parser, 9 parser parity, 205 semantic
and 10 type-table tests.

## 92. Documentation reconciliation

Executable documentation now has 63 entries; the three architecture-contract
math examples were added to the manifest. Language specification, keyword
reference, grammar, type system, project status, roadmap, changelog, audit
dispositions, integration plan, benchmarks and Gate H verification describe the
implemented scalar ABI. Native references are recorded as executable sources
rather than duplicated unverified markdown programs.

## 93. Performance methodology

Benchmarks use release builds, warm local page cache, median of five runs and
process startup included. Raw C comparisons use the same compiler and
optimization settings but omit E validation. Results are local macOS indicators,
not cross-platform guarantees.

## 94. Native call performance

5,000,000 calls to `addone(integer)` returning `value + 1`:

| Workload | Median |
|---|---:|
| Direct C17 | 0.0056 s |
| Ordinary E function | 0.0060 s |
| E external C function | 0.0114 s |

The external path adds typed argument temporaries and a direct C call.
Measured overhead is about 5.8 ms over 5M calls (~1.16 ns/call) versus the
ordinary E function in this workload.

## 95. Generated C and executable size

External scalar program: 25,822 bytes of generated C and a 34,360-byte release
executable. Ordinary E equivalent: 26,384 bytes and 34,424 bytes. Direct C:
33,432 bytes. The external path does not enlarge the program relative to the
ordinary E equivalent in this fixture.

## 96. Benchmark limitations

Cross-platform throughput, cold-cache behavior, shared-library loading and
long-running native interaction were not benchmarked. The registry remains
linear by design; no redesign was approved. Native call overhead is measured for
one simple scalar function, not for every ABI shape.

## 97. Local quality evidence

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, 678 tests |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS with ASan/UBSan |
| Documentation suite | PASS, 63 entries |
| C17 references | PASS, 33 programs |

## 98. Exact-commit CI evidence

Stage A/B `c6ce1b3` / `49485586974`; Stage A/B evidence `8b15f43` /
`49486138405`; interoperability implementation `b95d92f` / `49499527357`
(Windows linking failure, corrected); path normalization `e7c9cf7` /
`49500329987` (MSRV lint failure, corrected); MSRV-safe resolution `1afe587` /
`49500844116` (Windows static-library fixture, corrected); invocation-relative
paths `c7fb586` / `49501754861` (Windows archive tool, corrected); `lib.exe`
fixture `83351cd` / `49502537260` (Windows LIBPATH, corrected); explicit `.lib`
`4bd3875` / `49503374195` (Windows library path, corrected); `3796e55` / `49583048677`
(Windows static-library fixture still mismatched, corrected); final
implementation head `719b442` / `49584584637`, **green on Ubuntu, macOS and
Windows**. No failed run is presented as passing.

## 99. Failed attempts and corrections

The first interoperability push failed Windows because canonicalized header
paths used backslashes MSVC did not resolve. Replacing `std::path::absolute`
with `current_dir().join` restored the Rust 1.75 MSRV. The static-library test
then failed because `lib` resolved to a non-MSVC tool; `lib.exe` fixed creation.
A bare `.lib` name still failed LIBPATH resolution; an explicit path in the
library directory fixed linking. No failure was bypassed by weakening a test.

## 100. Known limitations and deferred work

Native code is trusted and unsandboxed. Only scalar calls are supported;
pointers, strings, callbacks, variadics, aggregates, ownership transfer, C++,
dynamic loading and general FFI are deferred. Header verification relies on a
trusted C compiler and headers; EC does not parse C. Cross-platform benchmarks
and long-running native interaction are not covered. Independent review and
explicit merge/release authorization remain.

## 101. Final acceptance and review request

- [x] Eight DO023 findings resolved or dispositioned.
- [x] Runtime safety and read-performance consolidation verified.
- [x] Gate C owner approval recorded and frozen.
- [x] Scalar external declarations, ABI, aliases, headers and linking implemented.
- [x] Side-effect, evaluation-order and negative-path behavior tested.
- [x] Bilingual, mixed, reverse and C17 references pass locally.
- [x] fmt, clippy, 678 tests, build and sanitizers pass locally.
- [x] Exact-commit CI green on Ubuntu, macOS and Windows at `719b442`.
- [ ] Independent review and explicit merge/tag/release authorization.

Review should verify baseline ancestry, the eight dispositions, the frozen ABI
mapping, parser/semantic rejection paths, CLI security, Windows linking, call
semantics, references, sanitizers, CI evidence and the absence of unapproved
features. No merge, tag, release, force-push, branch deletion or DO025 action is
authorized by this report.
