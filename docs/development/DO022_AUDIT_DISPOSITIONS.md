# DO022 — DO021 Audit Dispositions

**Baseline:** `d5e635a161d60b4bcb95acbe4a82cdb5f6ae4d6e`
**Scope:** eight independent DO021 findings.

Each finding records classification, affected source, reproduction/investigation,
before/after behavior, correction, permanent tests and remaining limitations.

## A1 — Unsafe pointer-to-pointer conversions

**Classification:** confirmed portability defect.

**Affected source:** `compiler/codegen/src/runtime.rs`, dynamic-string growth.

**Before:** `char *resized` was passed to allocation cores as
`(void **)&resized`. Casting a `char **` to `void **` does not establish C17
aliasing compatibility.

**Reproduction/audit:** searched the native runtime for `(void **)` casts. The
memory runtime already used actual `void *` objects; only the two string growth
calls were unsafe.

**Correction:** allocation/reallocation calls use a real `void *allocated`
object; `char *resized = (char *)allocated` is formed only after the call.
No warning-suppression cast remains.

**Tests:** string fault harness now compiles with
`-O3 -fstrict-aliasing`; file harness also uses that configuration. GCC, Clang
and MSVC remain in CI.

**Remaining limitation:** MSVC does not expose a direct strict-aliasing switch;
its standard optimizer is used.

## A2 — Writable-pointer provenance

**Classification:** investigated; conservative supported subset, with a
documented general-pointer limitation.

**Affected source:** semantic output-address validation, pointer parameters,
HIR/C17 lowering.

**Investigation:** direct identifier addresses and nested parentheses are
accepted. Member/index/heap addresses are rejected. Null literals are rejected.
Pointer parameters may be forwarded. A parameter reassigned to null is caught by
the runtime null-output check. Local pointer variables (including heap pointers)
cannot be passed directly as file output addresses. Freed/reallocated heap
storage forwarded through a user function remains outside the general pointer
lifetime analysis; DO022 does not claim complete borrow checking. It is recorded
as a known limitation rather than silently accepted as safe.

**Correction/evidence:** existing DO021 parentheses/member/index regressions
remain; a new reassigned-null parameter test returns `FileUnsupportedOperation`
without access.

**Remaining limitation:** general pointer provenance for forwarded heap pointers
requires a separate focused pointer-safety design.

## A3 — Authoritative logical-length validation

**Classification:** confirmed safety gap.

**Affected source:** string registry/validation/append/clear.

**Before:** a corrupted in-range descriptor length could expose reserved but
uninitialized capacity because the registry stored base/capacity/owner but not
logical length.

**Correction:** every string registry record now stores logical length.
Validation requires registry length == descriptor length. Append updates it after
successful commit; clear sets it to zero; reallocation preserves it; free removes
the record; failures never update it.

**Tests:** fatal fixtures cover negative length, length > capacity, in-range
larger/shorter lengths, registry/descriptor disagreement, and corruption after
clear/reserve/reuse. Tests terminate with `E-R0033` before unsafe access.

## A4 — Read-only ownership validation

**Classification:** confirmed validation gap.

**Affected source:** `ec_string_validate` read-only path.

**Before:** a copied allocated descriptor passed read-only length/capacity/
comparison because only mutation checked the registry owner.

**Correction:** authoritative validation now requires the registry owner to be
the exact descriptor address for all operations, including read-only queries and
display. Non-owning access is through pointers to the original descriptor, not a
copied ownership descriptor.

**Tests:** `read-copy` and `compare-copy` fatal modes (`E-R0032`), plus existing
mutation duplicate-owner tests. Valid originals, empty strings, aliases to the
same variable and repeated free remain accepted.

## A5 — Temporary Windows handle closure

**Classification:** confirmed platform-resource defect.

**Affected source:** Windows `FileExists` temporary handle path.

**Before:** `CloseHandle` result was ignored and existence was reported true.

**Correction:** `CloseHandle` is checked. A failure returns
`FileCloseError`, leaves the boolean output false, increments debug unresolved-
close accounting and never restores the handle to normal use. A test hook models
unresolved temporary-handle ownership on Windows.

**Tests:** Windows-only `exists-close` harness path; normal Windows existence
tests cover files/directories/missing paths. macOS/Linux use POSIX metadata with
no temporary handle.

**Remaining limitation:** unresolved-handle accounting is diagnostic; process
termination remains the last cleanup boundary.

## A6 — Complete UTF-8 regression matrix

**Classification:** confirmed coverage gap.

**Affected source:** string fault harness.

**Correction:** permanent fixtures now cover:

- valid empty/ASCII/two/three/four-byte, accents, Chinese, Arabic, emoji,
  combining, embedded NUL, U+10FFFF and sequence boundaries;
- invalid isolated continuation, invalid lead, missing continuations, truncated
  2/3/4-byte sequences, overlong 1/2/3-byte forms, UTF-16 surrogates, values
  above U+10FFFF, five/six-byte legacy forms and invalid middle continuation.

Each invalid append verifies false status and unchanged content, length,
capacity and allocation identity.

## A7 — Native size representability

**Classification:** hardening/audit.

**Affected source:** string growth conversion; memory/collection/file conversion
audit.

**Correction:** `ec_string_capacity_alloc_size` validates nonnegative capacity,
the public `INT64_MAX` exclusion, capacity+1, and native `size_t` fit before any
conversion. Growth uses this helper. Comparable memory/collection/file paths were
audited; existing checked count/element/range logic remains.

**Tests:** direct arithmetic boundaries for zero, negative, maximum valid,
one-beyond, terminator addition and null output. Supported targets are 64-bit;
the helper still avoids silent truncation if compiled on narrower targets.

## A8 — Registry scalability

**Classification:** measured; no immediate redesign approved.

**Method:** `tests/research/string_registry_benchmark.c` through
`scripts/string_registry_benchmark.py`, active counts 1/10/100/1,000/10,000,
debug `-O0` and release `-O2`, fixed 10× randomized queries, compare/clear/free.

**Results (milliseconds):**

| Active | Debug total | Release total |
|---:|---:|---:|
| 1 | 0.032 | 0.025 |
| 10 | 0.031 | 0.017 |
| 100 | 0.209 | 0.109 |
| 1,000 | 10.460 | 4.842 |
| 10,000 | 1,082.109 | 494.368 |

Linear lookup becomes visible at 10,000 simultaneously active strings; most
DO022 file/input workloads use few active text values. Existing alternatives
(indexed/hash/generation slots) trade memory/complexity and are not required by
the approved feature set. The registry remains linear in DO022; a future hashed
or indexed design requires a focused architecture proposal and before/after
measurements.

## Gate A result

All eight findings are corrected or explicitly dispositioned. No new public
input operation is implemented before the Gate B checkpoint.
