# E Language — DO025.1 Technical Report
**Development Order:** 025.1 — Separate Compilation Architecture Correction and Validation  
**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `ae3da811dfd3959f987f548264d42e93794b99d3`  
**Implementation head:** `7176972`  
**Gate H head:** `7176972`  
**Date:** 2026-12-29  
**Status:** Submitted for independent architectural acceptance. No merge, tag,
release, force-push, branch deletion or DO026 action occurred.

---

## 1. Report identity

This report is the DO025.1 corrective delivery for the independent review of
DO025. It distinguishes executed evidence from source inspection and historical
reports. It does not authorize merge, tag or release.

## 2. Baseline verification

Gate A verified locally and remotely:

- Branch: `feature/do025-separate-compilation`
- Local HEAD, reviewed implementation, and remote branch:
  `ae3da811dfd3959f987f548264d42e93794b99d3`
- Tracked working tree clean; only untracked historical report/promo assets.
- Prior implementation CI `50155621850` and report CI `50157680231` were green.
- DO024 baseline `dfe74dd...` remains the ancestry root.
- No remote advance or divergence required reconciliation.

## 3. Final implementation SHA

Corrective implementation: `7176972`. Gate H CI: `52414531535`, green on
Ubuntu, macOS and Windows. The report commit and its own CI are recorded in the
delivery note after the report commit.

## 4. Baseline inventory reconciliation

| Figure | Reported DO025 | Verified at Gate A | DO025.1 |
|---|---:|---:|---:|
| Workspace tests | 688 | 688 | **701** |
| Native execution tests | 134 | 134 | **134** |
| Documentation entries | 63 | 63 | **63** |
| C17 reference cases | 34 | 34 | **34** |
| ELib modules | 6 | 6 | **6** |
| ELib operations | 52 | 52 | **52** |

Counts are actual executed tests in the workspace run; skipped tests are not
counted as executed.

## 5. Scope and non-goals

In scope: F01–F08 corrections, contract enforcement, selected-backend proof,
runtime identity, identity/visibility, manifest integrity, toolchain parity,
publication locking, expanded verification, repeated benchmarks and corrected
documentation.

Out of scope: merge, tag, release, DO026, public object/library formats, package
management, cache reuse, public `--separate`, native pointer/string/callback/
variadic/aggregate interoperability, C++, dynamic loading, general FFI,
automatic memory management and OOP.

## 6. Findings overview

| Finding | Status |
|---|---|
| F01 run ignored selector | Resolved |
| F02 fragile runtime reconstruction | Resolved |
| F03 unstable symbols/visibility | Resolved |
| F04 manifest integrity | Resolved |
| F05 toolchain/artifact parity | Resolved |
| F06 concurrent publication | Resolved |
| F07 missing selected-backend/safety evidence | Resolved for approved scope |
| F08 incomplete benchmarks/report evidence | Resolved |

The eight-row matrix with original evidence, root cause, changed files, tests,
remaining limitations, commit and CI is
`docs/development/DO0251_AUDIT_DISPOSITIONS.md`.

## 7. F01 — Backend selection in `ec run`

Before correction, `run()` generated one C unit unconditionally; the
differential tests set the selector but executed the single-unit backend twice.
`build` and `run` now share `build_separate_artifact`/`run_separate`. The default
path is unchanged; `check` and `translate --to c` remain single-unit; `--keep-c`
is rejected only in separate mode.

Selected-backend proof uses a test-only `EC_BUILD_TRACE`:

```text
backend=separate
unit=ec_runtime.c
unit=ec_module_<hash>.c
link=2
```

`run_and_build_honor_the_separate_selector_in_both_profiles` tests `run` and
`build`, debug and release. Single-unit tests explicitly remove inherited
selector variables. `backend_trace_detects_a_bypassed_selector` proves the test
fails if the separate backend is bypassed.

## 8. F02 — Runtime separation and private state

The old implementation split runtime text at comments/indentation and removed
`static` lines. Platform-indented functions could cross the split, and private
registries could be dropped or duplicated.

Runtime blocks now carry explicit `EC_RUNTIME_TYPES_END` boundaries. The shared
header receives type/macro declarations only; the single `ec_runtime.c` receives
private state, definitions and the original conditional blocks. The header
contains no mutable registry; module units contain none. Runtime prototypes are
extracted with macro-continuation and declaration handling, and platform guards
are reproduced.

Executed evidence:

- `separate_runtime_interface_keeps_private_registries_in_one_runtime_unit`
  verifies one runtime unit, no registry in the header/module, registry state in
  the runtime source.
