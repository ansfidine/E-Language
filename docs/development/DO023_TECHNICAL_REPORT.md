# E Language — DO023 Technical Report
**Development Order:** 023 — runtime safety stabilization and mathematics  
**Branch:** `feature/do023-runtime-math`  
**Baseline:** `6c4ddc61f086c0eb4bf6ecff9ac36c07eb3b7e71`  
**Implementation head:** `d4eeef0`  
**Gate H head:** `3a568ee`  
**Date:** 2026-12-14  
**Status:** Prepared for independent review. No merge, tag or release.

---

## 1. Report identity

This is the DO023 Gate I technical report for E Language / EC (Easy C). It is
prepared for independent architectural and implementation review. It does not
authorize merge, tag, release, publication or DO024.

## 2. Exact baseline SHA

`6c4ddc61f086c0eb4bf6ecff9ac36c07eb3b7e71` on
`feature/do022-file-reading-input`, independently verified before creating
`feature/do023-runtime-math`.

## 3. Final implementation SHA

Gate A/B stabilization: `6882b8b`. Mathematical implementation: `d4eeef0`.
Gate H verification package: `3a568ee`. The final branch head and report CI
evidence are recorded separately in the delivery note.

## 4. Final branch identity

`feature/do023-runtime-math`, created directly from the exact DO022 baseline.
No merge, tag, release, force-push, branch deletion or DO024 work occurred.

## 5. Owner-approved decisions

Gate B/D/F file/input/writing approvals remain binding. DO023 Gate C approved
the `elib.math` contract: fourteen beginner operations, restricted same-type
`integer`/`long`/`decimal` dispatch for Abs/Min/Max, decimal-only other
operations, `MathPi`/`MathE`, five statuses, seven advanced recoverable
operations, E-R0034–0038 beginner diagnostics and numerical tolerances.

## 6. Baseline reconciliation

Baseline was 652 workspace tests, 50 documentation entries, 26 C17 reference
programs, 5 ELib modules and 31 exports. DO023 ends with 663 tests, 60
documentation entries, 32 C17 programs, 6 modules and 52 exports. File status
constants remain 12.

## 7. Scope and non-goals

In scope: the eight runtime-safety findings, writable-output provenance, lossless
read recovery, Windows byte input, read limits/validation/conversions, runtime
stabilization, `elib.math`, references, verification, benchmarks and report.
Out of scope: general overloading/generics/enums, Result/exceptions, binary64,
complex/statistics/matrix libraries, numeric text conversion, numeric input,
public borrowed views, automatic memory management, FFI, packages, OOP and DO024.

## 8. Requirement traceability

| Requirement | Evidence |
|---|---|
| Eight findings addressed | audit dispositions A1–A8 |
| Pointer provenance enforced | ADR-109, semantic tests, runtime C17 harness |
| Lossless read recovery | ADR-110, recovery architecture, fault tests |
| Windows byte input | ADR-111, redirected byte fixtures |
| Limits/validation/conversions | ADR-112/113, boundary tests |
| Approved mathematics | Gate C contract, ADR-115–121 |
| Bilingual/mixed/C17 | 60 docs entries, 32 C17 programs |
| CI/report | exact-commit CI table, this report |

## 9. Eight-finding audit overview

A1 writable-pointer provenance; A2 native-read recovery; A3 allocation-failure
loss; A4 Windows redirected input; A5 beginner limit ordering; A6 destination
validation ordering; A7 contract reconciliation; A8 native size conversion.
Each is recorded with reproduction, correction, tests, limitations and evidence
in `DO023_AUDIT_DISPOSITIONS.md`.

## 10. Writable-pointer provenance reproduction

A `Pointer<long>` parameter could be passed after the caller freed or reallocated
its heap storage; semantic analysis trusted any pointer parameter. Indirect
pointer variables and member/index addresses were also accepted by some output
helpers. The native helper then wrote through stale or unsupported pointers.

## 11. Pointer-provenance architecture

ADR-109 and `WRITABLE_POINTER_PROVENANCE.md` define direct writable addresses or
approved forwarded output parameters. Semantic analysis records output-parameter
use, propagates it through calls to a fixpoint and validates every forwarded
argument. Heap output storage, indirect pointer variables, null, member/index
addresses and unknown provenance are rejected with `E-T0097`.

