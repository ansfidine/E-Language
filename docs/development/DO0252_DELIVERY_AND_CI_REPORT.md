# DO025.2 — Controlled Commit, Push and Cross-Platform Verification Report

| Field | Value |
|---|---|
| Development order | DO025.2, plan version 1, Phase 2, type `work` |
| Subject | Controlled commit and cross-platform verification |
| Baseline commit | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` |
| Authorized branch | `feature/do025-separate-compilation` |
| Implementation commit (local) | `3d65cb7b033c6181773ed9e0e0698d859ceb0da2` |
| Remote branch head at time of writing | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` (**unchanged**) |
| CI workflow runs | **none** — see §A.3 and §I |
| Prepared by | OpenCode (implementation engineer) on behalf of Ansfidine Youssouf |
| Date | 2026-12-30 |
| Local environment | macOS 27.0.1 arm64, Apple clang 21.0.0, rustc/cargo 1.100.1 |

---

## A. Executive summary

### A.1 What this order asked for

Publish the already-complete DO025.2 Phase 2 working-tree implementation to
`origin/feature/do025-separate-compilation`, then obtain independently
reviewable source, engineering evidence and three-platform CI results.

### A.2 What was actually achieved

| Step | Status |
|---|---|
| Repository integrity established against the baseline | **Done** — see §A.4 |
| Implementation reviewed, hashes matched to the prepared package | **Done** — all five files byte-identical |
| Local quality gates executed on the exact bytes being committed | **Done — all seven exit 0**, §H |
| Focused implementation commit created, no unrelated file staged | **Done** — `3d65cb7`, 5 files, §C.1 |
| Non-force push to the authorized branch | **BLOCKED by the execution harness** — §A.3 |
| Evidence, traceability and this report committed | **Done locally** — §C.2 |
| Cross-platform CI (Ubuntu, macOS, Windows) | **Not executed** — nothing was pushed |

### A.3 The one blocking fact, stated plainly

The push was attempted three times with the exact authorized command:

```text
git push origin feature/do025-separate-compilation
```

Every attempt was refused by the agent harness with `Permission denied: shell`
before Git ran. This is a client-side permission guard on network-write
commands, not a Git, GitHub, credential or branch-protection error. The session
is non-interactive, so the approval prompt the guard raises could not be
answered. No workaround was attempted, because defeating a permission guard is
not an authorization the order grants.

Consequences, stated without softening:

- The remote branch still points at `57c489f`. **The implementation is not
  published.**
- No CI workflow has run on these bytes. There is no run ID, no job ID, no
  workflow URL and no platform conclusion to report.
- AC03, AC04, AC08, AC09, AC10, AC11 and AC26 of this order are therefore
  **not satisfied**. They are recorded as open, not as passed.
- Everything below that is marked "done" is verifiable on the local machine and
  is reproducible by the architect from the committed evidence.

### A.4 Repository integrity (order §1)

| Check | Result |
|---|---|
| Local branch | `feature/do025-separate-compilation` |
| Local HEAD before any change | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` — matches the expected baseline exactly |
| Remote branch before any change | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` — no divergence, 0 ahead / 0 behind |
| Working tree | 4 modified tracked files, 1 new test file, 122 pre-existing untracked entries |
| Implementation hashes vs prepared review package | exact match on all five files (§B.3) |
| Unexpected divergence | none found |
| Evidence mismatch | none found |

The five implementation files were compared with
`docs/development/evidence/do0252-final-closure/review-package/inventory.tsv`
before anything was staged. Every SHA-256 agreed, so the retained gate logs and
the retained C01–C03 evidence describe exactly the bytes committed in `3d65cb7`.
That is the condition under which order §5 permits reusing retained evidence.

---

## B. Exact repository and implementation identity

### B.1 Repository

