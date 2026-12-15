# DO024 — Gate H Integrated Verification and Benchmarks

**Date:** 2026-12-15
**Branch:** `feature/do024-c-interoperability`
**Baseline:** `a7f852089cb16bd56a46e034f4e238d3e9f911ab`  
**Verified head:** `719b442` (CI `49584584637`)
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust 1.100.1, Cargo 1.100.1.

## Baseline reconciliation

| Figure | DO023 baseline | DO024 final |
|---|---:|---:|
| Workspace tests | 663 | **678** |
| Executable documentation entries | 60 | **63** |
| Traditional C17 reference programs | 32 | **33** |
| ELib modules | 6 | **6** |
| ELib operations | 52 | **52** |
| File status constants | 12 | **12** |
| Mathematical status constants | 5 | **5** |

## Local quality gates

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, **678 tests** |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS with ASan/UBSan |
| Documentation suite | PASS, 63 entries |
| C17 references | PASS, 33 programs |

## Native interoperability verification

| Area | Evidence |
|---|---|
| English scalar calls | `scalar_native_calls_execute_in_both_languages` |
| French scalar calls | same test, French source |
| Fixed ABI mapping | integer/long/decimal/boolean/void runtime outputs |
| Symbol aliases | `native_interop` aliases compile/link |
| Trusted header conflict | `native_dependency_and_header_failures_are_controlled` |
| Missing header/source/symbol/library | controlled failure tests |
| Unsupported pointer ABI | `E-T0106` semantic test |
| Native source linking | `--c-source` reference tests |
| Static library linking | `native_static_library_links_and_runs` (Unix `ar`, Windows `lib`) |
| Mixed/reverse modules | `external_wrappers_work_across_mixed_language_modules` |
| Evaluation order/side effects | `external_calls_preserve_evaluation_order_and_side_effects` |
| `check`/`translate`/`build`/`run` | native CLI tests |
| C17 reference | `examples/reference/c17/native_scalar.c`, 33-program suite |
| Sanitizers | native scalar calls included in `scripts/sanitizers.sh` |

## Negative behavior

Controlled failures cover unsupported ABI types (`E-T0106`), duplicate/conflicting
external declarations (`E-T0107`/`E-T0112`), invalid symbols (`E-T0108`), empty
blocks (`E-T0109`), missing files/directories, conflicting native headers,
missing symbols/libraries, invalid library names, and parser diagnostics
`E-P0114`–`E-P0117`.

## Performance

Controlled results are in `DO024_BENCHMARKS.md`:

- Beginner read: 680.9 MiB/s (DO023 167.1).
- External C call vs ordinary E: 0.0114 s vs 0.0060 s for 5M calls.
- Direct C: 0.0056 s.
- Math microbenchmarks retain 2–5 ns/op ranges.
- Registry 10k active: 1,203.858 ms debug / 499.061 ms release.
- Generated C external scalar: 25,822 bytes; ordinary E: 26,384.
- Release executables: external 34,360; ordinary E 34,424; direct C 33,432.

## Exact-commit CI

Stage A/B + Gate C package: `c6ce1b3`, CI `49485586974`. Stage A/B evidence:
`8b15f43`, CI `49486138405`. Native implementation: `b95d92f`; platform
corrections `e7c9cf7`, `1afe587`, `c7fb586`, `83351cd`, `4bd3875`, `3796e55`;
final verified head `719b442`, CI `49584584637`. All expected jobs are Ubuntu,
macOS and Windows quality, and all are green at the verified head. The report
commit CI is recorded in the delivery note after the report commit.

## Acceptance

- [x] Eight DO023 findings resolved/dispositioned.
- [x] Runtime consolidation and read optimization preserve guarantees.
- [x] Gate C owner approval recorded.
- [x] Scalar native calls work bilingually and modularly.
- [x] Header/source/static-library linking and controlled failures tested.
- [x] Evaluation order and side effects preserved.
- [x] Sanitizers, fmt, clippy, tests and build pass.
- [x] Exact-commit tri-platform CI green at `719b442` (`49584584637`).
