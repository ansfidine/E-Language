# DO025.2 — Prepared commit set and three-platform CI plan

**Status: prepared, not executed.** No commit, stage, push, merge, tag, release,
branch or worktree was created. This file exists so that, once the owner
authorises it, the exact bytes and commands are already fixed.

Baseline: `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
Branch: `feature/do025-separate-compilation` (as recorded in the report)

## 1. Commit set A — the implementation (the bytes the review must judge)

These five paths are the complete Phase 2 implementation and regression change:

```text
compiler/fslock/src/lib.rs                    modified   8,706 bytes
compiler/cli/src/driver.rs                    modified 117,845 bytes
compiler/cli/tests/separate_compilation.rs    modified  40,825 bytes
compiler/cli/tests/publication_safety.rs      new       21,878 bytes
scripts/sanitizers.sh                         modified  25,598 bytes
```

Exact commands that would be used, and only after authorisation:

```bash
git add compiler/fslock/src/lib.rs \
        compiler/cli/src/driver.rs \
        compiler/cli/tests/separate_compilation.rs \
        compiler/cli/tests/publication_safety.rs \
        scripts/sanitizers.sh
git diff --cached --stat
git diff --cached --check
git commit -m "fix(do025.2): close C01-C03 publication, manifest and two-backend gaps"
```

Suggested message alternatives, if the owner prefers smaller commits:
`fix(publication): ...` for `fslock` + `driver` publication code,
`fix(manifest): ...` for the manifest code, `test(publication): ...` for
`publication_safety.rs`, `test(sanitizers): ...` for the harness. The change is
coherent as one commit because the regression tests and the code they exercise
share one protocol.

## 2. Commit set B — the evidence (optional, owner's choice)

```text
docs/development/DO0252_FINAL_CLOSURE_REPORT.md
docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md
docs/development/DO0252_EVIDENCE_HANDOVER.md
docs/development/evidence/do0252-final-closure/            (19 + 7 files)
docs/development/DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md      (appended §31)
docs/development/PHASE01_ARCHITECT_HANDOVER.md              (appended note)
E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf
```

Recommendation: commit set A first, run CI, and commit the evidence only after the
architecture decision, so the reviewed revision contains code and tests without
1.3 MB of PDF. Either choice is the owner's; nothing here decides it.

**Do not commit** the 122 pre-existing untracked entries, the 3 DevBridge report
files, or this review package. They are not part of the change set.

## 3. What CI would actually prove

`.github/workflows/ci.yml` already runs, on `ubuntu-latest`, `macos-latest` and
`windows-latest`, with `EC_REQUIRE_NATIVE_TESTS=1`:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace --features ec-cli/test-support
cargo build --workspace
./scripts/sanitizers.sh          (skipped on Windows by `if: runner.os != 'Windows'`)
```

That covers, on three operating systems: formatting, lint, both test
configurations with native fixtures mandatory, a debug build, and ASan/UBSan on
Ubuntu and macOS. It is exactly the cross-platform evidence the review asks for.

### 3.1 Windows: be precise about what will run

`publication_safety.rs` is not uniformly cross-platform. Five of its twelve tests
are `#[cfg(unix)]` or `#[cfg(all(unix, feature = "test-support"))]`:

| Test | Windows |
|---|---|
| `compiler_refuses_to_publish_over_a_lock_resource` | does not compile |
| `lock_resource_replacement_is_detected_before_publication` | does not compile |
| `process_killed_during_install_preserves_the_previous_executable` | does not compile |
| `process_killed_while_holding_the_lock_allows_a_restart` | does not compile |
| `symlinked_destination_is_published_through_the_link` | does not compile |

So Windows CI will run **7 of 12** publication-safety tests in the `test-support`
configuration and **2 of 3** in the ordinary configuration. The Windows-specific
code paths added by this order — `FILE_SHARE_DELETE`-less share mode, volume/file
index identity, `MoveFileExW` replacement, the hard-link backup — are therefore
**compile-checked but not exercised** by the prepared CI.

This is a limitation of the existing test selection, not a new defect. If the
architect wants C01 exercised on Windows, that requires new Windows tests, which
this order did not authorise and which are not proposed here as a silent change.

### 3.2 Two local gates that CI does not repeat

| Local gate | In CI? |
|---|---|
| `cargo clippy … --features ec-cli/test-support -- -D warnings` (02b) | No — CI lints only the ordinary configuration. |
| `cargo build --workspace --release` (05b) | No — CI builds debug only. |

Both passed locally. Adding them to CI is a workflow change and is not proposed
here; it would need its own authorisation.

## 4. Expected commands and how to read the result

A future authorised run would be:

```bash
git push origin feature/do025-separate-compilation
gh run watch --exit-status
gh run view --log
```

Expected: three `Quality (<os>)` jobs, each green. On Windows the sanitizer step
is skipped by design. A red Ubuntu sanitizer job would mean the GCC path of
`scripts/sanitizers.sh`, which has never run here, needs work; a red Windows
`cargo test` would most likely be the PDB/file-locking or native-library
resolution paths.

Record, per job: run URL, head SHA, conclusion, and the `test result:` totals. Do
not describe historical runs on `57c489f` as verification of this change.

## 5. Rollback

If CI fails, the change set is uncommitted and recoverable from this working tree.
No destructive command is prepared or recommended. `git restore` on the four
tracked files would discard the Phase 2 work and must not be used without an
explicit owner decision and a copy of the diff in
`review-package/01-phase2-tracked.diff`.
