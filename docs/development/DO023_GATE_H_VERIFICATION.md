# DO023 — Gate H Integrated Verification and Benchmarks

**Date:** 2026-12-14
**Branch:** `feature/do023-runtime-math`
**Baseline:** `6c4ddc61f086c0eb4bf6ecff9ac36c07eb3b7e71`
**Gate A/B head:** `6882b8b`
**Gate C package:** `6ada0c3`
**Math implementation head:** `d4eeef0`
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust 1.100.1, Cargo 1.100.1.

## 1. Baseline reconciliation

| Figure | DO022 baseline | DO023 final |
|---|---:|---:|
| Workspace tests | 652 | **663** |
| Executable documentation entries | 50 | **60** |
| Traditional C17 reference programs | 26 | **32** |
| ELib modules | 5 | **6** |
| Registered ELib exports | 31 | **52** |
| File status constants | 12 | **12** |

The workspace test count is the `cargo test --workspace` sum of reported
`test result` passed counts. Native execution, lexer, parser, semantic,
codegen and documentation counts are recorded in `PROJECT_STATUS.md`.

## 2. Local quality gates

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, **663 tests** |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS with ASan/UBSan |
| `documentation_examples` | PASS, 60 entries |
| `c17_references` | PASS, 32 reference programs |

## 3. Exact-commit CI evidence

| Gate | Commit | CI run | Result |
|---|---|---|---|
| A/B runtime stabilization | `6882b8b` | `49149489803` | green Ubuntu/macOS/Windows |
| C mathematical contract | `6ada0c3` | `49149942612` | green |
| D/E/F/G mathematical implementation | `d4eeef0` | `49154056274` | green |
| H verification package | `3a568ee` | `49154501421` | green |

Failed attempt: `49148952218` failed Windows only because redirected stdin's
partial final line produced `ERROR_BROKEN_PIPE`. `6882b8b` classifies
`ERROR_BROKEN_PIPE`/`ERROR_HANDLE_EOF` as EOF; all later runs pass.

## 4. Mathematical runtime tests

| Area | Evidence |
|---|---|
| Beginner operations | `beginner_math_executes_bilingually` |
| Advanced statuses/output preservation | `advanced_math_preserves_output_and_reports_statuses`, `advanced_math_abs_minimum_overflow_preserves_output` |
| Controlled beginner errors | Domain `E-R0034`, overflow `E-R0035`, pole `E-R0036`, signed-min abs `E-R0038` |
| Numerical/edge contracts | `math_numerical_contracts_and_edge_cases_hold` (constants, sqrt/pow/trig/log/exp tolerances, underflow, pow edge cases, log domain/pole, tangent near-pole policy) |
| IEEE/sign-zero direct C17 | `math_runtime_faults.rs` (negative zero abs/min/max, log +/-0, invalid infinity, output preservation) |
| Codegen selection | `math_selects_math_runtime_and_native_library` |
| Metadata/semantics | 6 modules / 52 exports; restricted numeric dispatch and advanced output provenance |

## 5. Documentation and references

60 manifest entries now include basic, geometry, trigonometry, advanced and
mixed/reverse mathematics. 32 C17 reference programs include six new math
programs. Exact-output documentation uses only deterministic stable values;
transcendental tolerances are verified in the dedicated math tests rather than
weakening stdout checks.

## 6. Mathematical microbenchmarks

Method: release C17 harness compiled with `-O2 -ffp-contract=off`, 5,000,000
iterations per operation, volatile accumulator, five runs, median wall time.
These are local microbenchmarks; loop/optimizer effects remain. They are not
cross-platform guarantees.

| Operation | Median | ns/op |
|---|---:|---:|
| Integer abs | 0.0149 s | 2.98 |
| Integer min | 0.0138 s | 2.76 |
| Integer max | 0.0118 s | 2.35 |
| Decimal abs | 0.0253 s | 5.06 |
| Square root | 0.0115 s | 2.29 |
| Power | 0.0109 s | 2.17 |
| Round | 0.0170 s | 3.40 |
| Sine | 0.0216 s | 4.33 |
| Natural log | 0.0239 s | 4.78 |
| Exponential | 0.0181 s | 3.62 |

## 7. Runtime stabilization I/O comparison

Same 20 MiB workloads as DO022 Gate H. Values are medians; run-to-run cache
variation applies.

| Workload | DO022 | DO023 | Note |
|---|---:|---:|---|
| Beginner read | 465.9 MiB/s | 167.1 MiB/s | 64 KiB lossless recovery buffer adds copying/state; safety tradeoff |
| Beginner write | 912.1 MiB/s | 591.6 MiB/s | current local sample |
| Advanced write | 1,043.6 MiB/s | 886.3 MiB/s | current local sample |
| Standard input | 281.9 MiB/s | 276.4 MiB/s | comparable |

## 8. Generated C size

| Program | Generated C bytes |
|---|---:|
| No specialized module | 25,739 |
| Math import, one sqrt | 35,612 |
| Math import, sqrt/pow/sin/log/exp | 36,642 |

The math runtime is selected by module import; it does not add file, string,
input or collection runtimes. All math programs currently link the C17 math
library because the emitted math runtime contains decimal helpers.

## 9. Numerical reference methodology

Reference values are generated independently with Python double-precision
`math`/`struct` rounded to binary32, not by the same native `float` function
under test. Integer/rounding checks are exact. Decimal sqrt uses ≤1 ULP;
elementary functions use ≤4 ULP or relative 2^-20 with an absolute floor near
zero; trig uses ≤8 ULP for moderate arguments. Cross-platform bit identity is
not required; status classifications must agree.

## 10. Residual risks and limitations

- General pointer provenance beyond writable outputs remains outside the model.
- Interactive Windows console input is reviewed, not CI-automated.
- Math library approximation differences across platforms are tolerated only
  within approved operation-specific bounds.
- The math runtime links libm for module imports even when only integer/constants
  are used; no unrelated file/string/input runtimes are emitted.
- Numeric text conversion, numeric input conversion, borrowed text views,
  automatic memory management and general FFI remain deferred.
- Benchmarks are local macOS indicators; they do not establish cross-platform
  throughput or durability.

## 11. Gate H acceptance

- [x] Baseline reconciled.
- [x] Eight audit findings dispositioned.
- [x] File read recovery, Windows input, limits, validation and conversions tested.
- [x] Mathematical beginner/advanced interfaces implemented and tested.
- [x] Bilingual/mixed/C17 references verified.
- [x] Metadata/runtime selection checked.
- [x] Sanitizers and fault tests pass.
- [x] Local clippy/test/build gates pass.
- [x] Exact-commit tri-platform CI green.
- [x] Benchmarks recorded.