## 12. Pointer lifetime and forwarding tests

`writable_output_pointer_provenance_is_enforced` covers direct, parenthesized,
nested, French, null, pointer-variable, freed-heap, reallocated-heap and member
cases. Existing file/string/resource tests preserve direct and nested modular
forwarding; runtime null outputs are controlled.

## 13. Compatibility decisions

No public signature changed. Direct addresses and output-parameter forwarding
remain supported. Diagnostic tightening uses `E-T0097`; member/index diagnostics
moved from `E-T0083` to `E-T0097`. The approved output-pointer contract already
described direct addresses/output parameters, so no additional compatibility
approval was required.

## 14. Native read failure reproduction

Chunked reads could deliver a complete prefix and retain only a partial scalar;
a later native failure returned an error while the complete undelivered bytes
were discarded. Retry could silently omit text.

## 15. Lossless read-recovery architecture

ADR-110 and `FILE_READ_RECOVERY_MODEL.md` add a 64 KiB per-resource buffer for
complete undelivered text and incomplete scalars. A call that commits bytes does
not also read native bytes. Destination reservation occurs before commit. Buffer
allocation happens before native consumption.

## 16. Allocation-failure reproduction

A destination reserve/reallocation failure after native consumption could keep
only the trailing UTF-8 leftover, losing complete bytes whose commit failed.
Repeated reallocation failures now retain all buffer bytes; retry succeeds once
and commits them exactly once.

## 17. Pending-data ownership

The open file resource owns the recovery buffer. It is allocated lazily, freed
on close/release, never shared between slots and never transferred to the
destination. Destination content remains caller-owned and transactional.

## 18. Retry semantics

Native read failure, buffer allocation failure and destination reserve failure
preserve the buffer and destination content/length. A later successful read
delivers retained bytes exactly once. A call that commits bytes returns success
and does not perform a same-call native read, avoiding error-after-commit.

## 19. EOF with retained data

`FileEnd` returns true only when native EOF was observed and no retained bytes
remain. Retained bytes keep EOF false. Empty files and zero-byte requests remain
successful distinct states.

## 20. Windows redirected-input investigation

DO022 used CRT `_read` without binary stdin mode. Windows text-mode CRT paths can
translate CRLF and treat `0x1A` as a control/EOF marker. DO023 replaces redirected
input with native `ReadFile`; interactive consoles still use `ReadConsoleW`.
`ERROR_BROKEN_PIPE`/`ERROR_HANDLE_EOF` are treated as EOF for partial final lines.

## 21. Windows byte-level verification

`standard_input.rs` preserves `0x1A`, NUL, LF, CRLF, standalone CR and a CRLF
split at the 4096-byte boundary. These fixtures run in Windows CI; interactive
console behavior remains separately reviewed rather than inferred from redirected
tests.

## 22. Beginner reading limit correction

`read`/`lire` validates its destination before open, checks regular-file size,
bounds each request by remaining logical capacity and uses a four-byte probe for
multibyte boundary cases. Exactly 64 MiB succeeds; one byte or a multibyte scalar
beyond fails without destination replacement.

## 23. Exact-limit behavior

The integration test covers 0, 1, 64 MiB−1, 64 MiB, 64 MiB+1 and multibyte
exact/over-limit sparse files. The exact-limit file succeeds even before EOF is
necessarily observed; the following probe confirms EOF.

## 24. Peak staging-memory analysis

Beginner peak is the 64 MiB logical staged result plus a four-byte probe and the
64 KiB read buffer. Destination replacement frees the previous destination only
after success. This is a logical-limit, not a total-process-memory, guarantee.

## 25. Destination validation ordering

Null/unsupported destination is rejected before open; destination ownership is
validated before staging/open. File output pointers are statically provenance-
checked and runtime null-guarded. The fault harness uses an open counter to prove
a null beginner destination performs no open.

## 26. Contract reconciliation

DO022 history is preserved. A DO023 correction record in
`FILE_READING_CONTRACT_DO022.md` ratifies advanced unbounded reading, the beginner
64 MiB limit, 64 KiB recovery buffer, retry/commit, EOF with retained data and
close/reset behavior. ADR-110/112 are the new records.

## 27. Advanced reading size policy

