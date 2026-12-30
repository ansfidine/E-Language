# DO025.2 — AC01–AC28 acceptance evidence matrix

**Order:** `0b67e854-db3a-4740-82d3-c6404705d223` (DO025.2 final safety and
architecture closure)
**Baseline:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
**Purpose:** answer MAJOR item 4 of the review: for each acceptance criterion,
name the implementing function, the regression test, the result actually observed
in a retained log, and what remains unproven.

Reading rules:

- **Observed** means a line in a retained log under
  `docs/development/evidence/do0252-final-closure/`. Log names are given for every
  row.
- Unit tests inside the `ec-cli` library binary are not printed by name in the
  logs; they are counted in the per-binary `test result:` totals. Where a row
  relies on such a test, the row says so instead of claiming a named pass line.
- Nothing in this table is an architectural acceptance. The architect's
  independent inspection is still outstanding for every row.
- "Not executed" is used only where a gate did not run here.

Abbreviations: `08` = `08-publication-safety.log`, `09` =
`09-separate-compilation.log`, `06` = `06-sanitizers.log`, `03`/`03b` = ordinary
test runs, `04`/`04b` = `test-support` test runs.

## C01 — lock protection and atomic publication

| AC | Requirement | Implementing code | Regression test(s) | Observed result | Remaining limitation |
|---|---|---|---|---|---|
| AC01 | OS-backed destination locking preserved | `compiler/fslock/src/lib.rs`: `FileLock::acquire` (`flock` / `LockFileEx`), `Drop` releases only, no unlink, no truncation; `LockIdentity` | `destination_locks_serialize_the_same_output_and_clean_up`, `inert_lock_metadata_is_never_used_to_steal_a_lock` (driver unit tests); `killed_lock_holder_releases_the_destination_for_restart` (09); `process_killed_while_holding_the_lock_allows_a_restart` (08) | Pass. `09` 18/18, `08` 12/12; unit tests counted in `04b` (725 passed, 0 failed, 0 ignored). | No network-filesystem evaluation (§2.3 of the report). |
| AC02 | Publication cannot replace a protected lock resource | `is_reserved_lock_resource`, `lock_resource_name`, `validate_output_target`, `DestinationLock::acquire` | `compiler_refuses_to_publish_over_a_lock_resource` (08); `reserved_lock_resources_are_never_publish_destinations` (driver unit) | Pass in `08` (`... ok`, 12/12, exit 0). Against the guard-disabled tree the same test **failed** (`10-before-fix-c01.log`: `publishing over a lock resource must fail`, exit 101), then passed after restoration (exit 0). | The before/after log is a local demonstration, not an independent reproduction. |
| AC03 | Destination aliases keep mutual exclusion | `resolve_publish_target`, `canonical_lock_target`, `paths_refer_to_same_file` | `symlinked_destination_resolves_to_the_locked_object` (driver unit); `symlinked_destination_is_published_through_the_link` (08); `competing_builds_are_locked_out_without_replacing_the_previous_output` (09) | Pass. `08` and `09` both 0 failed; symlink test is Unix-gated and ran here. | Windows reparse-point behaviour not executed. |
| AC04 | Real competing compiler processes are tested | `DestinationLock`, `BuildLayout::verify_locks` | `competing_compiler_processes_cannot_publish_concurrently` (08, spawns real `ec`), `competing_builds_...` (09) | Pass in `08`/`09`; both tests appear as `... ok` in the retained logs. | Contention is observed, not stress-tested at scale. |
| AC05 | Interrupted publication preserves or recovers the previous executable | `publish_file` (hard-link backup, single `rename`, rollback), `test_pause` | `process_killed_during_install_preserves_the_previous_executable` (08); `interrupted_install_keeps_the_previous_artifact_at_the_destination` (driver unit); `failed_separate_manifest_or_link_preserves_the_previous_executable` (09) | Pass in `08`. Against the rename-away protocol the test **failed** (`11-before-fix-c01-interruption.log`: `the destination must never disappear`, exit 101), then passed after restoration (exit 0). | Machine-crash (power loss) consistency not claimed; see AC16 limits. |

## C02 — authoritative manifest and build inputs