- `separate_runtime_registry_is_authoritative_across_modules` allocates in one
  module and releases in another.
- Separate execution covers memory, strings, collections, files, math,
  structures and pointers through canonical examples.
- `scripts/sanitizers.sh` builds and runs actual separate multi-unit
  `tests/native/modular/main.e` under ASan/UBSan.

## 9. F03 — Module identity, symbols and visibility

Module identities are normalized project-relative `local:` paths with `/`
separators. Absolute paths, drive paths, `..` escape and empty identities are
rejected. `local:./dir//calc` normalizes to `local:dir/calc`.

Generated E function symbols are:

```text
ec_m_<sha256(module-identity)[0..12]>_<sanitized-name>_<f|p>
```

`f` is public-header visibility, `p` is private. Symbol-table indices,
declaration order and machine paths are excluded. Generated-name collisions are
rejected. Entry remains `main`.

The shared `ec_program.h` exposes public prototypes only. Private prototypes are
emitted in the owning module unit. Structures use canonical names
`ec_m_struct_<name>`; arrays use a structural hash. The earlier `ec_fn_*` names
and all-function shared prototypes were removed.

Executed evidence: relocation, declaration reorder and unrelated insertion keep
the public `add` symbol; private `helper` is absent from the shared header and
present only in its module; identity normalization rejects escape/absolute
paths. Public/private mixed-language modular examples execute.

## 10. F04 — Manifest integrity

`ec-manifest-v1` is written before linking and validated before any executable
publication. It records compiler/runtime ABI, target, toolchain and version,
profile, content-hash source records, native source/header records, dependency
digest with `dependencies_complete=false`, capability set, module identity →
object → source/header/interface hashes, object size+SHA-256 rows, math/native
library names and ordered link inputs.

Validation rejects unknown/missing keys, duplicate modules/objects, malformed or
unsafe paths, wrong target/profile, missing/empty/tampered objects, object size
or digest mismatch, incomplete module/object correspondence and reordered or
duplicated link inputs. Object names use `.o` or `.obj` as actually produced.

Tests cover content change with unchanged name, implementation-only change with
unchanged interface digest, public interface change, duplicate/missing object
rows, path escape, malformed hash, missing required fields, empty object,
relocated identity and Windows-style `.o`/`.obj` handling. No cache is read or
reused; the manifest is an internal build input, not a public contract.

## 11. F05 — Native toolchain parity

Separate object compilation now receives the staging directory plus all
`--native-include` directories. GNU-compatible compile/link commands retain
`-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off`, profile flags and
native include/library search order. MSVC compile/link retains C17, `/W4`,
`/WX`, `/fp:precise`, profile flags, explicit `.lib` resolution, native includes
and staging-local `/Fd:`/`/PDB:` artifacts. No shell strings are used.

Executed evidence: `separate_native_headers_use_native_include_directories`
tests a native header that includes another header found only through
`--native-include`, in debug and release; existing multi-library, spaces,
Unicode, missing/ambiguous library, overwrite-protection and scalar ABI tests
remain green.

## 12. F06 — Concurrent publication

Destination-scoped locks are acquired before build/publication for every output
of one build (executable and generated C), based on canonical parent and name.
The lock is held through compilation, manifest validation, link and publication
and removed on drop. A competing build is rejected with a controlled diagnostic
and the previous executable is preserved. Unix stale locks are recovered when
the recorded PID is no longer alive; Windows uses an age-based stale limit
because PID liveness is not portable. Lock/rollback failures retain the existing
recovery-artifact behavior.

Executed evidence: same-output lock unit test, stale-lock recovery unit test,
competing separate build rejected while preserving prior bytes, and successful
rebuild after lock removal. Independent destinations can build concurrently.

## 13. F07 — Differential, runtime and sanitizer evidence

Selected-backend tests compare single and separate output/exit status for real
graphs and run canonical English, French, mixed, modular, file, string,
collection, math, structure/pointer and native scalar programs. Cross-module
memory allocation/release proves one authoritative registry.

Manifest, link and unit compilation can be faulted with test-only environment
hooks; each failure preserves the previous executable. Separate ASan/UBSan
executes the multi-module memory fixture. `EC_REQUIRE_NATIVE_TESTS=1` remains in
CI; missing mandatory native execution is failure, not a skip.

Graph/cycle/missing-header/conflicting-declaration tests remain in the existing
modular/semantic suites. Recursion and mixed-language behavior are unchanged.

## 14. F08 — Benchmarks and artifact evidence