Advanced `FileRead` has no arbitrary 64 MiB destination cap. It is bounded by
signed 64-bit lengths, checked capacity arithmetic, native `size_t`
representability, available memory and per-call requests. Each call may deliver
from the retained/requested buffer; callers loop.

## 28. Native-size conversion corrections

`ec_size_from_i64` checks nonnegative and `size_t` representability before
conversion. File read uses it for requests; negative/unrepresentable requests
return `FileRequestTooSmall` with completed zero. Memory/string/collection/file
paths were audited; runtime ABI asserts 64-bit `size_t`.

## 29. Arithmetic boundary tests

Direct C17 harness tests cover 0, −1, INT64_MAX representability, negative read
requests, completed zero and destination preservation. Beginner boundary tests
cover 0/1/64 MiB−1/64 MiB/64 MiB+1 and multibyte tails.

## 30. Additional runtime findings

No additional material defect was found beyond the eight findings. Registry
scalability remains a measured tradeoff; general pointer provenance and
interactive-console automation remain limitations, not hidden corrections.

## 31. Gate A acceptance evidence

A1–A8 are corrected or explicitly dispositioned. Permanent tests cover pointer
provenance, native/allocation recovery, Windows bytes, limits, destination order,
contracts and native conversions. Gate A/B commit `6882b8b` passed CI
`49149489803` on Ubuntu, macOS and Windows.

## 32. Gate B stabilization architecture

`DO023_RUNTIME_STABILIZATION.md` records cross-subsystem interaction: memory,
arrays, strings, files, input, output pointers, registries and UTF-8. Resource
state, read-recovery state, registry policy, aliasing, debug/release parity and
compatibility are documented.

## 33. Runtime integration verification

Existing file/string/input/collection/memory tests remain green. New recovery
tests exercise repeated failures and retry. Sanitizers cover file, input, string,
memory, collection and math paths. No subsystem regression was accepted.

## 34. Registry policy

The linear file/string registries remain. DO023 adds one 64 KiB buffer per open
read resource; no redesign was authorized. Lookup/allocation/release/memory
overhead remain governed by the DO022 measurements and the Gate H comparisons.

## 35. Strict aliasing verification

The DO021/DO022 `void *` allocation-output correction remains. File and string
fault harnesses compile with `-O3 -fstrict-aliasing`; sanitizers pass. New math
runtime uses scalar values and no pointer-to-pointer aliasing casts.

## 36. Debug and release parity

Ownership, allocation identity, resource identity, logical length, output
provenance, UTF-8, native arithmetic and math domain/range checks remain active
in release. Debug-only leak/close reports are diagnostic, not cleanup.

## 37. Gate B acceptance evidence

Gate B is integrated in `6882b8b`: local fmt/clippy/tests/build/sanitizers pass;
exact-commit CI `49149489803` is green. Compatibility policy is documented in
ADR-114.

## 38. Mathematical module architecture

ADR-115 adds one `elib.math` module with `maths.eh`/`math.eh`, shared beginner and
advanced implementations, schema-v2 metadata and one C17 translation unit. No
separate math compiler/runtime or user overloading exists.

## 39. Gate C owner decision package

`MATH_API_CONTRACT_DO023.md` plus ADR-115–121 froze signatures, dispatch,
constants, statuses, edge cases, tolerances, linkage and deferred features. The
package was committed at `6ada0c3` and CI `49149942612` passed before approval.

## 40. Gate C explicit owner approval

The project owner explicitly approved the recommended Gate C contract. Approval
is recorded in the contract's checked decision list and this report; no
mathematical public implementation began before it.

## 41. Approved bilingual vocabulary

The fourteen beginner names and seven advanced names are implemented exactly:
MathAbsolu/Abs, Minimum/Min, Maximum/Max, Puissance/Pow, Racine/Sqrt,
Arrondir/Round, Plancher/Floor, Plafond/Ceil, Sinus/Sin, Cosinus/Cos,
Tangente/Tan, Logarithme/Log, Logarithme10/Log10, Exponentielle/Exp; advanced
Essayer variants/Try variants.

## 42. Approved numeric signatures