| AC | Requirement | Implementing code | Regression test(s) | Observed result | Remaining limitation |
|---|---|---|---|---|---|
| AC06 | Manifest metadata validated against authoritative build inputs | `expected_manifest`, `BuildManifest::{render,parse}`, `compare_build_manifest`, `verify_manifest_objects` | `build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata` (driver unit) | Pass; counted in `04b` (725/0/0). Log does not print the individual name. | Comparison is field-complete by construction, not exhaustively proven. |
| AC07 | Source and native-input consistency enforced and documented | `verify_build_inputs`, `verify_manifest_against_inputs`, `native_input_fingerprint`, `analysed_sources_digest` | `source_change_during_the_build_is_refused`, `native_input_change_during_the_build_is_refused` (08) | Both `... ok` in `08`. | A write landing after the final check and before the rename is not detected (documented §5.4). |
| AC08 | Valid-looking incorrect metadata is rejected | `BuildManifest::parse` strictness, `compare_build_manifest`, `validate_build_manifest` | 28 mutation classes inside the round-trip unit test; `rejected_manifest_never_publishes_an_executable` (08) | Pass in `04b` (unit) and `08` (`... ok`). | The 28 classes are asserted in code; the log shows the aggregate pass, not each class. |
| AC09 | Complete ordered link inputs validated | `compare_build_manifest` (`links == expected.links`) | "reordered link inputs" and "unexpected link input" cases of the round-trip unit test | Pass within `04b` totals. | Same as AC08: aggregate evidence only. |
| AC10 | Invalid manifests cannot publish | `validate_build_manifest` called before `toolchain::link_objects` and `layout.publish` (driver.rs, build path) | `rejected_manifest_never_publishes_an_executable` (08); `failed_separate_manifest_or_link_preserves_the_previous_executable` (09) | Both `... ok`; `09` 18/18. | Verified on this host only. |
| AC11 | Runtime safety fixtures exercise both backends | `scripts/sanitizers.sh` differential matrix | Matrix cases in `06` | Pass: `06` exit 0; 31 separate builds, 31 trace verifications, 33 backend-identical assertions, 0 sanitizer reports. | macOS Apple clang only (see AC16). |
| AC12 | Separate compilation proven without silent fallback | `trace_build`, `assert_separate_trace` in the harness | `run_and_build_honor_the_separate_selector_in_both_profiles`, `backend_trace_detects_a_bypassed_selector` (09); trace assertions in `06` | Pass: `09` 18/18; `06` contains 31 `trace verified (backend=separate, ...)` lines. | The trace hook exists only in the non-default `test-support` build. |
| AC13 | Dynamic-string sanitizer coverage restored | `scripts/sanitizers.sh` lines 486–490 (`diff_success ... strings`) | `strings` differential case; explicit expected-bytes comparison on both backends | Pass: `06` `strings stdout, stderr and exit status identical across backends`, exit 0. | Expected bytes are fixed in the harness; the fixture is not parameterised. |
| AC14 | Embedded NUL output compared binary-safely | `compare_bytes` (`cmp` + `od -An -c` diagnostics), `printf '%b' 'A\0B\n3\nagain\n'` | `sanitizer_strings` single-unit and separate comparisons | Pass: no `od` diagnostic was emitted, which is what a successful `cmp` looks like; `06` exit 0. | Absence of the diagnostic is indirect evidence; the harness has no "NUL present" assertion line. |

## C03 and cross-cutting requirements

