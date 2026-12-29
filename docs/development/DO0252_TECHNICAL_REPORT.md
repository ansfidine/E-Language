# E Language — DO025.2 Technical Report
**Development Order:** 025.2 — Final Safety, ABI and Architecture Contract Closure  
**Branch:** `feature/do025-separate-compilation`  
**Baseline:** `a38a5a3a0c102f7bd0f2ead800dbb03de452db3b`  
**Implementation head:** `14307c9` (compiler changes `7f7334c`)  
**Gate H CI:** `52444825469`  
**Date:** 2026-12-29  
**Status:** Submitted for independent architectural acceptance. No merge, tag,
release, force-push, branch deletion or DO026 action occurred.

---

## 1. Report identity

This is the DO025.2 corrective delivery closing R01–R06 from the independent
DO025.1 review. It distinguishes executed tests from source inspection,
preserves historical reports, and does not claim final acceptance.

## 2. Baseline verification

Verified at Gate A:

- Local and remote branch: `feature/do025-separate-compilation`
- Exact HEAD: `a38a5a3a0c102f7bd0f2ead800dbb03de452db3b`
- Prior CI: `52416716910`, green on Ubuntu/macOS/Windows
- Tracked working tree clean; only untracked historical report/promo assets
- DO025.1 PDF SHA-256 matched
  `ff14006344a2d8bf817e9467fcb9ca31b992025d735a87c941de232be889fb82`
- Baseline tests: 701 passed; native execution 134

## 3. Reproduction of the six findings

| Finding | Reproduction | Kind |
|---|---|---|
| R01 | Source inspection of create_new/stale-remove/retry and drop-unlink; live race not executed before fix | Inspection |
| R02 | Executed: `probe(integer)` → `probe(long)` same arity kept the same interface digest; manifest used suffix matching and overwrote duplicate scalars | Executed + inspection |
| R03 | Executed: ordinary binary appended `EC_BUILD_TRACE` to a chosen file; test fault env vars were live in default builds | Executed |
| R04 | Executed wrapper trace: `native.c` appeared in the final link, not a `-c` object compile | Executed |
| R05 | Executed preserved staging: only `ec_program.h`, no entry unit, runtime linked first, main in module unit | Executed |
| R06 | Inspection of sanitizer/differential coverage; most fixtures single-unit | Inspection |

Focused correction plan was Gate B–E; no broad compiler rewrite or new feature
was introduced.

## 4. R01 — OS-backed destination ownership

New internal crate `compiler/fslock` uses `flock(LOCK_EX|LOCK_NB)` on Unix and
`LockFileEx` on Windows. The lock is held by an open handle for the entire
build/publication transaction. The sidecar is persistent and inert; it is never
unlinked. No PID/age metadata establishes ownership or justifies stealing.

- Canonical destination identity uses canonical parent/target.
- Executable and generated C locks are acquired in deterministic sorted order.
- `translate` acquires its destination lock too.
- Symlink/directory lock resources are rejected.
- Independent destinations remain independent; same-destination contenders are
  rejected with a controlled diagnostic.
- Compilation/manifest/link failure never publishes; previous output is preserved.
- Unix killed-holder test starts a real Python holder, verifies rejection, kills
  it, then verifies restart and execution.
- Windows behavior is exercised by the competing-build CI test; killed-holder
  restart is Unix-only and documented.

## 5. R02 — Canonical ABI and strict manifest

`canonical_module_abi` encodes:

- canonical module identity;
- sorted public function names, calling convention and visibility;
- ordered parameter types and return type;
- primitive representation, pointer structure, fixed-array size/alignment,
  structure name/size/alignment/fields/offsets and referenced type structure;
- bounded recursive-reference names; no `TypeId`/`SymbolId` indices or absolute
  staging paths.

The manifest binds:

- compiler/runtime ABI/target/toolchain identity/version/profile;
- exact resolved module source paths and SHA-256 content hashes, distinct
  implementation/header/interface hashes;
- source aggregate, native source/header hashes, native library path/hash or
  explicit `unresolved`;