Abs/Min/Max accept same-type integer, long or decimal and return same type.
Pow is (decimal,decimal)->decimal. Sqrt/round/floor/ceil/sin/cos/tan/log/log10/
exp are decimal->decimal. TryAbs accepts numeric plus matching output pointer;
TryPow takes two decimals plus decimal output; other Try operations take one
decimal plus decimal output.

## 43. Numeric dispatch architecture

Only Abs/Min/Max/TryAbs use compiler-known numeric dispatch. Metadata uses
`numeric`/`pointer<numeric>` tokens; semantic resolution enforces same-type
operands. No general function overloading, user overloads or generics is added.

## 44. Mixed-type behavior

Mixed numeric types are rejected (`E-T0002`). Integer literals remain integer;
decimal literals use decimal-point syntax and are typed decimal in the restricted
math context. Long requires an existing long value or explicit conversion. No
implicit widening is added.

## 45. Mathematical constants

`MathPi`/`MathE` are immutable decimal constants with binary32 bits `0x40490FDB`
and `0x402DF854`. They are emitted as fixed decimal float literals; tests verify
their binary32 values and read-only status.

## 46. Beginner mathematical interface

Beginner operations return direct values. Integer min abs, domain, overflow,
pole and invalid-operand/result failures produce controlled E-R0034–E-R0038
diagnostics; they never silently return an unapproved invalid value.

## 47. Advanced mathematical interface

Seven advanced operations return `MathStatus` and use validated output pointers.
Success commits the result; recoverable failure preserves the previous output.
TryAbs handles signed-min overflow; TryPow/TrySqrt/TryTan/TryLog/TryLog10/TryExp
handle domain, pole, overflow and invalid values.

## 48. Mathematical status model

Statuses are Success=0, DomainError=1, Overflow=2, PoleError=3, InvalidValue=4.
The type is restricted int32, comparison is `==`/`!=`, arbitrary integer
construction/truthiness is rejected, and status constants are read-only.

## 49. Advanced output preservation

Advanced outputs are validated by the writable-pointer model. Output is written
only on success; domain/pole/overflow/invalid failures leave the previous value.
The C17 harness verifies integer and decimal output preservation.

## 50. Shared native mathematical core

Beginner wrappers call the same `ec_math_try_*` core used by advanced operations
and map failure statuses to beginner diagnostics. No duplicate numerical
algorithm exists for beginner versus advanced.

## 51. Absolute-value semantics

Integer/long minimum values are detected before negation; beginner reports
E-R0038, advanced returns MathOverflow. Decimal `fabsf` maps negative zero to
positive zero. No native signed overflow is executed.

## 52. Minimum and maximum semantics

Same-type operands only. Equal operands return the first value. Signed-zero
policy: min(-0,+0)=-0; max(-0,+0)=+0. Non-finite operands are rejected. Decimal
helpers use explicit comparisons plus the approved zero policy.

## 53. Exponentiation semantics

Pow validates finite operands. Zero base with negative exponent is a pole;
negative base with nonintegral exponent is domain; NaN/domain from native yields
domain; infinity yields overflow; underflow/subnormal/zero are successful.
0^0=1, and signed-zero results follow native IEEE powf where not overridden.

## 54. Square-root semantics

Positive finite values and positive zero succeed; negative zero succeeds and
preserves its sign; negative finite values are domain; positive subnormals are
valid. Negative infinity is invalid (non-finite). No epsilon workaround exists.

## 55. Rounding semantics

Round uses halfway-away-from-zero (`roundf`): ±2.5 -> ±3. Floor/ceil follow
mathematical floor/ceiling. Results remain decimal; no implicit integer
conversion. Finite operands only; non-finite is invalid.

## 56. Trigonometric semantics

Sin/cos/tan use radians. `MathPi` is approximate, so sin(pi) need not be exactly
zero; residuals are not silently rounded. Sin/cos/tan of finite values are
bounded/checked; non-finite operands are invalid.

## 57. Tangent near-pole behavior

No arbitrary epsilon pole band is introduced. A finite argument near pi/2 is
evaluated by `tanf`; only a non-finite/invalid result is classified as
overflow/domain. The numerical test asserts tan(pi/2) is not a domain error.

## 58. Natural logarithm semantics

Positive finite values succeed; one returns zero; positive zero is a pole;
negative zero and negative finite values are domain; positive subnormals
succeed. Native `logf` is supplemented by explicit sign/zero classification.

