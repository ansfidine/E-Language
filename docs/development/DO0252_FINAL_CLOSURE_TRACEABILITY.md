# DO025.2 — Final Closure Requirement-to-Evidence Traceability

**Order:** DO025.2 final safety and architecture closure (plan 1, Phase 2)
**Baseline:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
**Companion:** `DO0252_FINAL_CLOSURE_REPORT.md`
**Evidence root:** `docs/development/evidence/do0252-final-closure/`

Status vocabulary: **Implemented**, **Locally verified**, **Awaiting remote CI**,
**Unresolved**, **Deferred**. "Independently verified" is used only where an
external party actually inspected the evidence; nothing here carries it.

## Acceptance criteria

| AC | Requirement | Status | Evidence |
|---|---|---|---|
| AC01 | Existing OS-backed destination locking preserved | Locally verified | `compiler/fslock/src/lib.rs` (`flock`/`LockFileEx`, no unlink, no truncation); `destination_locks_serialize_the_same_output_and_clean_up`, `inert_lock_metadata_is_never_used_to_steal_a_lock`, `killed_lock_holder_releases_the_destination_for_restart`, `process_killed_while_holding_the_lock_allows_a_restart` |
| AC02 | Compiler publication cannot replace protected lock resources | Locally verified | `is_reserved_lock_resource` + `validate_output_target` + `DestinationLock::acquire`; `compiler_refuses_to_publish_over_a_lock_resource` (asserts unchanged device/inode and still-blocked destination) |
| AC03 | Destination alias handling preserves mutual exclusion | Locally verified | `resolve_publish_target`; `symlinked_destination_is_published_through_the_link` (link and target serialize on one lock); `symlinked_destination_resolves_to_the_locked_object`; hard-linked **inputs** still rejected by device/inode identity |
| AC04 | Actual competing compiler processes are tested | Locally verified | `competing_compiler_processes_cannot_publish_concurrently` spawns real `ec` processes for both backends; `competing_builds_are_locked_out_without_replacing_the_previous_output` |
| AC05 | Interrupted publication preserves or deterministically recovers the previous executable | Locally verified | Hard-link backup + single atomic rename; `process_killed_during_install_preserves_the_previous_executable` (SIGKILL at a deterministic pause, destination never absent, next build recovers); `interrupted_install_keeps_the_previous_artifact_at_the_destination` |
| AC06 | Manifest metadata validated against authoritative expected build inputs | Locally verified | `expected_manifest`, `BuildManifest`, `compare_build_manifest`; `build_manifest_round_trips_and_rejects_valid_looking_but_incorrect_metadata` (28 mutation classes) |
| AC07 | Source and relevant native input consistency enforced and documented | Locally verified | `verify_source_snapshot` on both backends, `native_input_fingerprint`, `verify_build_inputs`, `verify_manifest_against_inputs`; `source_change_during_the_build_is_refused` (both backends), `native_input_change_during_the_build_is_refused`; boundary documented in report §5.4 |
| AC08 | Valid-looking incorrect manifest metadata is rejected | Locally verified | Unit cases for wrong compiler, runtime ABI, toolchain, toolchain version, source digest, dependency digest, module source digest, interface digest, capabilities, math library, object size/digest; end-to-end `rejected_manifest_never_publishes_an_executable` |
| AC09 | Complete ordered link inputs validated | Locally verified | `links == expected.links` in `compare_build_manifest` (order, duplicates, extra entries); mutation cases "reordered link inputs" and "unexpected link input" |
| AC10 | Invalid manifests cannot publish executables | Locally verified | Validation runs before `link_objects`; `rejected_manifest_never_publishes_an_executable` asserts byte-identical previous executable and still-correct output; `failed_separate_manifest_or_link_preserves_the_previous_executable` retained |
| AC11 | Applicable runtime safety fixtures exercise both backends | Locally verified (macOS clang) | `scripts/sanitizers.sh` differential matrix, report §6.4 |
| AC12 | Separate compilation proven without silent fallback | Locally verified | Trace assertions in `assert_separate_trace` (`backend=separate`, entry unit, module units, runtime unit, link order) for every separate fixture; `run_and_build_honor_the_separate_selector_in_both_profiles`, `backend_trace_detects_a_bypassed_selector` |
| AC13 | Dynamic-string sanitizer coverage restored | Locally verified | `diff_success tests/native/sanitizer_strings.e strings` plus explicit expected-bytes comparison on both backends |
| AC14 | Embedded NUL output verified with binary-safe comparison | Locally verified | `cmp`-only comparison and `od -An -c` diagnostics; expected file written with `printf '%b' 'A\0B\n3\nagain\n'`; `sanitizer_dynamic_writing` file parity |
| AC15 | File, input, memory, collection, mathematics and native interoperability coverage demonstrated | Locally verified | Report §6.4 rows: file (3), input (1), memory (6), collection (2), mathematics (1), native (1), plus aggregates/ABI, control flow, arithmetic, indexing/null, modules |
| AC16 | Supported Linux and macOS sanitizer gates pass | **Partially available**: macOS executed locally; Linux awaiting CI | `06-sanitizers.log` (macOS, Apple clang). Ubuntu run: awaiting remote CI. Windows: explicitly excluded and labelled |
| AC17 | Windows-specific regression coverage preserved | Preserved; **awaiting remote CI execution** | No Windows host here. Existing Windows-relevant tests retained (`competing_builds_...`, PDB isolation, native library resolution, `ordinary_binary_ignores_legacy_test_environment`); new cross-platform tests in `publication_safety.rs`; Windows-only share-mode/file-index code is compile-checked only through CI |
| AC18 | Existing public language syntax and APIs unchanged | Locally verified | No lexer/parser/semantic/ELib file modified; `git status` shows only the files listed in report §11 |
| AC19 | Existing architecture contracts remain satisfied | Locally verified | Report §10; generated layout, object isolation, one runtime, privacy, link order, default backend, naming all unchanged |
| AC20 | Ordinary compiler builds exclude test instrumentation | Locally verified | `ordinary_binary_ignores_legacy_test_environment` sets every fault/pause/corruption variable, asserts success, asserts no marker file, asserts a protected file is untouched |
| AC21 | Mandatory local quality gates pass | Locally verified | `gates.tsv` + per-gate logs (report §7) |
| AC22 | Existing tests not weakened or removed | Locally verified | `git diff compiler/cli/tests/separate_compilation.rs` shows additions plus one strengthened assertion; no test deleted, skipped or ignored; sanitizer single-unit cases retained |
| AC23 | No incremental compilation or cache reuse introduced | Locally verified | No manifest read after write; no cache path; no reuse code; `dependencies_complete=false` still enforced; no DO026 surface added |
| AC24 | Historical evidence and user files preserved | Locally verified | Report §1; Phase 1 documents appended to only; untracked inventory unchanged |
| AC25 | Complete implementation evidence retained | Locally verified | Raw logs in `docs/development/evidence/do0252-final-closure/`; consolidated PDF; checksums in the inventory below |
| AC26 | Exact-commit cross-platform CI verified before final acceptance | **Awaiting remote CI** | Not obtainable: publication to GitHub is not authorised by this order. Implementation is prepared for an authorised CI run |
| AC27 | All limitations and unavailable verification evidence disclosed | Locally verified | Report §9 |
| AC28 | Phase 1 owner-approved evidence-review limitation accurately recorded | Locally verified | `DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` §31; `PHASE01_ARCHITECT_HANDOVER.md` note |