| Item | Value |
|---|---|
| Official directory | `/Users/ansfidine/Desktop/Projects/E Language` |
| Remote | `https://github.com/ansfidine/E-Language` |
| Branch | `feature/do025-separate-compilation` |
| Baseline / remote head | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` |

### B.2 Commits created by this order (local only)

| # | SHA | Message | Scope |
|---|---|---|---|
| 1 | `3d65cb7b033c6181773ed9e0e0698d859ceb0da2` | `fix(do025.2): finalize publication safety, manifest integrity and runtime verification` | 5 implementation files |
| 2 | recorded in `docs/development/evidence/do0252-delivery-commit/COMMITS.md` (its own SHA is obtained with `git log -1 --format=%H -- docs/development/evidence/do0252-delivery-commit/COMMITS.md`) | `docs(do025.2): commit closure evidence, AC01-AC28 matrix and delivery verification` | evidence + reports |

Commit 1 is the implementation the architect must judge. Commit 2 is
documentation only; it changes no compiler, test, script or CI file. Commit 1 is
an ordinary child of the baseline; history was not rewritten, amended, rebased,
squashed or tagged.

### B.3 Implementation identity (commit 1)

| Path | Bytes | SHA-256 | Change |
|---|---:|---|---|
| `compiler/fslock/src/lib.rs` | 8,706 | `006e796fa0998b137dd7f917d276a3b52ff372a6a1fe21b2ba02034bd321594c` | +129 / −13 |
| `compiler/cli/src/driver.rs` | 117,845 | `c3d968181131aa55baeb209e8adcd4c27abb545408ffc0882504e116c227d3ec` | +1,345 / −525 |
| `compiler/cli/tests/separate_compilation.rs` | 40,825 | `39618d6d383624efbbd90cdbe9bf5a922e93f07b3f84cd975b7021f9d7277977` | +189 / −0 |
| `compiler/cli/tests/publication_safety.rs` | 21,878 | `435dc3ee066f6bfe663123d8d2dee923b17f905fbbe98141096bdf54e9ab8c95` | new, 613 lines |
| `scripts/sanitizers.sh` | 25,598 | `7ed80501296ca97a2686cc7af7cda230c21d3bea45eac07b04d5f6e49decf4d2` | +360 / −141 |

Totals for commit 1: **5 files, 2,636 insertions, 679 deletions, 0 files
deleted.** `git diff --cached --check` reported no whitespace errors.

These five hashes are identical to the five hashes in the prepared review
package, which is why the retained logs are admissible as evidence for `3d65cb7`.

---

## C. Complete committed file inventory

### C.1 Commit 1 — implementation (5 files)

Exactly the list in §B.3, and nothing else. `git diff --cached --name-only`
before the commit printed those five paths and no others. No `git add .` was
used. No PDF, promotional asset, historical report, prior evidence file,
credential or build artifact was staged.

### C.2 Commit 2 — evidence and documentation

| Group | Paths | Purpose |
|---|---|---|
| Closure documents (3) | `docs/development/DO0252_FINAL_CLOSURE_REPORT.md`, `DO0252_FINAL_CLOSURE_TRACEABILITY.md`, `DO0252_EVIDENCE_HANDOVER.md` | engineering report, traceability, handover index |
| Retained gate evidence (18 files + `gates.tsv` + `run-gates.sh` + `SHA256SUMS`) | `docs/development/evidence/do0252-final-closure/` | raw logs for C01–C03, before/after demonstrations, strict C17, debug and release |
| Review package (13 files) | `docs/development/evidence/do0252-final-closure/review-package/` | full diff, new-file diff, AC01–AC28 matrix, inventory, verification copies |
| Delivery gate evidence (7 logs + `gates.tsv` + `run-gates.sh`) | `docs/development/evidence/do0252-delivery-commit/` | the gate run in §H on the exact committed bytes |
| This report + generated PDF inventory | `docs/development/DO0252_DELIVERY_AND_CI_REPORT.md`, `docs/development/evidence/do0252-delivery-commit/SHA256SUMS` | the delivery record |

The exact per-file byte counts and SHA-256 values for commit 2 are in
`docs/development/evidence/do0252-delivery-commit/SHA256SUMS`, generated after
the commit so that no hash describes a file that later changed.

Deliberately **not** committed, with reasons:

| Excluded | Reason |
|---|---|
| 122 pre-existing untracked entries (Phase 1 documents, Phase 1 evidence archive, `E Language Promo/`, older `E Language Report/` reports, `reports/` DevBridge outputs, `scripts/render_report_pdf.py`) | not part of the Phase 2 change set; owner's work (order §2, §11) |
| `docs/development/DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` §31 appendix and the `PHASE01_ARCHITECT_HANDOVER.md` note | append-only edits to two **Phase 1** documents; the order authorizes Phase 2 evidence, not edits to Phase 1 deliverables. Their text is nevertheless preserved verbatim in `review-package/03-phase2-appended-docs.diff` and is quoted in the AC28 row of the matrix. |
| `docs/development/DO025_FINAL_CLOSURE_FINDINGS.md` | pre-existing Phase 1 material |
| `E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf` in commit 1 | a 1.3 MB generated binary; order §2 excludes generated binaries. The current delivery PDF is written to that directory as required by order §9 but is recorded by hash rather than committed. |
| `target/`, `.DS_Store` | build cache and OS noise, already git-ignored |

---

## D. C01 — lock and publication safety evidence

| Requirement | Implementation | Evidence |
|---|---|---|
| OS-backed destination locking | `FileLock::acquire` (`flock` on Unix, `LockFileEx` on Windows), `Drop` releases only; no unlink, no truncation | `08-publication-safety.log` 12/12, `09-separate-compilation.log` 18/18 |
| Lock-resource identity protection | `is_reserved_lock_resource`, `lock_resource_name`, `validate_output_target`, `DestinationLock::acquire` | `compiler_refuses_to_publish_over_a_lock_resource` passes; against a guard-disabled tree the same test fails (`10-before-fix-c01.log`, exit 101) |
| Destination aliases and symlinks share one lock | `resolve_publish_target`, `canonical_lock_target`, `paths_refer_to_same_file` | `symlinked_destination_is_published_through_the_link` passes |
| Interrupted publication never loses the previous executable | `publish_file`: hard-link backup, single atomic `rename`, rollback on failure | `process_killed_during_install_preserves_the_previous_executable` passes; against the rename-away protocol it fails with `the destination must never disappear` (`11-before-fix-c01-interruption.log`, exit 101) |
| Lock resource replaced mid-build | identity re-verification before publication | `lock_resource_replacement_is_detected_before_publication` passes |
| Real competing compiler processes | three real `ec` processes refused while a fourth holds the lock, both backends | `competing_compiler_processes_cannot_publish_concurrently` passes |

The before/after pair is the strongest evidence in this order: the defect is
demonstrated by a failing test on the old protocol and the same test passing on
the new one, with both logs retained. It is a local demonstration, not an
independent reproduction — that distinction is carried into §K.

---

## E. C02 — authoritative manifest and build consistency evidence

| Requirement | Implementation | Evidence |
|---|---|---|
| One value type for expectation and evidence | `expected_manifest`, `BuildManifest::{render,parse}`, `compare_build_manifest` | `build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata` passes (counted in the 725 `test-support` totals) |
| Valid-looking but incorrect metadata rejected | `BuildManifest::parse` strictness + 28 mutation classes | same test; `rejected_manifest_never_publishes_an_executable` passes |
| Complete ordered link-input validation | `compare_build_manifest` (`links == expected.links`) | reordered and extra link-input classes inside the round-trip test |
| Compiler and runtime ABI identity | canonical ABI fingerprints, `interface_digest` | `manifest_interface_fingerprint_covers_ordered_parameter_types`, `..._covers_return_types_and_structure_layouts`, `..._distinguish_change_classes` pass |
| Source and native dependency consistency | `verify_build_inputs`, `verify_manifest_against_inputs`, `native_input_fingerprint`, `analysed_sources_digest` | `source_change_during_the_build_is_refused`, `native_input_change_during_the_build_is_refused` pass on both backends |
| Exact module source binding for shared basenames | `manifest_binds_exact_module_sources_for_shared_basenames` | passes |
| Invalid manifest cannot publish | `validate_build_manifest` called once, before linking and publication | `rejected_manifest_never_publishes_an_executable` passes |
| Incremental object reuse disabled | no manifest read-back, no cache directory, no reuse path; `dependencies_complete=false` rejected | structural inspection of the build path (§J, item 16) |

---

## F. C03 — runtime and sanitizer verification evidence

| Requirement | Evidence |
|---|---|
| Genuine separate compilation, no silent fallback | 31 `trace verified (backend=separate, …)` assertions in `06-sanitizers.log`; `backend_trace_detects_a_bypassed_selector` passes |
| Both backends produce identical results | 33 differential assertions `stdout, stderr and exit status identical across backends` |
| Binary-safe dynamic-string comparison | `cmp` with `od -An -c` diagnostics replacing `diff`; embedded-NUL fixture `printf '%b' 'A\0B\n3\nagain\n'` |
| Coverage groups | memory 6, dynamic strings 2, collections 2, file resources 3, console input 1, mathematics 1, native interop 1, aggregates/ABI 2, control flow 2, arithmetic/conversion 4, indexing/null 6, modules 2 — **31 cases on both backends** |
| Native scalar interoperability | `sanitizer_native_interop`, native object compiled in staging; `separate_backend_links_native_scalar_calls` passes |
| Runtime failure paths | `E-R0001`, `E-R0008`, `E-R0009`, `E-R0010`, `E-R0012`, `E-R0014`, `E-R0015`, `E-R0017`, `E-R0023`, `E-R0024` fixtures |
| Standard input handling | `sanitizer_input`: CRLF, UTF-8, EOF, scripted stdin |
| File lifecycle and file I/O | `sanitizer_file`, `sanitizer_file_resources`, `sanitizer_file_reading` |
| Strict C17 | `-std=c17 -Wall -Wextra -Werror -pedantic -ffp-contract=off` in `toolchain::compile`, `compile_object`, `link_objects`, the sanitizer harness and `07-c17-strict.log` |
| Debug and release execution | `05`/`05b` gate rows; debug-profile parity in §6.2 of the closure report; `run_and_build_honor_the_separate_selector_in_both_profiles` |
| Documented exclusions | portable-arith fixtures (no C define injection path for the experimental backend), `sanitizer_input` NUL/1 MiB sub-cases, and **all Windows sanitizer coverage** |

The Windows exclusion is a genuine exclusion. ASan/UBSan are not available in
the supported Windows toolchain configuration, so CI skips the step with
`if: runner.os != 'Windows'`. That is not a sanitizer pass and is never reported
as one here.

---

## G. AC01–AC28 acceptance traceability

The full matrix — implementing function, regression test, observed result and
remaining limitation, row by row — is committed at
`docs/development/evidence/do0252-final-closure/review-package/04-ac01-ac28-evidence-matrix.md`.
It is not reproduced here; duplicating a 28-row matrix invites the two copies to
drift. Summary of what that matrix records:

| Block | ACs | Coverage |
|---|---|---|
| C01 lock and atomic publication | AC01–AC05 | OS locking, reserved lock resources, alias handling, real competing processes, interrupted publication |
| C02 authoritative manifest | AC06–AC10 | authoritative metadata, source/native consistency, incorrect-metadata rejection, ordered link inputs, rejection before publish |
| C03 two-backend runtime | AC11–AC17 | both backends exercised, separate compilation proven, dynamic strings, binary-safe comparison, group coverage, Linux/macOS sanitizers, Windows coverage |
| Cross-cutting | AC18–AC28 | language/API stability, architecture contracts, instrumentation isolation, local gates, tests not weakened, no incremental reuse, historical evidence preserved, evidence retained, cross-platform CI, limitations disclosed, Phase 1 limitation recorded |

Three honest qualifications carried forward from that matrix:

- **AC26 (exact-commit cross-platform CI) is open.** In the closure order it was
  blocked because publication was not authorized; in this order it is blocked
  because the push was refused by the harness. It has never been satisfied.
- **AC16 (Linux sanitizers) is open.** Only macOS has run `scripts/sanitizers.sh`.
- **AC17 (Windows execution) is open.** Windows code paths are compile-checked
  only until CI runs. Five of the twelve `publication_safety.rs` tests are
  `#[cfg(unix)]` or `#[cfg(all(unix, feature = "test-support"))]`, so Windows
  would run 7 of 12 in the controlled configuration and 2 of 3 in the ordinary
  one even after CI succeeds.