## 59. Base-10 logarithm semantics

Log10 follows the same domain/pole principles as Log. Exact/near-exact cases
1, 10, 100, 1000, 0.1 and 0.01 are covered by tolerance/reference tests; no
bit-identical cross-library text requirement exists.

## 60. Exponential semantics

Exp(0)=1; positive finite values may overflow; negative values may produce
subnormals or rounded zero, which are successful. `expf(-200)` returns zero
successfully; infinity input is invalid. No underflow status exists.

## 61. Signed-zero behavior

Abs(-0)=+0. Min(-0,+0)=-0 and Max(-0,+0)=+0. Sqrt(-0)=-0. Log(-0) is domain while
Log(+0) is pole. A direct C17 harness checks `signbit` for these cases.

## 62. Non-finite value policy

No NaN/infinity literal or unrestricted propagation is introduced. Math rejects
non-finite operands/results as InvalidValue or beginner E-R0037. Existing
decimal arithmetic behavior outside math is not silently changed.

## 63. Overflow behavior

Finite results outside binary32 range return MathOverflow/beginner E-R0035.
Native infinity from valid finite operands is classified as overflow; native
`ERANGE` alone is not blindly trusted.

## 64. Underflow and subnormal behavior

Valid subnormals and correctly rounded zero are successful IEEE-compatible
results. `exp(-88)` is a valid subnormal; `exp(-200)` and `pow(2,-200)` round to
zero successfully. No distinct underflow status is added.

## 65. Floating-point environment

Default round-to-nearest, exceptions masked, no global fenv mutation, no
FTZ/DAZ requirement. Existing `-ffp-contract=off` is retained; unsafe fast-math
and finite-math-only options are prohibited.

## 66. Native error classification

Explicit finite/domain/result checks drive statuses; `errno`/math_errhandling
may supplement but are not the sole contract. Stale native error state is not
trusted. Native functions are mapped only after approved E-level validation.

## 67. Numerical accuracy policy

Integer/rounding exact; decimal abs/min/max exact with signed-zero policy; sqrt
≤1 ULP; elementary functions ≤4 ULP or relative 2^-20 with absolute floor near
zero; trig ≤8 ULP for moderate arguments with documented degradation for large
finite arguments. No single global epsilon is used.

## 68. Cross-platform numerical differences

GCC, Clang and MSVC may produce different valid transcendental approximations.
Bit identity is not claimed; domains, statuses, output preservation and approved
tolerances are the cross-platform contract. CI verifies compile/run behavior on
all three platforms.

## 69. Native mathematical linkage

The codegen emits the math runtime when `elib.math` is imported and returns `m`
as the native link library; GCC/Clang pass `-lm`, MSVC ignores the library list
and uses its CRT. Unsafe optimization flags are not introduced.

## 70. Runtime capability emission

Math does not add file/string/input/collection runtimes. Generated C sizes are
25,739 bytes with no specialized module, 35,612 with one sqrt and 36,642 with
several decimal operations. Constants/int-only runtime size remains a documented
small over-emission; no unrelated module runtime appears.

## 71. Native C17 implementation

The runtime uses `fabsf`, `fminf`/`fmaxf` equivalents, `powf`, `sqrtf`, `roundf`,
`floorf`, `ceilf`, `sinf`, `cosf`, `tanf`, `logf`, `log10f`, `expf`, with explicit
validation and status mapping. Integer operations use checked host-width
arithmetic and no heap allocation.

## 72. Metadata integration

`elib/math/module.toml` declares 21 exports and a status type. The schema-v2
validator checks canonical identities, bilingual names, arity, `numeric`/
`pointer<numeric>` contracts, return types, runtime capability and implementation
classification. Registry totals are 6 modules / 52 exports.

## 73. Semantic analysis

Math resolution requires `math.eh`/`maths.eh`, validates arity and operand
types, performs restricted numeric dispatch, requires `decimal` for decimal-only
operations, rejects mixed types, validates advanced output pointers and enforces
math constant/status read-only semantics.

## 74. HIR integration

HIR adds `MathConstant`, `MathStatusConstant`, `MathCall` and `MathTryCall`.
Calls carry resolved operation identity and argument HIR. Effect visitors traverse
math arguments; advanced output pointers use the DO023 provenance rules.

