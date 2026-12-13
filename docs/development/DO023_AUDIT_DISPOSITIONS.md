# DO023 — DO022 Audit Dispositions

**Baseline:** `6c4ddc61f086c0eb4bf6ecff9ac36c07eb3b7e71`
**Branch:** `feature/do023-runtime-math`
**Scope:** eight independent DO022 findings, Gate A runtime stabilization.

Each finding records the original concern, affected source, classification,
reproduction, before/after behavior, root cause, correction, permanent tests,
remaining limitations and evidence. Confirmed defects were corrected; none were
closed by documentation alone.

## A1 — Writable-pointer provenance

**Classification:** confirmed safety gap (P0).

**Affected source:** semantic output-pointer validation
(`compiler/semantic/src/analyzer.rs`), runtime file/string/input output
initialization (`compiler/codegen/src/runtime.rs`).

**Reproduction:** a `Pointer<long>` parameter could be passed as a file output
after the caller released or reallocated its heap allocation. Semantic analysis
accepted any parameter identifier; the native helper then wrote through the
stale pointer. Member/index addresses and indirect pointer variables were also
accepted in some helpers.

**Before:** output pointer validation checked type/non-null literals but not
lifetime/provenance. Output scalar initialization wrote through any non-null
pointer before full destination validation.

**Root cause:** no interprocedural writable-output parameter summary; pointer
parameters were trusted by shape alone.

**Correction:** ADR-109 and `WRITABLE_POINTER_PROVENANCE.md`. Semantic analysis
records output-parameter use, propagates it through call sites to a fixpoint and
requires each forwarded argument to be a direct local/parameter address or an
approved forwarded output parameter. Indirect pointer variables, heap pointers,
member/index addresses, null literals and dereferenced pointers are rejected with
`E-T0097`. Runtime initialization remains null-guarded and destination-first.

**Permanent tests:** `writable_output_pointer_provenance_is_enforced` (direct,
nested, French, null, pointer variable, freed heap, reallocated heap, member);
existing file/string forwarding tests; file/input runtime null-output fixtures.

**After:** legitimate direct and nested forwarding remains supported; stale,
indirect and unsupported provenance is rejected before native access.

**Remaining limitation:** general pointer dereference/arithmetic provenance and
external declaration-only output forwarding remain outside the model. Heap
output storage is not supported in DO023.

## A2 — Native read failure recovery

**Classification:** confirmed data-loss defect (P0).

**Affected source:** `ec_file_read` in `compiler/codegen/src/runtime.rs`.

**Reproduction:** with a chunked native read, deliver a complete prefix, retain
an incomplete scalar, then inject a native read failure. DO022 returned the
error with only a four-byte pending array and no buffering of complete bytes
read by the failed call.

**Before:** recoverable native errors could discard bytes consumed by the
successful part of a read sequence; retry could omit text.

**Root cause:** read state stored only incomplete scalar bytes; no durable
per-resource buffer for complete undelivered text.

**Correction:** ADR-110 and `FILE_READ_RECOVERY_MODEL.md`. Each open read
resource owns a 64 KiB buffer. Native failures retain the buffer and return the
mapped status with completed zero. A call that commits bytes does not also read
native bytes. Retry delivers retained bytes exactly once.

**Permanent tests:** `file_runtime_faults.rs` native-failure-after-partial-
consumption case, invalid UTF-8, chunked 2/3/4-byte sequences, retry after
failure, EOF with retained bytes.

**After:** retry reconstructs the file byte-for-byte; no omission or duplication.

**Remaining limitation:** native position is not rolled back; recovery is
through internal buffering.

## A3 — Allocation failure loses consumed text

**Classification:** confirmed data-loss defect (P0).

**Affected source:** destination reservation/append path in `ec_file_read`.

**Reproduction:** fill a destination near capacity, read a chunk into the native
buffer, force destination reallocation failure, then retry. DO022 kept only the
UTF-8 leftover, not the complete bytes whose destination commit failed.

**Before:** destination content was preserved, but complete consumed bytes could
be lost; retry started after them.

**Root cause:** complete bytes lived only in the transient local buffer and were
discarded on reserve failure.

**Correction:** ADR-110. The resource buffer holds complete bytes before
destination reservation. Reserve failure leaves destination content/length and
all buffered bytes intact. Repeated allocation failures are tested before a
successful retry commits exactly once.

**Permanent tests:** `file_runtime_faults.rs` repeated `ec_string_test_fail_`
`realloc_next` cases, destination with existing content, retry and EOF.

**After:** allocation failure does not lose consumed text; capacity may grow
only after a successful reserve.

**Remaining limitation:** destination capacity is not rolled back when a
reserve succeeds but a later invariant fails; content/length are preserved.

## A4 — Windows redirected input

**Classification:** confirmed portability risk (P1).

**Affected source:** `ec_input_native_byte` in `compiler/codegen/src/runtime.rs`.

**Reproduction/audit:** DO022 used CRT `_read` for redirected Windows input
without setting stdin binary mode. Text-mode CRT input can translate CRLF and
treat `0x1A` as an EOF/control character.

**Before:** byte preservation depended on CRT descriptor mode and was not
byte-level tested.

**Root cause:** CRT text-mode assumptions for a path specified as a UTF-8 byte
stream.

**Correction:** ADR-111. Windows redirected input uses `ReadFile` on the native
standard-input handle; interactive consoles continue to use `ReadConsoleW`.
No process-wide CRT mode change is applied.