- capabilities, native math libraries, object names/sizes/SHA-256, ordered links;
- explicit `dependencies_complete=false` for incomplete native transitive
  discovery.

Validation rejects duplicate singleton fields, unknown/empty fields, malformed
rows, unsafe paths, duplicate modules/objects, missing/empty/tampered objects,
size/digest mismatch, module/object mismatch, reordered/duplicated links and
target/profile mismatch. Source snapshot consistency is checked before
generation. No cache is read; all builds are clean.

Executed tests include same-arity parameter type change, implementation-only vs
interface change, exact same-basename source identities, duplicate/unknown
fields, object tamper/empty, relocation/order stability and target/profile
mismatch.

## 6. R03 — Instrumentation isolation

`ec-cli` has a non-default `test-support` feature. `EC_BUILD_TRACE`,
`EC_TEST_FAIL_SEPARATE_*` and `EC_KEEP_SEPARATE_ARTIFACTS` are compiled only with
that feature. Ordinary builds have no trace append, artificial failure or
staging retention.

`ordinary_binary_ignores_legacy_test_environment` (ordinary configuration) sets
every legacy variable, including a trace path aimed at a protected input; the
separate build succeeds and the protected bytes remain unchanged.

CI runs both:

```bash
cargo test --workspace
cargo test --workspace --features ec-cli/test-support
```

The controlled suite proves selected-backend units, link inputs, faults and
staging retention. The ordinary suite proves isolation. No public test option is
exposed.

## 7. R04 — Native object isolation

Every `--c-source` compiles before link into
`objects/native_<sha256(normalized-path)[..12]>.o/.obj` in staging. The final
link receives controlled objects only; native sources are not compiled in the
link step. Native include dirs, strict C17 flags, profile flags, all-directory
library resolution, explicit MSVC `.lib` resolution and staging-local PDBs are
retained. Identical basenames from different directories link correctly; no
native `.o/.obj/.pdb` leaks into source directories. Failed compilation/link
preserves the prior executable.

## 8. R05 — Approved per-module interface architecture

Generated internal layout:

```text
ec_types.h
ec_runtime.h
ec_runtime.c
ec_entry.c
ec_module_<hash>.h
ec_module_<hash>.c
```

- `ec_types.h`: standard/native includes, structures/arrays, native external
  declarations.
- `ec_runtime.h`: runtime types, runtime/prototype declarations, prelude
  prototypes.
- `ec_module_<hash>.h`: that module's public declarations only.
- `ec_module_<hash>.c`: implementation and private owner-only prototypes.
- `ec_entry.c`: dedicated `int main(void)` entry definition and entry-module
  private prototypes.
- One `ec_runtime.c` with all private state.
- Link order: entry, modules sorted by canonical identity, runtime, native
  objects, native libraries/platform libraries.
- Module symbols use `ec_m_<module-hash>_<name>_<f|p>` only in separate mode.
- Single-unit backend retains legacy `ec_fn_*`, `ec_struct_*`, `ec_array_*`
  naming and all accepted behavior; full baseline tests pass.

Module C units include public module headers so cross-module calls type-check;
private declarations are not exposed. Exactly one runtime/entry object is
verified by generated staging and link traces.

## 9. R06 — Two-backend verification

Executed both backends:

- multi-module differential build/run, debug/release;
- English/French/mixed examples and canonical `42` programs;
- memory, strings, collections, files, math, structures/pointers;
- native scalar interoperability through separately compiled E modules;
- negative runtime fixtures (`E-R0010`, `E-R0001`, `E-R0012`) with equal exit
  status and code presence;
- math reference fixtures in both modes, including signed zero/preservation;
- manifest/link/unit fault preservation and destination concurrency;
- actual separate ASan/UBSan for modular/memory/collection/math and a negative
  memory path;
- Windows sanitizer remains unsupported and is not claimed.

## 10. Benchmarks and artifacts

`scripts/separate_build_benchmark.py`, five measured clean builds after warm-up;
validated outputs. Final layout medians (seconds) at 100 modules: single release
0.4466, separate release 5.8854; single debug 0.4421, separate debug 5.8179.
Dispersion and all 1/10/50/100 rows are in `DO0252_BENCHMARKS.md`.