## 75. Generated C17

Codegen emits fixed decimal literals, `EC_MATH_STATUS_*` constants, typed
`ec_math_*` calls with source file/line where required, and a `ec_math_status`
ABI. Translation remains one deterministic C17 unit with existing source maps.

## 76. Bilingual diagnostics

Missing math module/type/read-only constants/output pointer errors have French
and English messages (`E-T0100`–`E-T0103`); runtime math errors E-R0034–0038 are
localized. Header mismatch is `E-S0014`.

## 77. Evaluation order

Math arguments are checked/emitted left-to-right and lowered in order. The
advanced output pointer is last in the approved signatures, so no later argument
can invalidate it. Advanced result writes occur only after successful core
evaluation. Existing exactly-once tests remain green.

## 78. Constant-folding disposition

No new public math constant folding was introduced. Literal constants are
emitted as fixed C literals; runtime operations use the shared core. This avoids
changing diagnostics, precision or platform classification. Future folding needs
a separate precision/diagnostic contract.

## 79. Gate D acceptance evidence

The shared math runtime, status ABI, integer/decimal helpers, C17 linkage,
semantic/metadata/HIR/codegen integration and runtime tests are implemented at
`d4eeef0`. Local gates and CI `49154056274` pass.

## 80. Gate E acceptance evidence

All fourteen approved beginner operations execute in English and French with
the expected stable values. Numeric dispatch rejects mixed types; controlled
domain/overflow/pole/abs-min errors are tested.

## 81. Gate F acceptance evidence

All seven approved advanced operations return typed statuses, validate output
provenance, preserve output on failure and commit on success. Beginner/advanced
parity uses the same core; tests cover errors and successful reuse.

## 82. French references

`examples/fr/mathematiques.e`, `geometrie.e`, `trigonometrie.e` and
`mathematiques_avancees.e` are executable, manifest-owned and exact-output
verified.

## 83. English references

`examples/en/mathematics.e`, `geometry.e`, `trigonometry.e` and
`advanced_mathematics.e` are executable, manifest-owned and exact-output
verified.

## 84. Mixed-language references

`examples/modular/mixed/mathematics/` is an English consumer of a French decimal
square module using `MathPuissance`; it executes and produces 9.

## 85. Reverse mixed-language references

`examples/modular/mixed/mathematics_reverse/` is a French consumer of an English
decimal square module using `MathPow`; it executes and produces 16.

## 86. Traditional C17 references

Six new C17 programs cover basic math, geometry, trigonometry, advanced statuses,
and mixed/reverse square values. All 32 C17 references compile and execute with
`-lm` where required.

## 87. Integrated mathematical application

The references combine constants, user functions, structures/arrays where
appropriate, min/max/abs/sqrt, advanced statuses and exact output. Numeric text
conversion is not introduced merely for a report; file output remains separate.

## 88. Numerical reference methodology

Python double-precision `math`/`struct` values rounded to binary32 provide
independent expected values; decimal expected literals are used in E tests.
Integer/rounding values are exact. Tolerance tests use absolute differences near
zero and operation-specific bounds; no expected value is generated solely by the
same native float function under test.

## 89. Numerical tolerance verification

Sqrt/pow/trig/log/exp tolerance tests pass locally. Constants match approved bit
patterns. Underflow/subnormal and pow/log edge cases pass. Tolerances were not
widened merely to obtain green CI; any future failure must be investigated.

## 90. Integer boundary tests

Abs of integer minimum triggers E-R0038; advanced TryAbs returns MathOverflow and
preserves output. Min/max/equal operands and integer dispatch are covered by
semantic and runtime tests. Long min is handled by the same checked helper.

## 91. Decimal boundary tests

Tests cover positive/negative zero, binary32 constants, subnormal results, rounded
zero, largest/smallest representative values, rounding boundaries and finite/
non-finite classifications through E and C17 fixtures.

## 92. Mathematical domain tests

Domain/pole/overflow tests cover sqrt negative, log/log10 zero and negative,
pow negative-base fractional exponent and zero negative exponent, exp overflow,
tan near pole and non-finite invalid values. Statuses and output preservation are
asserted.

## 93. Beginner and advanced parity