**Permanent tests:** `standard_input.rs` preserves `0x1A`, NUL, CRLF,
standalone CR and a CRLF split at the native buffer boundary; CI runs these on
Windows. Interactive console behavior remains separately reviewed.

**After:** redirected Windows input is byte-exact for the tested fixtures.

**Remaining limitation:** interactive Windows console behavior is not exercised
by CI automation.

## A5 — Beginner reading limit ordering

**Classification:** confirmed limit-ordering defect (P1).

**Affected source:** `ec_file_read_path_text`.

**Reproduction:** a file larger than 64 MiB could be read into the staging
string before the accumulated limit check ran; a file exactly at the limit
could be prematurely rejected.

**Before:** limit checked after advanced reads; staging could grow beyond the
approved limit.

**Root cause:** accumulated-length check after commit rather than bounding each
request.

**Correction:** ADR-112. Destination is validated first; regular file size is
checked; requests are bounded by the remaining logical limit; a four-byte probe
handles exact-limit/multibyte boundaries. A 64 MiB file succeeds; one byte or a
multibyte scalar beyond fails with the original destination preserved.

**Permanent tests:** `file_reading.rs` covers 0, 1, 64 MiB−1, 64 MiB,
64 MiB+1 and multibyte exact/over-limit files.

**After:** the beginner limit is enforced before substantial staging growth.

**Remaining limitation:** peak staging is the 64 MiB result plus bounded probe
and native buffer; this is logical-content, not total-process, memory.

## A6 — Destination validation ordering

**Classification:** confirmed ordering defect (P1).

**Affected source:** beginner read, file output initialization and input.

**Reproduction:** `ec_file_read_path_text` created staging and opened the file
before explicitly validating the destination; a null destination could still
perform an open. File output helpers initialized outputs before full validation.

**Before:** invalid destinations could cause filesystem side effects or writes
through unsupported pointers.

**Root cause:** destination checks were interleaved with resource setup.

**Correction:** destination/owner validation occurs before open, staging
allocation, native consumption or writes. Output scalar initialization is
null-guarded and statically provenance-checked. Null output pointers return a
controlled status.

**Permanent tests:** `file_runtime_faults.rs` compares `ec_file_test_open_count`
before/after a null destination path read; null output fixtures for read, end,
size and exists; semantic destination tests.

**After:** invalid destinations are rejected before observable filesystem work.

**Remaining limitation:** corrupted ownership descriptors remain controlled
fatal invariants, as before.

## A7 — Contract reconciliation

**Classification:** confirmed contract/implementation inconsistency.

**Affected source:** `FILE_READING_CONTRACT_DO022.md`, `FILE_LIBRARY.md`,
runtime and tests.

**Discrepancy:** the approved contract and DO022 implementation differed on
advanced 64 MiB destination limits, pending buffer capacity, allocation-failure
recovery and recoverable native-error retry behavior.

**Correction:** a DO023 correction record (not a rewrite of DO022 history) now
states: advanced reading has no arbitrary 64 MiB limit; beginner reading is
64 MiB; per-resource 64 KiB recovery buffer; buffer/retry ownership; destination
commit; EOF with retained bytes; close/reset behavior. ADR-110 and ADR-112 are
the new records.

**Tests:** recovery and beginner-limit tests above; documentation review.

**After:** contract, implementation, docs and tests agree.

**Remaining limitation:** historical DO022 records remain as originally
approved; DO023 records the correction explicitly.

## A8 — Native size conversion

**Classification:** confirmed hardening gap.

**Affected source:** `FileRead` request conversion and runtime-wide casts.

**Reproduction/audit:** `(size_t)requested` followed only by negative rejection;
not all possible native widths were explicitly checked.

**Before:** representability relied on the supported 64-bit ABI and audit, not a
single checked helper.

**Correction:** ADR-113. `ec_size_from_i64` checks nonnegative and
`size_t` representability; negative/unrepresentable requests return
`FileRequestTooSmall`. Memory/collection/string/file paths were audited; the
runtime ABI asserts 64-bit `size_t`.

**Permanent tests:** `file_runtime_faults.rs` tests 0, −1, `INT64_MAX` and
native-size representability; negative `FileRead` request preserves destination
and completed zero.

**After:** signed-to-native conversion is explicit and checked.

**Remaining limitation:** 32-bit targets are not claimed; the supported native
ABI requires 64-bit `size_t`.

## Gate A/B evidence

| Item | Evidence |
|---|---|
| Audit disposition document | this file |
| Pointer architecture | `WRITABLE_POINTER_PROVENANCE.md`, ADR-109 |
| Read recovery architecture | `FILE_READ_RECOVERY_MODEL.md`, ADR-110 |
| Windows input | ADR-111 |
| Read size policy | ADR-112 |
| Native conversion | ADR-113 |
| Stabilization record | `DO023_RUNTIME_STABILIZATION.md`, ADR-114 |
| Gate A/B commit | `6882b8b` |
| Exact-commit CI | `49149489803` green (Ubuntu/macOS/Windows) |
| Gate C contract package | `6ada0c3`, CI `49149942612` green; owner approved |
| Mathematical implementation | `d4eeef0`, CI `49154056274` green (Ubuntu/macOS/Windows) |
| Corrective note | `49148952218` failed Windows only because `ReadFile` reported `ERROR_BROKEN_PIPE` for a partial final pipe line; `6882b8b` classifies broken-pipe/end-of-file as EOF |
