# DO025 — Gate H Integrated Verification

**Date:** 2026-12-18  
**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `dfe74dd8005665976ff4c72b28bb858f6f0b70e2`  
**Verified implementation head:** `a42be56`  
**CI:** `50155621850` (Ubuntu, macOS, Windows)  
**Local environment:** macOS Darwin 27.0.0 arm64, Apple clang 21.0.0,
Rust/Cargo 1.100.1.

## Baseline reconciliation

| Figure | DO024 baseline | DO025 final |
|---|---:|---:|
| Workspace tests | 678 | **688** |
| Native execution tests | 134 | **134** |
| Executable documentation entries | 63 | **63** |
| Traditional C17 reference programs | 33 | **34** |
| ELib modules | 6 | **6** |
| ELib operations | 52 | **52** |
| File status constants | 12 | **12** |
| Mathematical status constants | 5 | **5** |

## Local quality gates

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, **688 tests** |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS with ASan/UBSan |

## Stage A evidence

| Area | Verification |
|---|---|
| Multi-library resolution | `multiple_native_libraries_resolve_across_directories` |
| Duplicate/missing library | ambiguity error and controlled missing-library failure |
| Protected publication | `protected_build_inputs_are_never_overwritten` |
| Header path policy | platform test and `native_header_include_policy_is_platform_aware` |
| Native symbol namespace | keyword/reserved/`ec_`/`main` semantic tests |
| Executable math fixtures | `math_reference_execution.rs`, all rows |
| Mutation detection | `mutant_fixtures_are_detected` |
| Reference generation | `do025_math_reference.py`, exact-input decode |
| Native test policy | `EC_REQUIRE_NATIVE_TESTS=1` in CI |
| Registry evidence | operation split and indexed prototype |

## Stage D–F evidence

| Area | Verification |
|---|---|
| Internal selector | only `EC_SEPARATE_COMPILATION=1` |
| Module-specific C17 | generated `ec_module_<hash>.c` units |
| Shared runtime | one `ec_runtime.c` object per executable |
| Module/symbol identity | SHA-256-derived 12-hex module symbols/artifacts |
| Native objects | `compile_object` via strict C17 toolchain flags |
| Native linking | deterministic object list plus native inputs/libraries |
| Manifest | `ec-manifest-v1` written and validated before link |
| Differential output | `separate_compilation.rs` compares single/separate stdout and status |
| English/French/mixed | canonical separate examples execute |
| Native calls | separate backend links `examples/native/scalar.c` |
| Shared runtime behavior | dynamic strings, collections, files, math, structures examples execute |
| Transactional publication | existing staged publication retained |

## Negative behavior

- Missing/ambiguous native libraries fail before link.
- Protected inputs are byte-for-byte unchanged after rejected builds.
- Unrepresentable header paths are rejected.
- Invalid native symbols are rejected with `E-T0108`.
- Structurally valid but numerically wrong math fixtures fail.
- Separate backend rejects `--keep-c` rather than emitting a misleading file.

## Performance

See `DO025_BENCHMARKS.md`. Separate clean builds are slower because each module
invokes the native compiler and cache reuse is deferred. Correctness and shared
runtime identity take precedence. No claim that the separate backend is faster is
made.

## Exact-commit CI

Stage A/B: `de85b92` / `50152391259` (green, all platforms). Separate backend:
`a42be56` / `50155621850` (Ubuntu/macOS/Windows). The report commit and its CI
are recorded separately after the report commit.

## Acceptance

- [x] Eight DO024 findings resolved/dispositioned.
- [x] Stage C owner approval recorded (ADR-133).
- [x] Internal separate backend generates module units, objects and shared runtime.
- [x] Existing single-unit backend remains default and differential reference.
- [x] Manifest foundation written and validated; cache reuse deferred.
- [x] Bilingual/mixed/C17 examples execute.
- [x] fmt, clippy, 688 tests, build and sanitizers pass locally.
- [x] Exact-commit tri-platform CI green at the implementation head.
- [ ] Independent review and explicit merge/tag/release authorization.
