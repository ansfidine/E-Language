# DO025.1 — Audit Disposition Matrix

**Baseline:** `ae3da811dfd3959f987f548264d42e93794b99d3`  
**Corrective branch:** `feature/do025-separate-compilation`  
**Implementation head:** `7176972`  
**CI:** `52414531535` (Ubuntu, macOS, Windows green)  
**Report head/CI:** recorded in the delivery note after the report commit.

| Finding | Original evidence | Root cause | Changed files / surfaces | Regression / proof | Status | Remaining limitation |
|---|---|---|---|---|---|---|
| **F01** `ec run` ignored the selector | `driver::run` generated one C unit unconditionally; separate tests set the env for `ec run` but executed single-unit twice | `run()` did not call `separate_enabled()` or share the separate build pipeline | `compiler/cli/src/driver.rs` (`run`, `run_separate`, `build_separate_artifact`, `trace_build`), `compiler/cli/tests/separate_compilation.rs` | `run_and_build_honor_the_separate_selector_in_both_profiles`: debug/release, single/separate traces show `unit=ec_runtime.c`, `unit=ec_module_*`, `link=*`; `backend_trace_detects_a_bypassed_selector` rejects the single-unit trace; single-unit tests clear inherited selectors | **Resolved** | None; selector remains internal |
| **F02** Fragile runtime reconstruction / lost state | Runtime sections split at text markers; indented platform functions bypassed the split; static registries could be dropped or duplicated | Generated runtime was reconstructed from comments and line prefixes instead of explicit type/implementation boundaries | `compiler/codegen/src/runtime.rs`, `compiler/codegen/src/memory_runtime.c.in`, `compiler/codegen/src/lib.rs` | Explicit `EC_RUNTIME_TYPES_END` markers; header contains no mutable state; runtime unit contains registries; one `ec_runtime.c` unit; cross-module memory allocate/release test; header/runtime interface test; separate ASan/UBSan build of `tests/native/modular/main.e` | **Resolved** | Runtime interface extraction still uses generated-text inspection for prototypes; private state and conditional scopes are now explicit at boundaries |
| **F03** Unstable symbols / over-broad visibility | `ec_fn_<name>_<symbol-index>`; shared header exposed every E function | Symbol-table indices and declaration order leaked into names; no per-module private interfaces | `compiler/codegen/src/lib.rs`, `compiler/semantic/src/hir.rs`, `compiler/semantic/src/analyzer.rs` | `ec_m_<sha256(module)[..12]>_<name>_<f|p>`; public-only shared header; private prototypes in owning module; relocated/order/insertion stability test; normalized identity/path-escape unit test; public/private header inspection | **Resolved** | Sanitized-name collisions are rejected only when generated names collide; structure identity uses canonical structure name, not a per-module namespace |
| **F04** Incomplete manifest integrity | Hash covered source names; validation only counted rows; Windows recorded `.o` while linking `.obj` | Manifest was an evidence note rather than a validated build input | `compiler/cli/src/driver.rs` (`write_build_manifest`, `validate_build_manifest`, module/object records) | Content SHA-256; source/interface/native/object records; object size+digest; exact module/object/link correspondence; target/profile/capability checks; malformed/duplicate/tampered/empty-object tests; content/interface change-class test; preserved windows object names | **Resolved** | Native transitive header discovery remains `dependencies_complete=false`; native libraries are recorded by name, not resolved-content hash |
| **F05** Toolchain/artifact parity | Separate compile omitted native include dirs; strict flags and MSVC PDB isolation differed | Separate object path was added without mirroring the single-unit command policy | `compiler/cli/src/toolchain.rs`, `compiler/cli/src/driver.rs`, `compiler/cli/tests/native_interop.rs` | Native header requiring `--native-include`; strict C17 flags on compile/link; debug/release; MSVC `/Fd:`/`/PDB:` inside staging; native sources/libraries in separate mode; all prior library/overwrite/header tests | **Resolved** | Windows sanitizer coverage remains unsupported and is not claimed |
| **F06** Concurrent publication | Backup/rename publication allowed two writers to race the same destination | No destination-scoped exclusion around the full build/publication window | `compiler/cli/src/driver.rs` (`DestinationLock`, `BuildLayout`, translate), tests | Destination-scoped lock with stale-PID recovery on Unix; held live lock rejects competing separate build; prior executable bytes preserved; lock removal/rebuild succeeds; unit tests for same-output and stale locks | **Resolved** | On Windows stale-lock recovery is age-based (1 hour); concurrent-build serialization is rejection, not queueing |
| **F07** Differential/safety evidence incomplete | Differential tests exercised single-unit twice; separate sanitizer/fault evidence absent | F01 routing bug and no selected-backend instrumentation | `compiler/cli/tests/separate_compilation.rs`, `compiler/cli/tests/native_interop.rs`, `scripts/sanitizers.sh` | Real traces; debug/release; memory/file/string/collection/math/structure/native examples; cross-module registry test; manifest/link/unit fault hooks preserving prior output; separate modular ASan/UBSan; native include-dir test; 701 tests | **Resolved for approved scope** | Sanitizer coverage is Linux/macOS only; fault hooks are test-only; no cache fault injection because cache reuse is deferred |
| **F08** Benchmark/report evidence incomplete | Prior 1–5-run clean-build table lacked repeated samples and artifact/backend proof; report implied broader verification | Measurements were ad hoc and report claims were not tied to selected-backend evidence | `scripts/separate_build_benchmark.py`, `DO0251_BENCHMARKS.md`, this matrix, DO025.1 report, correction record | Five-run 1/10/50/100 debug/release medians/min/max/stdev; validated outputs; artifact sizes; cross-module call comparison; exact CI; explicit correction of DO025 claims | **Resolved** | Local macOS benchmarks; no cache/incremental speedup claimed; cross-platform timing not measured |

## Baseline reconciliation

Verified at Gate A: branch `feature/do025-separate-compilation`, local and
remote SHA `ae3da81`, clean tracked tree, prior CI `50157680231` green. Existing
counts were 688 workspace tests, 134 native execution tests, 63 documentation
entries, 34 C17 reference cases, 6 ELib modules, 52 ELib operations.

After corrections: **701 workspace tests**, 134 native execution tests, 63
documentation entries, 34 C17 reference cases, 6 ELib modules, 52 ELib
operations. No skipped test is counted as executed.

## Reproduction limits

F01 was reproduced by source inspection and by the now-instrumented trace
comparison. F02 was reproduced by inspecting generated separate headers/runtime
and observing platform-indented definitions crossing the old split. F03 was
reproduced by inspecting generated object symbols (`ec_fn_*`). F04 was
reproduced by inspecting the old manifest writer/validator. F05–F08 were
source/inspection findings with executable regression tests added; F06 was not
locally observed as a live race before the lock was added.