`scripts/separate_build_benchmark.py` generates 1/10/50/100-module projects and
performs warm-up plus five measured clean builds per profile/backend, validating
program output. Results are in `DO0251_BENCHMARKS.md`:

- 100 modules release: single 0.4321 s, separate 5.5485 s median.
- 100 modules debug: single 0.4341 s, separate 5.4929 s.
- 1 module release: single 0.4208 s, separate 0.5835 s.
- Dispersion is reported; no incremental speedup is claimed.
- 100-module separate artifacts: header 13,742 B, runtime C 20,736 B,
  manifest 55,386 B, objects 349,264 B, executable 106,976 B.
- Cross-module 5M-call medians: single 0.0098 s, separate 0.0186 s; outliers
  retained.

The separate backend is slower on clean builds because each module invokes the
native compiler and cache reuse is deferred.

## 15. Contract traceability

All 23 approved items are mapped in
`docs/development/DO0251_CONTRACT_TRACEABILITY.md`. Public `.eo`/`.elib`,
public `--separate`, cache reuse, static-library distribution, global/remote
caches and native ownership transfer remain deferred exactly as approved. No
architecture deviation was substituted without approval.

## 16. Test and platform matrix

| Platform | fmt | clippy | 701 tests | build | sanitizers | CI |
|---|---|---|---|---|---|---|
| Ubuntu | CI | CI | CI | CI | CI | `52414531535` green |
| macOS | CI | CI | CI | CI | CI | `52414531535` green |
| Windows | CI | CI | CI | CI | unsupported, not claimed | `52414531535` green |

Local macOS additionally ran `cargo fmt`, clippy `-D warnings`, 701 tests,
workspace build and the extended sanitizer script.

## 17. Exact-commit CI and failed attempts

Gate A baseline CI: `50157680231` at `ae3da81` (green). Corrective implementation
CI: `52414531535` at `7176972` (green). A prior Windows run failed lint because a
test binding was unused only on Windows; the focused fix is commit `7176972`.
The report commit CI is recorded separately after the report commit.

## 18. Compatibility

Existing public CLI syntax, diagnostics, language semantics, French/English
parity, resource ownership, status codes, DO024 scalar interoperability and the
single-unit default are preserved. Generated symbols/header contents changed
only in the internal experimental separate backend. No public artifact format is
frozen.

## 19. Correction record

`docs/development/DO025_REPORT_CORRECTION.md` explicitly corrects the historical
DO025 claims about run routing, runtime reconstruction, symbol identity, manifest
validation, sanitizer/fault/concurrency evidence and benchmarks. Historical
reports are preserved, not rewritten.

## 20. Known limitations and deferred work

- Cache reuse is not implemented; all builds are clean.
- Windows ASan/UBSan is unsupported and not claimed.
- Native transitive header discovery is incomplete and marked
  `dependencies_complete=false`.
- Native libraries are recorded by name; resolved-content hashing is not
  implemented.
- Windows stale-lock recovery is age-based.
- Clean-build separate performance is slower; no parity claim.
- Public object/library/package formats, public `--separate`, static-library
  distribution and general FFI remain deferred.
- No cross-platform runtime timing claim is made.

## 21. Final acceptance checklist

- [x] F01–F08 corrected with code and executable evidence.
- [x] Eight-row audit matrix with commit/CI and limitations.
- [x] 23-item contract traceability.
- [x] Genuine separate backend proof in debug/release for build and run.
- [x] One authoritative runtime instance and cross-module resource behavior.
- [x] Stable module/symbol identity and public/private visibility.
- [x] Content-hash manifest validation and tamper/failure tests.
- [x] Native include dirs, strict flags, PDB isolation and library handling.
- [x] Destination-scoped lock and prior-output preservation.
- [x] Actual separate multi-unit ASan/UBSan on supported platforms.
- [x] 701 tests and local quality gates pass.
- [x] Exact-commit Ubuntu/macOS/Windows CI green at `7176972`.
- [x] Report, correction record and PDF delivery prepared.
- [ ] Independent architectural acceptance; merge/tag/release not authorized.

## 22. Independent review request

Review Gate A baseline evidence; F01 routing/traces; F02 runtime boundaries and
registry identity; F03 identity/visibility; F04 manifest schema and tamper
tests; F05 toolchain parity; F06 locking; F07 selected-backend/fault/sanitizer
evidence; F08 repeated benchmarks; the contract traceability matrix; and the
explicit correction record. Acceptance must not be inferred from green CI alone.

No merge, tag, release, force-push, branch deletion or DO026 work is authorized
by this report.