### G.1 This order's own acceptance criteria

| AC | Requirement | Status |
|---|---|---|
| AC01 | Only authorized Phase 2 changes committed | **Met** — commit 1 contains exactly the five authorized paths (§C.1) |
| AC02 | Unrelated user work preserved | **Met** — 122 pre-existing entries untouched, §L |
| AC03 | Authorized remote branch contains the exact implementation | **Not met** — push refused by harness; remote at `57c489f` |
| AC04 | Implementation independently accessible | **Not met** — code is local only |
| AC05 | C01–C03 evidence accessible | **Partially met** — committed locally with commit 2, not yet remote |
| AC06 | AC01–AC28 traceability reviewable | **Partially met** — matrix committed locally with commit 2 |
| AC07 | Applicable local quality gates pass | **Met** — 7/7 exit 0, §H |
| AC08 | Ubuntu CI passes | **Not met** — no CI run exists |
| AC09 | macOS CI passes | **Not met** — no CI run exists |
| AC10 | Windows CI passes | **Not met** — no CI run exists |
| AC11 | Applicable sanitizer gates pass | **Met locally (macOS only)**; CI sanitizer jobs not executed |
| AC12 | Incremental object reuse remains disabled | **Met** — no reuse path exists, §J item 16 |
| AC13 | Approved architecture unchanged | **Met** — §J |
| AC14 | No unauthorized repository operation | **Met** — no merge, tag, release, force-push, history rewrite or extra worktree; the only refused operation was the authorized push |
| AC15 | Final acceptance reserved for the architect | **Met** — nothing here is presented as acceptance |