Beginner wrappers call the same `ec_math_try_*` core as advanced operations.
Valid results are numerically equivalent; beginner diagnostics correspond to
advanced statuses; no duplicate algorithm exists.

## 94. Fault-injection results

File recovery tests inject native failure, repeated destination allocation
failure, buffer allocation failure, invalid UTF-8 and impossible progress. Math
C17 tests inject invalid/overflow/pole/domain conditions and minimum abs. All
fault paths are deterministic and pass.

## 95. Sanitizer results

ASan/UBSan pass locally for arithmetic, memory, collections, file resources,
file reading, strings, input, dynamic writing and math. Math sanitizer covers
sqrt/pow/round/min signed zero and advanced status/output preservation.

## 96. Runtime recovery regressions

All Gate A/B recovery tests remain. Mathematics did not alter file/input/string/
collection/memory behavior; the full 663-test suite and sanitizer script pass.

## 97. Combined ELib verification

Metadata tests parse all six modules; runtime capability tests cover file,
string, input, math and combinations. Math emits no file/string/input/collection
runtime unless their modules are imported. The combined examples still pass.

## 98. Metadata mutation tests

Authoritative metadata validation checks required fields, canonical/name
uniqueness, argument/return contracts, runtime capabilities and implementation
classification. Math's 21 exports are parsed and validated; malformed generic
metadata cases remain rejected.

## 99. Native compiler matrix

Local: Apple clang. CI: Ubuntu GCC/Clang, macOS Clang, Windows MSVC. Strict C17
warnings-as-errors and `-ffp-contract=off`/`/fp:precise` are used. Math references
and runtime tests pass on all CI platforms.

## 100. Documentation integrity

Documentation markers are validated bidirectionally; manifest paths are
contained; exact stdout/artifacts remain checked. Math adds 10 entries, bringing
the total to 60; 32 C17 programs are verified. No duplicated unverified complete
program is accepted.

## 101. Benchmark methodology

Release builds, warm local caches, medians. Math microbench uses 5,000,000
iterations with a volatile accumulator. I/O uses 20 MiB workloads. Generated C
size is measured from `ec translate`. Compilation and application runtime are
separated. Local macOS results are not cross-platform guarantees.

## 102. Mathematical performance

Median microbench: abs i32 2.98 ns, min i32 2.76, max i32 2.35, abs f32 5.06,
sqrt 2.29, pow 2.17, round 3.40, sin 4.33, log 4.78, exp 3.62 ns/op. Loop and
optimizer effects remain; no safety checks were removed for these figures.

## 103. Equivalent C17 comparisons

C17 reference programs use equivalent validated float operations where the E
contract requires validation; minimal native calls illustrate raw math but are
not claimed as equivalent safety workloads. No general E-versus-C speed claim is
made.

## 104. Runtime stabilization performance

DO023 I/O medians: beginner read 167.1 MiB/s (down from DO022 465.9 due lossless
buffer copying), beginner write 591.6, advanced write 886.3, input 276.4 MiB/s.
The read change is a deliberate safety tradeoff. Full method is in Gate H.

## 105. Registry scalability

The DO022 linear-registry measurements remain governing: 10,000 active strings
≈1,082 ms debug / 494 ms release for the fixed query workload. DO023 does not
redesign the registry; read buffers are per-open-file and bounded.

## 106. Runtime and executable sizes

Generated C: no module 25,739 bytes; one sqrt 35,612; several math operations
36,642. Release executable size was 34,296 bytes for all three local samples
(linker stripping). Math runtime does not pull unrelated module runtimes.

## 107. Numeric text conversion research

`NUMERIC_TEXT_CONVERSION_PROPOSAL.md` records research only. It covers ownership,
allocation failure, parsing completeness, overflow/underflow, locale, scientific
notation, whitespace, NUL and partial input. No public conversion is implemented.

## 108. Borrowed-view research

`BORROWED_TEXT_VIEW_PROPOSAL.md` is updated to require an explicit owner,
lifetime, invalidation and output contract. Public borrowed views remain
deferred; no raw-pointer view was introduced.

## 109. Deferred feature register

Deferred: general overloading/generics/enums, Result/exceptions, binary64,
complex/matrix/statistics/random libraries, numeric formatting/conversion,
numeric input, public borrowed views, automatic memory management, binary file
APIs, general FFI, packages, OOP and DO024.

