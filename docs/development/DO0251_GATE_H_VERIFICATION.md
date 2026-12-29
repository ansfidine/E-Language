# DO025.1 — Gate H Integrated Verification

**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `ae3da81`  
**Implementation head:** `7176972`  
**CI:** `52414531535` (Ubuntu, macOS, Windows green)  
**Local environment:** macOS arm64, Apple clang 21.0.0, Rust/Cargo 1.100.1.

## Local quality gates

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS, **701 tests** |
| `cargo build --workspace` | PASS |
| `bash scripts/sanitizers.sh` | PASS, including actual separate multi-unit ASan/UBSan |

Native execution tests remain **134**. Documentation entries remain **63**.
C17 reference cases remain **34**. ELib modules/operations remain **6 / 52**.

## Backend-selection proof

`run_and_build_honor_the_separate_selector_in_both_profiles` runs `ec run` and
`ec build` in debug and release with:

- selector unset + trace → `backend=single`;
- selector set + trace → `backend=separate`, `unit=ec_runtime.c`,
  `unit=ec_module_*.c`, `link=N`.

The single-unit test path explicitly removes inherited
`EC_SEPARATE_COMPILATION`. `backend_trace_detects_a_bypassed_selector` proves the
verification rejects a single-unit trace.

## Separate architecture evidence

| Area | Evidence |
|---|---|
| Runtime private state | `separate_runtime_interface_keeps_private_registries_in_one_runtime_unit` |
| Cross-module registry | `separate_runtime_registry_is_authoritative_across_modules` |
| Module symbols | `module_symbols_are_stable_across_relocation_order_and_unrelated_insertion` |
| Public/private visibility | header inspection test: public `add` present, private `helper` only in module |
| Manifest content/interface fingerprints | `manifest_content_and_interface_fingerprints_distinguish_change_classes` |
| Manifest malformed/tampered data | driver unit test, including duplicate/missing objects and digest mismatch |
| Native headers requiring include dirs | `separate_native_headers_use_native_include_directories` (debug/release) |
| Destination lock/concurrency | lock unit tests and `competing_builds_are_locked_out_without_replacing_the_previous_output` |
| Faults preserve output | `failed_separate_manifest_or_link_preserves_the_previous_executable` |
| Mixed/bilingual examples | separate English/French/mixed examples + modular examples |
| Native scalar ABI | separate native scalar reference |

## Exact-commit CI

`52414531535` at `7176972`: Ubuntu, macOS and Windows all green. CI runs
`EC_REQUIRE_NATIVE_TESTS=1`, fmt, clippy, the full workspace suite, build and
supported-platform sanitizers. The report commit and its CI are recorded in the
delivery note.

## Known limitations

- Windows sanitizer coverage is not available and is not claimed.
- Cache reuse is deferred; all builds are clean.
- Separate clean builds are slower than the single unit (see benchmarks).
- Native transitive header discovery is incomplete and recorded as
  `dependencies_complete=false`.
- F06 stale-lock recovery on Windows is age-based, not PID-based.
- Cross-module call overhead is measured locally, not cross-platform.

## Acceptance

- [x] F01–F08 corrected with executable evidence.
- [x] Single-unit default and existing public CLI preserved.
- [x] Stage C contract decisions honored; deferred capabilities remain deferred.
- [x] 701 tests and sanitizers pass locally.
- [x] Tri-platform exact-commit CI green.
- [ ] Independent architectural acceptance; merge/tag/release not authorized.