---

## H. Local quality-gate results

Executed on 2026-12-30 on the exact working tree committed as `3d65cb7`, after
confirming all five file hashes against the prepared package. Raw logs:
`docs/development/evidence/do0252-delivery-commit/logs/`; machine-readable log
`docs/development/evidence/do0252-delivery-commit/gates.tsv`.

| # | Command | Exit | Duration | Result |
|---|---|---:|---:|---|
| 01 | `cargo fmt --all -- --check` | 0 | 1 s | clean |
| 02 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 1 s | clean |
| 02b | `cargo clippy --workspace --all-targets --features ec-cli/test-support -- -D warnings` | 0 | 1 s | clean |
| 03 | `cargo test --workspace` | 0 | 198 s | 48 binaries, **706 passed, 0 failed, 0 ignored** |
| 04 | `cargo test --workspace --features ec-cli/test-support` | 0 | 209 s | 48 binaries, **725 passed, 0 failed, 0 ignored** |
| 05 | `cargo build --workspace` | 0 | <1 s | debug build |
| 06 | `bash scripts/sanitizers.sh` | 0 | 66 s | ASan+UBSan, both backends: 31 separate trace verifications, 33 backend-identical assertions, 0 sanitizer reports |

The counts are identical to the retained closure run (706 / 725), which is the
expected outcome for identical bytes.

