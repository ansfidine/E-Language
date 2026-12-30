# DO025.2 — Evidence handover for architectural review

**Responds to:** architectural review of development order
`0b67e854-db3a-4740-82d3-c6404705d223` (DO025.2 final safety and architecture
closure), Phase 2.
**Prepared:** 2026-12-30, by OpenCode (implementation engineer).
**Baseline:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
**State:** working tree uncommitted; nothing was committed, staged, pushed,
merged, tagged or released.

## 1. What this document is

This is a **handover index**, not a new execution report. It does three things:

1. names the exact bytes the architect asked to see, with size and SHA-256;
2. points at a read-only review package that contains the complete diff, the
   complete new regression file and the raw gate logs;
3. states which gates passed, which did not run, and what is still unproven.

No compiler, runtime, lexer, parser, semantic, codegen, ELib, test, sanitizer, CI
or build file was changed while this handover was assembled. The review's
instruction "no additional compiler changes" was followed: no new implementation
defect was established, so none was invented.

## 2. The three substantive documents (MAJOR 1)

All three exist locally now. They are **not** the same artefact as
`reports/2026-12-30-0216-do025-2-final-safety-and-architecture-closure/…pdf`,
which is the DevBridge execution summary that the review correctly described as
insufficient. The files below are the engineering report, its traceability
companion and the consolidated PDF rendered from them.

| Document | Exact local path (relative to the project root) | Bytes | SHA-256 |
|---|---|---:|---|
| Engineering report (Markdown) | `docs/development/DO0252_FINAL_CLOSURE_REPORT.md` | 46,766 | `d9911208b26c0687172bdc51c98b53d3c1c29183577a121224a522962b3dbb84` |
| Traceability (Markdown) | `docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md` | 13,439 | `30a0827a43b7a41cda5558cf4d13df5eddea19a02c2dc663408ca703026e21c7` |
| Consolidated report (PDF, 27 pages) | `E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf` | 1,343,004 | `065da4537f651196fe24fc9aef382f8b7c941337de1387249e6b057b1cb813b8` |

Absolute project root on the build machine:

```text
/Users/ansfidine/Desktop/Projects/E Language
```

so, for example, the PDF is at

```text
/Users/ansfidine/Desktop/Projects/E Language/E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf
```

Verification command (all three, plus every raw log, in one pass):

```bash
cd "/Users/ansfidine/Desktop/Projects/E Language"
shasum -a 256 -c docs/development/evidence/do0252-final-closure/SHA256SUMS
```

Observed on 2026-12-30: 21 of 21 entries `OK` (18 evidence files plus the three
documents above; `SHA256SUMS` cannot contain its own hash).

### 2.1 Transfer request

The previous two cycles ended with an execution summary reaching the architect
instead of these files. The engineering report is plain Markdown and the PDF is a
normal 1.3 MB file, so both are transferable as attachments.

**If DevBridge cannot transfer the exact bytes, the project owner must attach them
manually.** The files to attach, in this order, are:

1. `E Language Report/E-Language-Technical-Report-DO025.2-Final-Closure.pdf`
   (1,343,004 bytes, SHA-256 `065da4537f651196fe24fc9aef382f8b7c941337de1387249e6b057b1cb813b8`)
2. `docs/development/DO0252_FINAL_CLOSURE_REPORT.md`
   (46,766 bytes, SHA-256 `d9911208b26c0687172bdc51c98b53d3c1c29183577a121224a522962b3dbb84`)
3. `docs/development/DO0252_FINAL_CLOSURE_TRACEABILITY.md`
   (13,439 bytes, SHA-256 `30a0827a43b7a41cda5558cf4d13df5eddea19a02c2dc663408ca703026e21c7`)

Do not substitute this handover document for them. It is an index.

## 3. Read-only review package (MAJOR 2)

Root: `docs/development/evidence/do0252-final-closure/review-package/`

| File | Bytes | What it is |
|---|---:|---|
| `01-phase2-tracked.diff` | 137,091 | Complete diff of the four modified tracked files against `57c489f`, full blob indices. |
| `02-phase2-new-files.diff` | 22,777 | New-file diff of `compiler/cli/tests/publication_safety.rs` (613 lines) from `/dev/null`. |
| `03-phase2-appended-docs.diff` | 1,776 | The Phase 2 additions to `DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md`, diffed against its archived Phase 1 copy. |
| `new-files/compiler/cli/tests/publication_safety.rs` | 21,878 | The complete new file, byte-identical to the working tree. |
| `inventory.tsv` | — | 155 rows: 4 modified, 23 created by this order, 2 appended, 122 pre-existing, 3 external DevBridge report files, 1 handover document. Each row has size and SHA-256. The package directory itself is excluded here and covered by its own `SHA256SUMS`. |
| `verification/` | 19 files | Byte-identical copies of every raw gate log, `gates.tsv`, `run-gates.sh` and the evidence `SHA256SUMS`. |
| `04-ac01-ac28-evidence-matrix.md` | — | MAJOR 4. |
| `05-commit-and-ci-plan.md` | — | INFO: exact commit set and CI steps, not executed. |
| `verify-package.sh` | — | Read-only self-check of both checksum manifests and both diffs. |
| `SHA256SUMS` | — | Integrity of the package itself. |

