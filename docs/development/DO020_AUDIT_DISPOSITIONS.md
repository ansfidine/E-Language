# DO020 — DO019 Independent Audit Dispositions

**Baseline:** `83ce067c4653cbf1ef8997d705625d25048713fa`
**Scope:** six mandatory DO019 findings plus related boundary inspection.

Each finding below records the original evidence, reproduction or investigation,
root cause, correction, regression identity, before/after result and remaining
limitations. A suspicion without a reproduced behavior is not classified as a
compiler defect.

## A1 — Open-failure injection occurred after native open

**Original evidence:** `compiler/codegen/src/runtime.rs` evaluated
`ec_file_test_fail_open` after POSIX `open(... O_CREAT|O_TRUNC)` and Windows
`CreateFileW(... CREATE_ALWAYS)`. `file_runtime_faults.rs` only asserted a false
return and a missing new file.

**Reproduction:** force the hook with an existing target and call
`ec_file_write_text`. Before correction, the hook could truncate the existing
file before returning failure. With a nonexistent target, it could create the
file first.

**Root cause:** test fault evaluation was placed after the destructive native
operation.

**Correction:** evaluate the one-shot failure before calling the native open on
both platforms, freeing the temporary native path before returning. Path
allocation/conversion failures still occur before any native call.

**Regression:** `file_runtime_faults.rs` now checks: existing bytes unchanged;
nonexistent target remains absent; normal create/truncate still works; path
allocation failure does not open; invalid UTF-8/NUL paths do not open; retry after
failure succeeds.

**Before/after:** before, failure injection could mutate the filesystem; after,
it returns before native open and preserves target state.

**Remaining limitation:** hooks are compiled only with `EC_FILE_TEST_FAULTS`.

## A2 — Documentation markers were only validated manifest-to-document

**Original evidence:** `documentation_examples.rs` verified that each manifest
entry's marker appeared in its declared document. Orphan markers, duplicate
markers and markers in the wrong document were not rejected.

**Reproduction:** synthetic documentation sources with unknown, duplicate,
malformed, missing and wrong-owner markers were accepted or only partially
checked.

**Root cause:** one-direction validation; no authoritative reverse scan.

**Correction:** scan `docs/**/*.md` plus `README.md`, explicitly excluding
`target`, `.git`, `node_modules` and `vendor`; ignore fenced code samples; require
exact marker syntax, unique ids, known manifest identity, declared owner and one
marker per manifest entry.

**Regression:** `documentation_markers_are_validated_bidirectionally`,
`marker_scanning_ignores_fenced_code_samples` and the expanded manifest negative
tests.

**Before/after:** before, orphan/duplicate/wrong-document markers could pass;
after, all are rejected.

**Remaining limitation:** markers inside fenced code blocks are intentionally
illustrative and not authoritative.

## A3 — Manifest path containment was string/join based

**Original evidence:** documentation/source/C17 checks used `root.join(path)` and
`is_file()`/`exists()` without explicit containment.

**Reproduction:** absolute paths, `..`, drive-qualified paths, UNC paths,
backslashes and symlink escapes were not uniformly rejected by the manifest
validator.

**Root cause:** no shared repository-relative validator or canonical containment
check.

**Correction:** reject empty/absolute/drive/UNC/backslash/`.`/`..` paths; resolve
existing paths with `fs::canonicalize`; compare path components against the
canonical repository root; enforce file/directory kind; apply the same rules to
documentation, E sources, headers, C17 references and supporting files.

**Regression:** `canonical_manifest_containment_rejects_escapes` and the Unix
symlink-escape test; all manifest rows use the validator.

**Before/after:** before, outside-repository references could be accepted; after,
they fail with a path-specific error.

**Remaining limitation:** this is documentation containment, not a runtime file
sandbox.

## A4 — Filesystem artifacts were not verified

**Original evidence:** process stdout was checked, but generated files were not.

**Reproduction:** a file example could append a newline, write wrong bytes, fail
to truncate, change UTF-8, leave a file absent/present incorrectly, or escape the
temporary directory without detection.

**Root cause:** manifest had no artifact contract and the working directory was
deleted immediately after process execution.