Two gates that CI does not repeat were retained from the closure evidence rather
than re-executed, because they exercise the same bytes and are not part of the
order's gate list: `cargo clippy … --features ec-cli/test-support` is included
above as 02b, and `cargo build --workspace --release` (05b) remains recorded in
`docs/development/evidence/do0252-final-closure/05b-build-release.log`, exit 0.

Not executed anywhere, and not claimed:

| Evidence | Status |
|---|---|
| `EC_REQUIRE_NATIVE_TESTS=1` variants (03b/04b) | retained from the closure run; not re-executed in this run |
| Strict C17 reference suite (`07-c17-strict`) | retained from the closure run; not re-executed in this run |
| Publication-safety and separate-compilation suites in isolation (08/09) | covered by runs 03/04 above; isolated logs retained from the closure run |
| Linux sanitizers | never executed |
| Windows anything | never executed |

---

## I. Ubuntu, macOS and Windows CI results

**There are none, and this section must not be read as a pass.**

| Item | Value |
|---|---|
| Workflow run ID | none |
| Tested commit SHA | none |
| Workflow URL | none |
| Ubuntu job ID / conclusion | none / not executed |
| macOS job ID / conclusion | none / not executed |
| Windows job ID / conclusion | none / not executed |
| Sanitizer results on supported platforms | not executed in CI |