Diff size in change terms: **2,023 insertions, 679 deletions across 4 tracked
files**, plus **613 new lines** in `publication_safety.rs`.

### 3.1 Existing user work versus Phase 2 changes

`inventory.tsv` classifies every entry. The rule used:

- **Phase 2 change set** = the four modified tracked files, the new
  `publication_safety.rs`, the two closure documents, the evidence directory, the
  PDF, and two append-only additions to pre-existing documents.
- **Pre-existing untracked work** (122 entries) = Phase 1 documents, the Phase 1
  evidence directory and archive, `E Language Promo/`, `E Language Report/` older
  reports, and the earlier `reports/` directories. None is modified by this order.
- **External** (3 entries) = the DevBridge execution report of
  `2026-12-30-0216`, generated outside this change set and preserved as received.

Two pre-existing documents were **appended to, never rewritten**:

- `DEVBRIDGE_PHASE01_TECHNICAL_REPORT.md` — §31 added. The archived Phase 1 copy
  in `DB-P01-001-Phase01-Evidence.zip` shows a pure addition (26 lines, no
  deletions); see `03-phase2-appended-docs.diff`.
- `PHASE01_ARCHITECT_HANDOVER.md` — a seven-line quoted limitation note at lines
  12–18. There is no archived pre-Phase-2 copy of this file, so it is identified
  by content, not by byte diff. This is stated rather than glossed over.

## 4. Complete verification evidence (MAJOR 3)

Raw logs: `docs/development/evidence/do0252-final-closure/` (originals) and
`…/review-package/verification/` (byte-identical copies). Exit statuses come from
`gates.tsv`; counts come from the `test result:` lines of each log, summed per
binary.

Environment (`00-environment.log`): macOS 27.0.1 arm64, Apple clang 21.0.0,
rustc/cargo 1.100.1, HEAD `57c489f`.