100-module artifacts: types header 354 B, runtime header 8,442 B, runtime C
20,736 B, entry C 30,860 B, headers total 35,575 B, manifest 55,095 B, objects
349,240 B, executable 106,976 B, 100 module C units. No cache/incremental speedup
is claimed.

## 11. Contract traceability

All 23 approved DO025 decisions are mapped in
`DO0252_CONTRACT_TRACEABILITY.md`, including the original per-module header,
dedicated entry, one runtime, runtime/header separation and entry-first link
order. Deferred cache reuse, public `.eo`/`.elib`, packages, static-library
distribution, public `--separate`, global/remote caches and native ownership
transfer remain deferred. No unapproved architectural substitution was made.

## 12. Test/platform reconciliation

| Configuration | Result |
|---|---|
| Ordinary workspace tests | **699 passed** |
| Test-support workspace tests | **707 passed** |
| Native execution | **134 passed** |
| Documentation entries | **63** |
| C17 cases | **34** |
| ELib modules / operations | **6 / 52** |
| Ubuntu CI | Green |
| macOS CI | Green |
| Windows CI | Green; sanitizers unsupported/not claimed |

The 699/707 split is feature gating, not skipped tests in one run. Baseline 701
is reconciled: restored single-unit codegen tests and the new ordinary/feature
split reduce the ordinary count; the controlled configuration adds the
instrumentation proof tests.

## 13. Exact commits and CI

- Baseline: `a38a5a3`, CI `52416716910` green
- Compiler correction: `7f7334c`, CI `52443151470` green
- Final implementation/test head: `14307c9`, CI `52444825469` green
- Report commit and report CI: recorded in the delivery note after commit
- No failed run is presented as passing; report CI will be rerun at the exact
  report commit.

## 14. Historical correction

`DO0251_REPORT_CORRECTION.md` explicitly corrects DO025.1 claims about locking,
manifest ABI completeness, “test-only” hooks, native object isolation, the
approved layout and verification breadth. Historical reports remain unchanged.

## 15. Known limitations

- Cache reuse is deferred; every build is clean.
- Windows sanitizers are unsupported and not claimed.
- Native transitive header discovery remains incomplete and explicitly marked.
- Native library records may be `unresolved`; no overclaim of authoritative
  discovery.
- Module C units include all public module headers rather than a minimal
  dependency subset; internal only.
- Cross-platform performance beyond CI correctness is not claimed.
- Windows killed-holder restart is not executed; competing-build lock behavior
  is tested on Windows CI.

## 16. Final acceptance checklist

- [x] R01–R06 closed with executed evidence.
- [x] OS-backed destination locks, multi-process holder/restart/concurrency.
- [x] Canonical ABI parameter/layout fingerprints and exact source identities.
- [x] Strict content/object/native/ordered-link manifest validation.
- [x] Ordinary-build instrumentation isolation with feature-gated controlled tests.
- [x] Native C source object isolation and toolchain parity.
- [x] Approved per-module/entry/runtime layout and entry-first link order.
- [x] Legacy single-unit naming/behavior preserved.
- [x] FR/EN/mixed/C17/native parity and both-backend runtime/sanitizer evidence.
- [x] 699 ordinary / 707 controlled tests and local quality gates.
- [x] Tri-platform exact-commit CI green at `14307c9`.
- [x] Report, correction record and PDF delivery prepared.
- [ ] Independent architectural acceptance; merge/tag/release not authorized.

## 17. Independent review request

Review baseline reproduction, R01 lock ownership/multi-process tests, R02
canonical ABI and tamper tests, R03 ordinary-vs-test-support isolation, R04
native object containment, R05 generated layout/link order and single-unit
compatibility, R06 per-fixture backend/sanitizer matrix, benchmarks and the
corrected historical claims. Green CI alone is not acceptance.

No merge, tag, release, force-push, branch deletion or DO026 work is authorized.