The repository workflow `.github/workflows/ci.yml` is unchanged by this order and
is ready: it triggers on `push` to `feature/**`, runs on `ubuntu-latest`,
`macos-latest` and `windows-latest` with `fail-fast: false`, and executes

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --features ec-cli/test-support
cargo build --workspace
./scripts/sanitizers.sh          # if: runner.os != 'Windows'
```

with `EC_REQUIRE_NATIVE_TESTS=1`.

### I.1 Exact steps required to obtain the missing evidence

Run from `/Users/ansfidine/Desktop/Projects/E Language`, with the owner present
so the permission guard can be approved:

```bash
git push origin feature/do025-separate-compilation
gh run list --branch feature/do025-separate-compilation --limit 5
gh run watch --exit-status
gh run view --log
gh run view --json databaseId,headSha,conclusion,jobs
```

Record per platform: run ID, head SHA, workflow URL, job ID, job conclusion and
the `test result:` totals. Only a `success` conclusion counts. A queued,
running, cancelled or timed-out run is not a pass.

### I.2 What CI will not prove even when it passes

- Sanitizers never run on Windows; that is an exclusion, not a pass.
- Five `publication_safety.rs` tests are Unix-only, so the Windows-specific
  code added by this order (`FILE_SHARE_DELETE`-less share mode, volume/file
  index identity, `MoveFileExW` replacement, hard-link backup) will be
  compile-checked but not exercised.
- `cargo clippy --features ec-cli/test-support` and
  `cargo build --workspace --release` are not in the workflow; both passed
  locally.

These are pre-existing properties of the test selection and the workflow. The
order forbids changing CI requirements to manufacture a pass, and none was
changed.

---

## J. Preserved architecture requirements

| # | Requirement | Status | How it was checked |
|---:|---|---|---|
| 1 | OS-backed destination locking | preserved | `fslock` `flock`/`LockFileEx`, release-only `Drop`; AC01 row |
| 2 | Lock resource identity protection | preserved | reserved namespace + inode re-verification; AC02 row and before/after logs |
| 3 | Safe interrupted executable publication | preserved | hard-link backup + single `rename` + rollback; AC05 row and before/after logs |
| 4 | Previous valid executable contents preserved | preserved | `process_killed_during_install_preserves_the_previous_executable`; strengthened driver assertion compares bytes instead of `!exists()` |
| 5 | Authoritative manifest validation | preserved | `validate_build_manifest` before link and publish; AC06–AC10 |
| 6 | Compiler and runtime ABI identity validation | preserved | canonical ABI fingerprints, three dedicated tests |
| 7 | Source and native dependency consistency | preserved | `verify_build_inputs`, `native_input_fingerprint`; two tamper tests |
| 8 | Complete deterministic link-input validation | preserved | ordered `links` comparison against the expected list |
| 9 | Approved per-module C17 architecture | preserved | `separate_module_headers_are_public_only_and_entry_is_dedicated`, `module_symbols_are_stable_across_relocation_…` |
| 10 | Exactly one shared runtime | preserved | `separate_runtime_interface_keeps_private_registries_in_one_runtime_unit`, `separate_runtime_registry_is_authoritative_across_modules` |
| 11 | Native compilation staging isolation | preserved | `native_<hash>.o/.obj` written to staging only; `link_objects` consumes staging paths |
| 12 | Ordinary-build test instrumentation isolation | preserved | `#[cfg(feature = "test-support")]` around `test_pause` and fault hooks; `ordinary_binary_ignores_legacy_test_environment` passes in the ordinary configuration |
| 13 | Single-unit compilation remains the default | preserved | no flag added; `EC_SEPARATE_COMPILATION=1` is the only selector |
| 14 | Experimental separate compilation selection | preserved | `run_and_build_honor_the_separate_selector_in_both_profiles`, `backend_trace_detects_a_bypassed_selector` |
| 15 | Existing French and English semantics | preserved | no lexer, parser, semantic, ELib or example file is in the commit; `git diff` proves the change set is five paths |
| 16 | Incremental object reuse remains disabled | preserved | build path writes → validates → links → publishes; no manifest read-back, no cache directory, no reuse branch |