| # | Exact command | Exit | Observed result |
|---|---|---:|---|
| 01 | `cargo fmt --all -- --check` | 0 | no output |
| 02 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile` |
| 02b | `cargo clippy --workspace --all-targets --features ec-cli/test-support -- -D warnings` | 0 | `Finished dev profile` |
| 03 | `cargo test --workspace` | 0 | 48 binaries, **706 passed, 0 failed, 0 ignored**, 115 s |
| 03b | `EC_REQUIRE_NATIVE_TESTS=1 cargo test --workspace` | 0 | 48 binaries, **706 passed, 0 failed, 0 ignored**, 112 s |
| 04 | `cargo test --workspace --features ec-cli/test-support` | 0 | 48 binaries, **725 passed, 0 failed, 0 ignored**, 95 s |
| 04b | `EC_REQUIRE_NATIVE_TESTS=1 cargo test --workspace --features ec-cli/test-support` | 0 | 48 binaries, **725 passed, 0 failed, 0 ignored**, 120 s |
| 05 | `cargo build --workspace` | 0 | debug profile finished |
| 05b | `cargo build --workspace --release` | 0 | release profile finished |
| 06 | `bash scripts/sanitizers.sh` | 0 | ASan+UBSan, macOS clang, 49 s |
| 07 | `cargo test --workspace --test c17_references` | 0 | 1 passed, 0 failed, 13.74 s |
| 08 | `cargo test -p ec-cli --features ec-cli/test-support --test publication_safety` | 0 | **12 passed**, 0 failed, 5.01 s |
| 09 | `cargo test -p ec-cli --features ec-cli/test-support --test separate_compilation` | 0 | **18 passed**, 0 failed, 5.61 s |

### 4.1 Sanitizer result (`06-sanitizers.log`)

- Final line: `sanitizers: ASan/UBSan checks passed with cc (single-unit and separate compilation)`, exit 0.
- 31 separate-backend builds, 31 `trace verified (backend=separate, dedicated entry unit, shared runtime unit, approved link order)` lines.
- 33 backend-identical assertions (`stdout, stderr and exit status identical across backends`), 2 of which are produced-file parity checks.
- 0 `ERROR: AddressSanitizer` and 0 `runtime error:` lines.
- 69 `wrote …` lines total, of which 31 are `…-single.c` translations. The
  closure report's "69 `translate` compilations" is therefore a misreading of the
  `wrote` lines; the correct reading is 69 written files and 31 single-unit
  translations.

### 4.2 Strict C17 result (`07-c17-strict.log`)

`traditional_c17_references_compile_and_execute ... ok`, 1 passed, 0 failed.
The flags used by the compiler (`-std=c17 -Wall -Wextra -Werror -pedantic
-ffp-contract=off`) are in `toolchain::compile`/`compile_object`/`link_objects`;
the MSVC branch (`/std:c17 /W4 /WX`) was compile-checked only.

### 4.3 Debug and release verification

- Debug: `05` build and all test runs (03–04b, 07–09).
- Release: `05b` `cargo build --workspace --release` exit 0.
- **Not executed:** `cargo test --release`. The repository's quality gates do not
  require it, and it was not run. This is stated, not hidden.

### 4.4 Gates that did not run (explicit)

| Gate | Status |
|---|---|
| Ubuntu CI (any job) | **Not executed.** No push authorised. |
| macOS GitHub CI (as opposed to this local macOS host) | **Not executed.** |
| Windows CI, including the new publication-safety tests | **Not executed.** Note: only 7 of the 12 new tests compile on Windows (5 are Unix-gated), so Windows CI would not exercise the C01 kill/lock protocol; see `review-package/05-commit-and-ci-plan.md` §3.1. |
| `scripts/sanitizers.sh` Linux/GCC path | **Not executed.** Only the Apple clang path ran. |
| `cargo test --workspace --release` | **Not executed.** |
| Network-filesystem behaviour | **Not evaluated.** |
| Windows sanitizers | **Not applicable** in the supported toolchain; excluded and labelled. |

The earlier Phase 1 CI runs in `docs/development/evidence/devbridge-phase01/05-verification/ci/`
concern commit `57c489f`, not these uncommitted bytes, and are not presented as
verification of this change set.

### 4.5 Provenance of the tested bytes

Each modified file's mtime precedes the gate log that exercises it, and none has
been touched since:

| File | mtime (UTC) | SHA-256 | First gate log written after mtime |
|---|---|---|---|
| `compiler/cli/src/driver.rs` | 2026-12-30T01:58:14Z | see `inventory.tsv` | `01-fmt.log` 01:58:18Z |
| `compiler/cli/tests/separate_compilation.rs` | 2026-12-30T01:42:22Z | see `inventory.tsv` | `01-fmt.log` 01:58:18Z |
| `compiler/fslock/src/lib.rs` | 2026-12-30T01:44:07Z | see `inventory.tsv` | `01-fmt.log` 01:58:18Z |
| `scripts/sanitizers.sh` | 2026-12-30T02:09:59Z | see `inventory.tsv` | `06-sanitizers.log` 02:10:02Z |
| `compiler/cli/tests/publication_safety.rs` | 2026-12-30T01:46:39Z | see `inventory.tsv` | `03-test-ordinary.log` 01:58:19Z |

`driver.rs` was rewritten at 01:58:14 while the before/after demonstration logs
were being produced; the format gate started four seconds later, so every retained
gate ran against the restored tree that exists now.

## 5. Acceptance traceability (MAJOR 4)

`review-package/04-ac01-ac28-evidence-matrix.md` covers AC01–AC28 with, for each
criterion: implementing functions, regression test names, the observed result and
the remaining limitation. It also lists five documentation inaccuracies found in
the closure report while building the matrix. The most material ones:

- the strengthened `assert!` is in `driver.rs`
  (`publication_faults_preserve_destinations_and_recovery_artifacts`), not
  `separate_compilation.rs`;
- one `driver.rs` unit test was **replaced** by a stronger one (not merely
  extended), which the report did not say;
- "69 translate compilations" should read 69 written files / 31 translations;
- the claimed `driver.rs` restoration hash was not actually recorded (the
  restoration itself is evidenced by the passing re-run).

No compiler change was made for these. They are corrections of description.

## 6. Commit and CI preparation (INFO)

`review-package/05-commit-and-ci-plan.md` contains the exact file list, the exact
commands and the three-platform matrix that a future authorised commit would need.
Nothing in it has been executed. No branch, tag, worktree or remote was created.

## 7. Preservation and boundary

- HEAD: `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`, unchanged.
- Index: empty (`git diff --cached` produces nothing).
- The four modified tracked files are exactly those named by the review.
- No existing file was deleted, renamed or reverted.
- The only files this handover added are this document and
  `docs/development/evidence/do0252-final-closure/review-package/`.
- Phase 2 remains **open**; Phase 3 was not started and must not start.

## 8. What still needs the owner or architect

These are questions, not decisions taken:

1. Is resolving a symlinked destination (instead of refusing it) the approved
   alias policy? (Report §14.1)
2. Is the manifest field set, including the native-library `default-search`
   record, accepted as the DO026 trust boundary? (§14.2)
3. Is the input-consistency boundary of report §5.4 acceptable, or must it be
   strengthened before DO026? (§14.3)
4. Are the C03 exclusions (portable arithmetic, Windows sanitizers) accepted?
   (§14.4)
5. Authorisation to commit and run Ubuntu/macOS/Windows CI for AC26. (§14.5)
6. Should ADR-023 and ADR-030 be amended for the hard-link backup and single
   rename? (§14.6)
7. Manual transfer of the three files in §2 if DevBridge cannot carry them.