## Order sections

| Order section | Requirement | Where |
|---|---|---|
| §4 | Pre-implementation inspection | Report §1–§2 |
| §5.1 | Preserve OS-backed locking | AC01 |
| §5.2 | Lock resource replaceable / publication window | Report §2.1–§2.2 |
| §5.3 | Protection, identity policy, aliases, atomic replacement, recovery | Report §4 |
| §5.4 | C01 regression tests | `compiler/cli/tests/publication_safety.rs`; AC01–AC05 |
| §6.2 | Presence-only manifest fields | Report §5 |
| §6.3 | Authoritative expectation and binding list | Report §5.1 |
| §6.4 | C02 regression tests | `driver.rs` unit tests; `separate_compilation.rs` additions; `publication_safety.rs` |
| §6.5 | No incremental compilation | AC23 |
| §7.2 | Two-backend verification architecture, no silent fallback | Report §6.1–§6.3; AC12 |
| §7.3 | Runtime coverage groups | Report §6.4 |
| §7.4 | Sanitizers, restored string fixture, binary-safe comparisons, honest Windows statement | Report §6.2–§6.5; AC13–AC16 |
| §8 | Architecture preservation | Report §10; AC19 |
| §9 | Language/API compatibility | AC18 |
| §10 | Test integrity | AC22 |
| §11 | Quality gates | Report §7 |
| §12 | Cross-platform verification | AC26; Report §9.1–§9.2 |
| §13 | Benchmarks preserved | `docs/development/DO0252_BENCHMARKS.md` unchanged; no performance claim added |
| §14 | Documentation deliverables | This file + `DO0252_FINAL_CLOSURE_REPORT.md` |
| §15 | Evidence delivery | Report §13; inventory below |
| §16 | Acceptance criteria | AC01–AC28 above |
| §17 | Authorization boundary | `git status`: no commit/push/merge/tag/release; no new worktree or project directory |
| §18 | Completion requirement | Report §14 (review actions); Phase 2 not declared accepted |

## Test-count reconciliation

Counts are taken from the `test result:` lines of the retained logs and summed per
binary, never from a combined total. See report §8 for the exact method.

