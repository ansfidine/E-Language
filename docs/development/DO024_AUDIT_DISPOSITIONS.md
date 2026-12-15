# DO024 — DO023 Audit Dispositions

**Baseline:** `a7f852089cb16bd56a46e034f4e238d3e9f911ab`
**Branch:** `feature/do024-c-interoperability`
**Scope:** eight independent DO023 findings, Stage A.

Each finding records observation, affected source, reproduction/classification,
root cause, correction/disposition, tests, compatibility and remaining limits.

## A1 — Writable-output parameter reassignment

**Classification:** confirmed high-priority safety gap.

**Affected source:** `compiler/semantic/src/analyzer.rs` output-parameter
propagation and assignment/address analysis.

**Reproduction:** a function parameter is used as a file/math output, then
reassigned to null or a heap pointer before the output call. DO023 marked the
parameter as an output and accepted the caller's direct address, but did not
check that the parameter retained that address. A direct C/E fixture with
`p = null` or `p = MemoryAllocate(...)` reproduces the bypass.

**Root cause:** symbol-identity provenance was assumed immutable; assignments to
an output parameter and taking its address were not tracked.

**Correction:** ADR-122. The analyzer records direct/indirect parameter writes and
address-taking, then rejects any function where a parameter classified as a
writable output is reassigned or has its address taken (`E-T0105`). Direct
addresses and nested approved forwarding remain supported. Runtime null guards
remain defensive.

**Tests:** `writable_output_parameter_reassignment_and_escape_are_rejected`
covers direct null, heap assignment, conditional assignment, address escape,
French and valid nested forwarding. Existing modular forwarding tests remain.

**Compatibility:** previously accepted functions that reassign output parameters
are now compile-time rejected. This is an approved safety restriction; valid
direct/forwarded programs are unchanged.

**Residual:** general pointer aliasing/arithmetic provenance remains outside the
model.

## A2 — Nested parenthesized forwarding

**Classification:** confirmed propagation inconsistency.

**Affected source:** `validate_output_parameter_forwarding` and
`forwarded_parameter_symbol`.

**Reproduction:** three or more nested parentheses around a forwarded output
parameter were normalized by direct validation but not by propagation, leaving
the caller parameter unmarked.

**Correction:** recursive `forwarded_parameter_symbol` normalization is shared by
propagation; direct and argument validation remain recursive. No checks were
weakened.

**Tests:** `nested_parenthesized_output_forwarding_is_equivalent` covers multiple
levels in English and French; existing nested forwarding remains green.

## A3 — Mathematical signed-zero contract

**Classification:** confirmed contract discrepancy; correction pending Gate C.

**Affected source:** `MATH_API_CONTRACT_DO023.md`, `ec_math_try_pow` and
`powf` delegation.

**Reproduction:** `MathTryPow(-0.0, 3.0, &out)` currently returns success with
`-0` (`0x80000000`). DO023's table said a zero base with positive exponent
returns `+0`.

**Correction proposal:** adopt IEEE-compatible signed-zero behavior:
`(-0)^odd positive = -0`, `(-0)^even positive = +0`, `+0^positive = +0`.
The exact public correction is included in the Gate C owner package and is not
implemented until explicit approval.

**Tests pending approval:** exponentiation matrix including signed zero,
positive/even/odd/nonintegral exponents, zero exponent, negative exponent,
underflow, overflow and beginner/advanced parity. The high-precision fixture file
records the current contract discrepancy.

## A4 — Selective mathematical runtime emission

**Classification:** confirmed unnecessary runtime/library emission.

**Affected source:** `compiler/codegen/src/lib.rs` and `runtime.rs`.

**Before:** any `math.eh` import emitted the entire math runtime and linked `-lm`,
even for an unused import or constants only.

**Correction:** ADR-123. Semantic analysis records core and decimal math
capabilities. Codegen emits the core only for integer/status operations, emits
decimal helpers only for decimal operations, emits no math runtime for unused
imports/constants, and links `-lm` only for decimal helpers. Unrelated ELib
runtimes remain unselected.

**Verification:** `math_selects_math_runtime_and_native_library` covers unused,
constants-only, integer-only, advanced-integer and decimal programs. Generated C
sizes: no module 25,739; unused math 25,747; constants 25,766; integer 28,492;
decimal 35,693; advanced integer 29,351. Integer/constants/unused have no
`#include <math.h>` and no `m` link dependency.

## A5 — Numerical reference precision

**Classification:** confirmed evidence gap.

**Affected source:** DO023 numerical tests and report references.

**Correction:** `tests/research/do024_math_reference.py` generates independently
computed references with Python `decimal` precision 80, `ROUND_HALF_EVEN`, direct
binary32 rounding (no binary64 double-rounding), and explicit input/expected bit
patterns. `do024_math_reference_fixtures.tsv` records operation, input bits,
second input bits, expected bits, status and provenance. The fixture validator
checks coverage and format. This is a development-only tool; no arbitrary
precision dependency enters the compiler.

**Residual:** not every theoretical rounding boundary is enumerated; existing
E/C17 tolerance tests remain the runtime verification layer.

## A6 — Documentation header inconsistency

**Classification:** confirmed documentation defect.

**Affected source:** `docs/architecture/MATH_API_CONTRACT_DO023.md` E examples.

**Correction:** E examples now use `#include<math.eh>`; traditional C17 examples
continue to use `<math.h>`. Canonical executable files
`examples/contracts/math_contract_en.e`, `math_contract_fr.e` and
`math_contract_advanced_en.e` are manifest-owned and marker-verified. The docs
suite now validates complete architecture-contract examples rather than leaving
them unexecuted.

**Tests:** documentation manifest/markers and the three contract examples are
part of the 63-entry executable documentation suite.

## A7 — Benchmark evidence

**Classification:** evidence gap, not a correctness defect.

**Correction:** `DO024_BENCHMARKS.md` records paired DO023/DO024 measurements for
file reading, writing, input, mathematical microbenchmarks, registry scalability,
compiler check/translate/build, generated C size and executable size. The safe
read-delivery optimization removes per-delivery buffer movement and raises
beginner read throughput from 167.1 to 680.9 MiB/s in the controlled local
workload while preserving recovery/transactional tests.

**Residual:** measurements are local macOS indicators; cross-platform
throughput and raw C comparisons are separate workloads.

## A8 — Final report reconciliation

**Classification:** confirmed historical evidence gap.

**Correction:** `DO023_REPORT_RECONCILIATION.md` records final DO023 commit
`a7f8520`, final CI `49155557083`, historical report commit/CI, and actual final
counts. The historical report is preserved; the subsequent test-only commit is
explicitly reconciled.

## Gate A/B evidence

| Item | Evidence |
|---|---|
| Pointer reassignment correction | ADR-122, semantic tests |
| Nested forwarding | recursive normalization tests |
| Signed-zero correction | Gate C package, awaiting approval |
| Selective math runtime | ADR-123, codegen tests, sizes above |
| Numerical fixtures | generator and TSV under `tests/research/` |
| Documentation headers | contract examples and manifest |
| Benchmarks | `DO024_BENCHMARKS.md` |
| Report reconciliation | `DO023_REPORT_RECONCILIATION.md` |
| Stage A/B + Gate C package commit | `c6ce1b3` |
| Exact-commit CI | `49485586974` green (Ubuntu/macOS/Windows) |