No new language feature, public ABI, package format, CLI flag or compiler
architecture change is included. ADR-023 and ADR-030 guarantees are preserved
and strengthened mechanically (hard-link backup, single rename); the ADR texts
themselves were not rewritten, because that is an architect decision.

---

## K. Remaining limitations and unresolved findings

1. **The implementation is not published.** The decisive limitation. No remote
   commit, no CI run, no independent access.
2. **Windows is unverified for every new code path.** Compile-checked only.
3. **Linux sanitizers have never run.** macOS Apple clang only.
4. **Windows sanitizer coverage does not exist** and is not claimed.
5. **A hostile filesystem mutation landing after the final input check and
   before the `rename` is not detected.** Documented in closure report §5.4.
6. **Machine-crash (power-loss) consistency is not claimed.** Process-kill
   consistency is tested; power-loss durability is not.
7. **Network filesystems are unevaluated** for lock semantics.
8. **Contention is observed, not stress-tested** at scale.
9. **The before/after C01 demonstrations are local**, not independently
   reproduced.
10. **Two documentation inaccuracies in the closure report** are recorded, not
    edited, in the matrix's "Corrections" table: the §11 attribution of the
    edited assertion to `separate_compilation.rs` (it is in `driver.rs`) and the
    omission of the superseded unit-test name.
    `build_manifest_validation_rejects_incomplete_duplicate_and_tampered_data`
    was replaced by a strictly stronger round-trip test — a replaced test, not a
    deleted or skipped one.
11. **Two Phase 1 documents were appended to but are not committed** (see §C.2);
    their Phase 2 text is preserved only inside the review-package diff.
12. **The report PDF is not committed**; it is a generated binary recorded by
    hash.

---

## L. Working-tree integrity and preservation of unrelated user work

- HEAD before this order: `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`.
- HEAD now: `3d65cb7b033c6181773ed9e0e0698d859ceb0da2`, a direct child of the
  baseline. No amend, rebase, reset, squash, tag or force operation was used.
- 122 pre-existing untracked entries remain untracked and unmodified: Phase 1
  documents, `docs/development/evidence/devbridge-phase01/`,
  `DB-P01-001-Phase01-Evidence.zip`, `E Language Promo/`,
  `E Language Report/` (older reports plus the new delivery PDF), `reports/`,
  `scripts/render_report_pdf.py`.
- Full classification with per-file size and SHA-256:
  `review-package/inventory.tsv`.
- No secret, token, credential or machine-specific path was staged. A scan of
  the five implementation files for `api_key`, `secret`, `token`, `password`,
  private-key markers, `ghp_` and `sk-` returned no matches.
- No file was deleted by commit 1 (`--diff-filter=D` empty).

---

## M. Exact GitHub source and evidence locations