## 110. Architecture decision records

ADR-109 pointer provenance, ADR-110 lossless recovery, ADR-111 Windows native
input, ADR-112 read size policy, ADR-113 checked native conversion, ADR-114
stabilization compatibility, ADR-115 math module, ADR-116 restricted dispatch,
ADR-117 constants/status, ADR-118 edge cases, ADR-119 numerical model, ADR-120
native linkage, ADR-121 numeric-conversion deferral.

## 111. Local quality evidence

At Gate H: fmt PASS; clippy PASS; 663 tests PASS; build PASS; sanitizers PASS;
documentation 60 entries PASS; C17 32 programs PASS. The working tree is clean
after gate commits.

## 112. Exact-commit CI evidence

A/B `6882b8b` `/49149489803`; C package `6ada0c3` `/49149942612`; math
implementation `d4eeef0` `/49154056274`; Gate H `3a568ee` `/49154501421`.
All quality matrices are Ubuntu/macOS/Windows.

## 113. Failed attempts and corrections

`49148952218` failed Windows standard input because a partial final pipe line
returned `ERROR_BROKEN_PIPE`; `6882b8b` treats broken-pipe/end-of-file as EOF.
Earlier DO022 Gate E also had a Windows harness CRLF assertion, corrected in
`3fc5fce`. No functional regression was hidden by weakening checks.

## 114. Final test-count reconciliation

663 workspace tests: 134 native execution; 38 CLI integration + 11 CLI unit; 8
modular audit; 6 file-reading; 5 standard-input; 3 dynamic-text-writing; 5 math;
1 math-runtime fault; 1 file-runtime fault; 1 input-runtime fault; 1
string-runtime fault; 1 collection fault; 1 extended-memory fault; 2 memory-module;
1 memory-runtime fault; 1 linked-list fault; 43 codegen; 12 diagnostics; 80 lexer;
5 lexer parity; 50 parser; 9 parser parity; 202 semantic; 10 type-table; 10
documentation. Documentation entries 60; C17 programs 32.

## 115. Changed source surfaces

Runtime: file recovery buffer, destination-first validation, Windows native input,
checked size conversion, math runtime. Semantic: provenance fixpoint, math
module/operations/status/constants, metadata dispatch. Type system: MathStatus.
Codegen: math lowering/linkage/runtime. Parser: no new keywords. Tests/docs:
ADRs, contracts, references, sanitizer script.

## 116. Backward compatibility

All DO022 public signatures remain. Existing direct output addresses and
parameter forwarding remain. Valid file/input/string/writing behavior remains.
The compatible tightening rejects heap/indirect/member/index/null/unknown output
provenance with E-T0097. No merge/tag/release occurred.

## 117. Known limitations

General pointer dereference/arithmetic provenance; interactive Windows console
not CI-automated; non-rewindable input failures; identifier-only writer sources;
math constants/int-only runtime over-emission; native transcendental differences;
linear registries; binary file APIs; numeric text conversion; borrowed views;
package/general FFI deferred.

## 118. Remaining owner decisions

Independent review/merge authorization; future pointer-form writer sources;
advanced typed input; borrowed views; numeric text conversion; registry redesign;
and any DO024 scope. None is authorized by this report.

## 119. Final acceptance checklist

- [x] Exact baseline verified.
- [x] Eight findings addressed and tested.
- [x] Runtime stabilization and compatibility recorded.
- [x] Gate C owner approval recorded.
- [x] `elib.math`/headers/14 beginner/7 advanced/constants/statuses implemented.
- [x] Bilingual/mixed/reverse/C17 references verified.
- [x] 663 tests, sanitizers, clippy, fmt, build pass.
- [x] Exact-commit CI green through implementation/Gate H.
- [x] 120-section report prepared; external copy follows.
- [ ] Independent review and explicit merge/release authorization.

## 120. Independent review request

Review should verify baseline ancestry, the eight dispositions, pointer/recovery
edge cases, Windows byte input, beginner limits, math contract-to-code fidelity,
numerical tolerances, references, metadata/runtime selection, CI evidence and
the absence of unauthorized merge/tag/release/DO024 action. This report and the
external Desktop copy are the review package.