| Run | Binaries | Passed | Failed | Ignored | Log |
|---|---:|---:|---:|---:|---|
| `cargo test --workspace` | 48 | **706** | 0 | 0 | `03-test-ordinary.log` |
| `EC_REQUIRE_NATIVE_TESTS=1 cargo test --workspace` | 48 | **706** | 0 | 0 | `03b-test-ordinary-native-required.log` |
| `cargo test --workspace --features ec-cli/test-support` | 48 | **725** | 0 | 0 | `04-test-support.log` |
| `EC_REQUIRE_NATIVE_TESTS=1 … --features ec-cli/test-support` | 48 | **725** | 0 | 0 | `04b-test-support-native-required.log` |

Baseline reconciliation: 699 → 706 ordinary (+4 new `driver.rs` unit tests, +3
ordinary-only publication-safety tests) and 707 → 725 controlled (+4, +12
publication-safety tests, +2 manifest-binding tests). No test removed, skipped or
weakened.

<!-- COUNTS -->

## Evidence inventory

All raw logs are retained under `docs/development/evidence/do0252-final-closure/`
(size in bytes, SHA-256):

| File | Bytes | SHA-256 |
|---|---:|---|
| `00-environment.log` | 1043 | `266615e323320715afc372be3c9c2026a6b4defee6a8065fa1991444ae0e654f` |
| `01-fmt.log` | 111 | `13e0fe9f4d9deb08e53de172f4dd8460c40a82933d213a5b4234001f0fcac2b2` |
| `02-clippy.log` | 297 | `02370773e9e585a32b4a23a9be3e3b7e60bc1f0dbb2abd6ea3ed514381efd23d` |
| `02b-clippy-test-support.log` | 328 | `b7a5b11cb26d32e22db32f21003d9cae4460d054b902fa26dcd5c607c67948cc` |
| `03-test-ordinary.log` | 59029 | `83d0dc9c5d626817832b2a1316595e0dff2f9a3e3dea923cf643077f772dbf9f` |
| `03b-test-ordinary-native-required.log` | 58968 | `4c22a1a880f45f2080791ac243ff1cf61e31d8ef35e46d6e84c3e09375152752` |
| `04-test-support.log` | 60428 | `79dc8b8ab5898cecd25283f7ac905f27f06fc644ad28b80ce8b599e82a7e9d41` |
| `04b-test-support-native-required.log` | 60464 | `d50052b0937e34e1d9f80bc48c582dcd0935088da713b462384fde59967e0e79` |
| `05-build.log` | 180 | `7d9b26d178c208530fafc9aad757f6c52c5208359f91c687cae2e69b9a17f02e` |
| `05b-build-release.log` | 267 | `9670983c89a62be5c40ab4e6fa31936ab06236eda16a351e2c584cc67b8854d5` |
| `06-sanitizers.log` | 16917 | `7b0fd726bb714f39f234e6b5e9858efc09c54bc846b1442c77a3c39f60188c7f` |
| `07-c17-strict.log` | 493 | `2800233e3ee4691f8e15ee036290633ebdf39e3a4f701459b01faeb1a453e3f8` |
| `08-publication-safety.log` | 1244 | `51d78c7d5a1f7adef03fbeedcac582e3759fe65ebc4c1b76092a26ebeb622d69` |
| `09-separate-compilation.log` | 1795 | `6a0bd196f0752aad61efc78221ef350019464e9d008a66d4d5ea787467c84667` |
| `10-before-fix-c01.log` | 2129 | `fc9633018e264b88191d8ff2c2111e80925dba55a93acc4c89ca6fa7337492a0` |
| `11-before-fix-c01-interruption.log` | 1942 | `611201b0d96738d31f31cacf93a2c0c83305c1d83f7fe376f50ad052a0cf1671` |
| `gates.tsv` | 782 | `599ff80ec6cb34c5dbbf0e35d1b282c85016d6c793c47f646abc3ee18c6504d2` |
| `run-gates.sh` | 1930 | `4f6d6ccc00fc97c5f77b1b67b3081c9aa045c541adf1c46ca98f653549269122` |

The `10-` and `11-` logs are the "before fix" demonstrations: the reserved
lock-resource guard and the atomic publication protocol were temporarily reverted,
the corresponding regression test was executed and **failed**, the change was
restored, and the same test passed. The final tree is byte-identical to the
pre-experiment tree (verified by SHA-256 of `compiler/cli/src/driver.rs`).

Consolidated engineering report (PDF):

```text
E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf
```

Because the PDF is rendered from this document, the PDF's own checksum cannot be
embedded in it. The size and SHA-256 of the PDF, of
`docs/development/DO0252_FINAL_CLOSURE_REPORT.md` and of this file are recorded in

```text
docs/development/evidence/do0252-final-closure/SHA256SUMS
```

together with every evidence file above, generated after the final PDF render.
