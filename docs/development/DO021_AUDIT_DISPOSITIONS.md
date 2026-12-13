# DO021 — DO020 Ratification and Audit Dispositions

**Baseline:** `ff30392254a243a41576843f66236dd8863a4636`
**Scope:** eight independent DO020 findings, ratification and controlled
performance reconciliation.

Each finding records its source, reproduction/disposition, root cause, correction,
regression identity, before/after behavior and remaining limitations. Suspected
defects without reproduction are not classified as confirmed compiler defects.

## A1 — Formal DO020 API ratification

**Original finding:** DO020 implemented the advanced file API against a
recommended candidate but before explicit focused owner ratification.

**Disposition:** Development Order 021 ratifies the six English/French advanced
signatures, opaque resource/mode/status types, ten bilingual statuses, status
`==`/`!=`, typed output addresses and verified non-owning pointer parameters.
Integer conversion, implicit truthiness and arbitrary resource construction
remain prohibited.

**Documentation:** `FILE_API_CONTRACT_DO020.md` now records ratification and
preserves the historical fact that implementation preceded approval.
ADR-093 records the checkpoint-governance correction. The DO020 report receives
a `DO020-R1` addendum rather than a rewritten history.

## A2 — Resource invariant policy

**Original finding:** corrupted descriptors, stale identities and impossible
registry states were reported as ordinary `FileUnsupportedOperation` statuses.

**Source:** `compiler/codegen/src/runtime.rs` file descriptor validation.

**Reproduction:** a descriptor with cleared magic, invalid reset identity/state,
invalid slot, stale generation or registry-mode mismatch returned a recoverable
status in DO020.

**Root cause:** one mixed validation path treated invariant violations like
ordinary resource-state misuse.

**Correction:** one authoritative validator checks magic, state, identity, mode,
slot, registry state and generation/mode consistency for every operation.
Recoverable results remain for valid closed-resource misuse, open-already-open,
read-only writes, null output pointers and expected filesystem failures.
Corrupted/stale/impossible descriptors produce controlled fatal diagnostics
`E-R0026`–`E-R0028`; null resource addresses use `E-R0012`.

**Regression:** fatal harness modes `magic`, `reset-identity`, `reset-mode`,
`state`, `slot`, `identity-mismatch`, `mode-mismatch`, `stale`, `null` assert
non-success and the exact runtime code.

**Before/after:** before, corrupted state could be mistaken for a recoverable
unsupported operation; after, it terminates before invalid memory access.

**Remaining limitation:** fatal diagnostics intentionally terminate the process;
callers cannot recover from internal corruption.

## A3 — Authoritative reset validation

**Original finding:** reset/closed descriptor validation was inconsistent across
operations and could accept malformed repeated close.

**Source:** `ec_file_close`, `ec_file_open`, `ec_file_write`, `ec_file_size`.

**Reproduction:** a descriptor with valid magic but nonzero identity or mode in
closed state was previously accepted by some paths as reset.

**Root cause:** per-operation field checks instead of one closed-state validator.

**Correction:** `ec_file_validate` requires closed descriptors to have identity
0, mode 0 and slot -1, and open descriptors to have valid mode/slot/identity and
matching registry generation/mode. All operations use it.

**Regression:** `reset-identity`, `reset-mode`, `state`, `slot`,
`identity-mismatch`, `mode-mismatch` fatal modes; valid repeated close remains a
successful no-op in normal and alias tests.

**Before/after:** malformed closed descriptors fail fatally; valid repeated
closure remains safe.

## A4 — Output-pointer validation

**Original finding:** parenthesized `PointerAddress(object.field)` could bypass
the member/index restriction.

**Source:** `compiler/semantic/src/analyzer.rs` file output/resource pointer
checks.

**Reproduction:** `(PointerAddress(holder.bytes))` type-checked because the
parenthesized branch only checked for any `PointerAddress` node.

**Root cause:** non-recursive parenthesis handling and no lvalue-kind check
after unwrapping.

**Correction:** recursive unwrapping requires a `PointerAddress` of an
identifier lvalue (or an approved pointer parameter). Nested parentheses around
an identifier address remain valid; member/index/heap/field addresses are
rejected. Resource pointers use the same recursive rule.

**Regression:** `file_output_pointer_parentheses_do_not_bypass_restrictions`
covers valid nested parentheses, member addresses, indexed addresses and French
forms.

**Before/after:** parentheses no longer change the semantic contract.

**Remaining limitation:** DO021 is not a general borrow checker; pointer
parameters can still be reassigned/null at runtime according to the approved
pointer model.