| AC | Requirement | Implementing code | Regression test(s) | Observed result | Remaining limitation |
|---|---|---|---|---|---|
| AC15 | File/input/memory/collection/math/native coverage demonstrated | `scripts/sanitizers.sh` groups | 31 differential cases (file 3, input 1, memory 6, collections 2, math 1, native 1, plus the rest) | Pass in `06` (exit 0). | Group counts are as listed in report §6.4; the log names each case. |
| AC16 | Linux and macOS sanitizer gates pass | same | `06` (macOS) | macOS pass. **Linux not executed here.** | Outstanding: Ubuntu run of `scripts/sanitizers.sh`. |
| AC17 | Windows regression coverage preserved | Windows branches in `fslock` and `driver`; existing Windows-relevant tests | `competing_builds_...`, `ordinary_binary_ignores_legacy_test_environment`, new cross-platform tests in `publication_safety.rs` | Preserved in source; **no Windows execution here**. | Outstanding: Windows CI, including the new tests. |
| AC18 | Public language syntax and APIs unchanged | — (no language file touched) | `git diff` of the baseline | Observed: the diff touches only `compiler/fslock/src/lib.rs`, `compiler/cli/src/driver.rs`, `compiler/cli/tests/separate_compilation.rs`, `scripts/sanitizers.sh`, plus the new test file. No lexer/parser/semantic/ELib file. | A diff is a structural argument, not a behavioural test. |
| AC19 | Architecture contracts satisfied | generated layout, object isolation, single runtime, link order | `separate_runtime_interface_keeps_private_registries_in_one_runtime_unit`, `separate_module_headers_are_public_only_and_entry_is_dedicated`, `separate_backend_matches_single_unit_for_multiple_modules`, `module_symbols_are_stable_...` (09) | Pass: `09` 18/18. | Relocation stability is tested within one host. |
| AC20 | Ordinary builds exclude test instrumentation | `#[cfg(feature = "test-support")]` gates around `test_pause` and fault hooks | `ordinary_binary_ignores_legacy_test_environment` (03/03b/09) | Pass in `03b` ordinary run (706/0/0) and `09`. | The test sets the legacy variables it knows about. |
| AC21 | Mandatory local quality gates pass | — | `gates.tsv` (13 rows) | All 13 rows exit 0 (`gates.tsv`); see `verification/` copies. | Local only. |
| AC22 | Existing tests not weakened or removed | — | diff review of the four files | Observed: `compiler/cli/tests/separate_compilation.rs` has **189 insertions and 0 deletions**. In `driver.rs`, one unit test was **superseded**: `build_manifest_validation_rejects_incomplete_duplicate_and_tampered_data` was replaced by `build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata`, and in `publication_faults_preserve_destinations_and_recovery_artifacts` the assertion `assert!(!executable.exists())` became `assert_eq!(fs::read(&executable)…, b"OLD-EXE")`. No test is deleted, skipped or `#[ignore]`d. | Two documentation inaccuracies are corrected here: report §11 attributes the edited assertion to `separate_compilation.rs` (it is in `driver.rs`) and does not mention the superseded unit-test name. The replacement is strictly stronger, but "no test replaced" would be inaccurate. |
| AC23 | No incremental compilation or cache reuse introduced | build path writes, validates, links, publishes; no manifest read-back; no cache directory | structural inspection of `driver.rs` build path; `dependencies_complete=false` rejection case | Observed: `validate_build_manifest` is called once in production, immediately after `write_build_manifest`, before linking. No reuse path exists. | Structural inspection, not a runtime assertion. |
| AC24 | Historical evidence and user files preserved | — | `inventory.tsv` | Observed: 122 untracked entries predate this order (Phase 1 documents, evidence archive, promo/report assets, prior DevBridge reports); none is modified by the Phase 2 change set. Two documents were appended, not rewritten (`03-phase2-appended-docs.diff`). | "Pre-existing" is established by the Phase 1 archive where a copy exists, and otherwise by content/mtime; see limitations in `README.md`. |
| AC25 | Complete implementation evidence retained | — | raw logs + this package | Observed: the 18 raw evidence files plus the three documents verify against `SHA256SUMS` (21 entries, all OK). | The PDF cannot contain its own hash; the hash is in `SHA256SUMS`. |
| AC26 | Exact-commit cross-platform CI verified | — | none | **Not executed.** Publication is not authorised by this order and no historical run covers these uncommitted bytes. | Open blocker; see `05-commit-and-ci-plan.md`. |
| AC27 | Limitations and unavailable evidence disclosed | report §9, §6.4 exclusions | — | Observed in the report. | Corrections found while building this matrix are listed below. |
| AC28 | Phase 1 evidence-review limitation accurately recorded | `DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` §31; `PHASE01_ARCHITECT_HANDOVER.md` note | — | Observed; the appended text is in `03-phase2-appended-docs.diff`. | The handover note has no pre-Phase-2 archived copy, so it is identified by content rather than by byte diff. |

## Corrections to the closure report found while building this matrix

These are documentation errors only. No compiler behaviour is affected, and the
hashed report was **not** edited. They are recorded here so the architect reads
the numbers that the logs actually contain.

| # | Report statement | What the evidence shows |
|---|---|---|
| 1 | §11: "the one edited assertion (`!executable.exists()` → bytes) was **strengthened**" is listed under `separate_compilation.rs`. | That assertion is in `compiler/cli/src/driver.rs`, in `publication_faults_preserve_destinations_and_recovery_artifacts`. `separate_compilation.rs` has zero deleted lines. |
| 2 | §11 does not mention a replaced unit test. | `build_manifest_validation_rejects_incomplete_duplicate_and_tampered_data` was replaced by the stronger round-trip test in `driver.rs`. |
| 3 | §7 and §8.3: "69 `translate` compilations". | `06-sanitizers.log` contains 69 `wrote ...` lines in total and 31 `...-single.c` translations. 69 is the number of written C/fixture files, not of translate invocations. |
| 4 | Traceability §Evidence inventory: "final tree is byte-identical ... verified by SHA-256 of `driver.rs`". | No `driver.rs` digest is recorded in the retained logs. The restoration is evidenced by the second half of `10-`/`11-` (same test passes, exit 0). The digest is now recorded in `inventory.tsv`. |
| 5 | Traceability AC05 and report §4.7 cite `interrupted_install_keeps_the_previous_artifact_at_the_destination`. | That is a `driver.rs` unit test; the process-level kill test is `process_killed_during_install_preserves_the_previous_executable`. Both exist. |

## What this matrix does not assert

- It does not assert architectural acceptance of any row.
- It does not assert Linux, Windows or remote-CI behaviour.
- It does not assert that the 28 manifest mutation classes each have a printed
  pass line; they are asserted inside one unit test whose failure would change the
  binary's `test result:` line, and that line is 0 failed in `04b`.