**Correction:** add a 12th manifest column with `bytes:HEX`, `empty`, `absent` and
`length:N` contracts; keep the working directory until verification; reject
nonregular/symlinked/escaping artifacts; never normalize artifact bytes.

**Regression:** `artifact_contracts_reject_missing_wrong_and_escaping_outputs`
covers missing, wrong bytes, CRLF/newline drift, nonempty empty files, absent-file
violations, UTF-8 changes, length mismatch and traversal. All file-producing
documented examples have explicit artifacts.

**Before/after:** before, output-only; after, exact filesystem side effects are
part of the executable contract.

**Remaining limitation:** artifacts are checked at process completion, not
during execution.

## A5 — Metadata could declare inconsistent runtime/shape data

**Original evidence:** schema v2 rejected duplicate fields and checked operation
argument/return contracts, but runtime capabilities, category, implementation and
status were only range-checked individually.

**Reproduction:** mutating file metadata to `runtime = ["memory"]`,
`implementation = "e-authored"`, `status = "deferred"`, duplicate runtime,
missing native runtime, wrong kind or wrong category was accepted by parts of the
validator.

**Root cause:** operation semantics and metadata shape were validated separately.

**Correction:** each module/operation now has an expected runtime set,
implementation, category and implemented status derived from the compiler's
supported contract; duplicates and missing/extra capabilities are rejected. Module
kind/native-runtime/shared-implementation invariants are enforced. Advanced file
exports were added to the same registry.

**Regression:** `metadata_runtime_and_shape_consistency_is_enforced` and the
authoritative metadata test (3 modules, 20 exports).

**Before/after:** before, syntactically valid but inconsistent metadata could
build; after, it fails the build with a specific mismatch.

**Remaining limitation:** compiler-supported operation knowledge is necessarily
duplicated as validation logic; it is not a second registry.

## A6 — DO019 report was not reconciled with its final baseline

**Original evidence:** the report recorded 608 tests, 14 documentation entries
and implementation head `03f311e`; the calculation walkthrough correction added
tests/examples and three intermediate CI failures before the final green run.

**Reproduction:** baseline `83ce067` runs 610 tests and 16 manifest entries.

**Root cause:** report was committed before the post-report documentation
correction and did not record intermediate failures.

**Correction:** append a DO019-C02 reconciliation section distinguishing the
original head/counts, correction commits `d389874`, `7cf9cbc`, `fb60a30`,
`83ce067`, failed CI runs `49069704748`, `49069761306`, `49069815750`, the
Windows CRLF correction, final baseline `83ce067` and final run `49069988113`.
Actual final baseline count is 610, not assumed 610-from-608.

**Regression/evidence:** baseline `cargo test --workspace` = 610 passed;
`documentation_examples` baseline = 5 tests; manifest = 16 entries.

**Remaining limitation:** historical report sections retain their original
claims; the correction is explicitly appended, not rewritten.

## Additional boundary inspection

| Area | Disposition |
|---|---|
| POSIX interrupted close | Do not retry `close`; return `FileCloseError`, release/reset the resource. Documented. |
| Invalid internal strings | Null data with nonzero length, embedded-NUL paths and invalid UTF-8 paths are rejected; content length is explicit. |
| Partial-write reporting | Progress is reported in bytes, initialized to zero, never exceeds the request and remains after failure. |
| Nonregular objects | `FileExists` reports existing directories; `FileSize` rejects nonregular objects with `FileInvalidKind`; Windows directory open behavior differs and is documented. |
| Windows sharing | Opens share read/write/delete; sharing violations map to access denied. No POSIX-equivalent atomicity is claimed. |
| Path conversion failures | Separate test hook; no native open after failure. |
| Cleanup after native failure | Reservation is released, acquired handles are closed, and commit failure cannot leave an active registry entry. Truncation already performed by open cannot be rolled back. |

## Gate A result

All six mandatory findings have a correction, regression or documented
disposition. No additional runtime defect was confirmed outside the boundary
dispositions above. Gate A must pass exact-commit tri-platform CI before Gate B
work is considered complete.