## A5 — Native write-progress bounds

**Original finding:** native `written` values were added without checking
against the requested chunk or remaining input.

**Source:** `ec_file_write` POSIX/Windows loops.

**Reproduction:** test-only impossible progress could make accumulated offset
exceed the input length.

**Root cause:** trust in native progress plus unchecked size addition.

**Correction:** every reported value is validated by `ec_file_progress_valid`
(`written <= chunk && written <= remaining`), and `offset + progress` is checked
for `size_t` overflow. Impossible progress is fatal `E-R0029`; confirmed valid
partial progress remains available on recoverable failure.

**Regression:** `progress` fatal harness mode and `ec_file_progress_valid`
coverage.

**Before/after:** impossible native progress cannot create an oversized logical
write; normal partial-write tests still pass.

## A6 — Native close-failure accounting

**Original finding:** close failure always discarded native ownership state
without distinguishing a reported failure after actual close from unresolved
ownership.

**Source:** `ec_file_close`.

**Reproduction:** simulated close failure and a genuine native close error both
looked identical; no internal unresolved-close diagnostic existed.

**Root cause:** one status path with no ownership-resolution accounting.

**Correction:** native close is never retried. The E resource is reset and
removed from the registry on every close error. A resolved simulated failure
counts as a status error without unresolved ownership; a native close failure or
test hook that skips the native close increments a debug-only unresolved-close
counter. Debug exit reports the count without exposing/reviving handles.

**Regression:** `close_fail` harness checks `FileCloseError`, active count zero
and unresolved count zero; `unresolved` checks unresolved count one and safe
repeated close.

**Before/after:** failure after actual closure and uncertain ownership are
distinguished.

**Remaining limitation:** an unresolved native handle is not recoverable in
DO021; process termination is the final cleanup boundary.

## A7 — Windows existence semantics

**Original finding:** `GetFileAttributesW` can report reparse-point metadata
without resolving a dangling target, diverging from POSIX `stat`.

**Source:** `ec_file_exists` Windows branch.

**Reproduction/disposition:** Windows CI can exercise regular files, missing
paths and directories; dangling symlink behavior is privilege/environment
dependent and was investigated from the API contract rather than assumed.

**Root cause:** attribute query targeted the link object rather than the resolved
filesystem object.

**Correction:** Windows existence now opens the target with
`FILE_READ_ATTRIBUTES`, share read/write/delete and
`FILE_FLAG_BACKUP_SEMANTICS`, then closes it. This supports regular files and
directories and follows reparse points; missing targets return success/false,
access/sharing failures return access denied.

**Regression:** tri-platform `FileExists` tests cover existing, missing,
directory and absent paths; Windows symlink-specific tests remain
environment-dependent and are documented rather than claimed unconditionally.

**Before/after:** Windows existence now targets the resolved object consistently
with the documented POSIX contract.

## A8 — Controlled DO019/DO020 benchmark reconciliation

**Original finding:** DO020's report did not reconstruct comparable DO019/DO020
baselines.

**Method:** source archives were extracted into
`target/do021-bench/{do019,do020}` and built with separate target directories.
No Git worktree or additional project directory was created. Benchmarks used
the official compiler binaries and the existing file-resource workload script.

**Environment:** macOS 27.0.1, arm64, Apple clang 21.0.0, Rust 1.100.1.
Native C `-O2`; five runs; medians reported; filesystem outliers visible.

**Results:**

| Workload | DO019 | DO020 |
|---|---:|---:|
| 1,000 beginner writes (median) | 132.74 ms | 91.00 ms |
| 1,000 advanced open/write/close | not applicable (no advanced API) | 97.02 ms |
| 10,000 writes through one resource | not applicable | 40.38 ms |
| Beginner generated C | 35,671 bytes | 55,536 bytes |
| `ec check` beginner workload | 7.21 ms | 5.93 ms |
| `ec translate` beginner workload | 8.46 ms | 8.64 ms |

**Interpretation:** filesystem and process-start variability dominates small
runtime differences; the generated C grew because DO020 added the resource
registry and advanced runtime. No causal performance improvement is claimed.
DO019 advanced workloads cannot be compared because the API did not exist.

**Remaining limitation:** baseline binaries are debug compiler builds; release
compiler timings and different filesystems may differ.

## Gate A result

All eight findings have a disposition, correction or documented blocker. Gate A
must pass exact-commit tri-platform CI before dynamic-string architecture work is
considered complete.