### M.1 Source (after the push succeeds)

```text
https://github.com/ansfidine/E-Language/tree/feature/do025-separate-compilation
https://github.com/ansfidine/E-Language/commit/3d65cb7b033c6181773ed9e0e0698d859ceb0da2
https://github.com/ansfidine/E-Language/blob/feature/do025-separate-compilation/compiler/cli/src/driver.rs
https://github.com/ansfidine/E-Language/blob/feature/do025-separate-compilation/compiler/fslock/src/lib.rs
https://github.com/ansfidine/E-Language/blob/feature/do025-separate-compilation/compiler/cli/tests/publication_safety.rs
https://github.com/ansfidine/E-Language/blob/feature/do025-separate-compilation/compiler/cli/tests/separate_compilation.rs
https://github.com/ansfidine/E-Language/blob/feature/do025-separate-compilation/scripts/sanitizers.sh
```

Until the push is approved these URLs return the baseline content or 404 for the
new test file. They are written here as the intended target, not as proof.

### M.2 Evidence (local paths, valid now)

| Artefact | Path (relative to project root) |
|---|---|
| This report | `docs/development/DO0252_DELIVERY_AND_CI_REPORT.md` |
| Engineering report | `docs/development/DO0252_FINAL_CLOSURE_REPORT.md` |
| Traceability | `docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md` |
| Evidence handover | `docs/development/DO0252_EVIDENCE_HANDOVER.md` |
| AC01–AC28 matrix | `docs/development/evidence/do0252-final-closure/review-package/04-ac01-ac28-evidence-matrix.md` |
| Retained C01–C03 logs | `docs/development/evidence/do0252-final-closure/` |
| Review package (diff, inventory) | `docs/development/evidence/do0252-final-closure/review-package/` |
| Delivery gate logs | `docs/development/evidence/do0252-delivery-commit/logs/` |
| Delivery gate summary | `docs/development/evidence/do0252-delivery-commit/gates.tsv` |
| Delivery report PDF | `E Language Report/E-Language-Technical-Report-DO025.2-Delivery-and-CI.pdf` |

Sizes and SHA-256 for every committed evidence file:
`docs/development/evidence/do0252-delivery-commit/SHA256SUMS`.

---

## N. Independent architectural acceptance status

**Not granted, not claimed, not implied.**

This order explicitly reserves final acceptance to the independent architect and
forbids declaring Phase 2 complete. Nothing in this report is an acceptance.
What an architect can review today, locally, is the complete implementation diff,
the new regression file, the C01 before/after demonstration, the AC01–AC28 matrix
and the gate logs. What the architect cannot yet review is the actual GitHub
source and exact-commit CI, because the push was refused by the execution
harness.

Phase 2 acceptance requires, at minimum:

1. the owner approving the push so the branch carries `3d65cb7`;
2. three green `Quality (…)` jobs on that exact SHA, recorded with run ID, job
   IDs and conclusions;
3. the architect's independent inspection of the source, the tests, the
   architecture contracts and the AC matrix;
4. a decision on the Windows gaps in §K.2 and §K.4.

---

## Appendix — one-command reproduction

```bash
cd "/Users/ansfidine/Desktop/Projects/E Language"

# implementation identity
git rev-parse HEAD
for f in compiler/fslock/src/lib.rs compiler/cli/src/driver.rs \
         compiler/cli/tests/separate_compilation.rs \
         compiler/cli/tests/publication_safety.rs scripts/sanitizers.sh; do
  shasum -a 256 "$f"
done

# retained evidence integrity
shasum -a 256 -c docs/development/evidence/do0252-final-closure/SHA256SUMS
sh docs/development/evidence/do0252-final-closure/review-package/verify-package.sh

# this run's gates
cat docs/development/evidence/do0252-delivery-commit/gates.tsv
```

Expected: the five hashes of §B.3, `21 of 21` and `review package: all checks
passed`, and seven rows in `gates.tsv` with exit code `0`.
