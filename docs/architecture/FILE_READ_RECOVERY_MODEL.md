# File Read Recovery Model — DO023

**Status:** Implemented in DO023 Gate A/B under the approved runtime-safety
decisions D03–D09 and D11.

## Resource buffer

Each open read resource owns a bounded 64 KiB recovery buffer:
`read_buffer`, `read_length`, `read_capacity`, plus `eof` and `read_failed`.
The buffer is allocated lazily before the first native read and retained until
close/release. Allocation failure returns `FileResourceExhausted` without
consuming native bytes.

The buffer holds complete undelivered UTF-8 text and incomplete trailing
scalars. It is not a fixed three/four-byte pending array. Retry state is owned
by the open file resource, not by the destination string.

## Read algorithm

1. Validate resource, destination, completed pointer and destination owner.
2. Deliver from retained buffer when possible.
3. If the first scalar is incomplete, read until at least four bytes or EOF.
4. Validate the complete UTF-8 prefix; retain any incomplete tail.
5. Compute delivered bytes from the requested limit.
6. Reserve destination capacity before committing any buffered bytes.
7. Append validated bytes, remove them from the buffer, and report completed
   bytes.
8. Only a later call reads more native bytes; a call that commits bytes does
   not also perform a native read.

## Recovery invariants

| Event | Destination | Retained bytes | Retry |
|---|---|---|---|
| Native read failure before delivery | Unchanged | Preserved | Delivers retained bytes |
| Native read failure with incomplete scalar | Unchanged | Prefix and partial scalar preserved | Continues decoder |
| Destination reserve failure | Content/length unchanged; capacity may grow only after successful reserve | Preserved | Delivers exactly once |
| Buffer allocation failure | Unchanged | None consumed | Retry may allocate |
| Invalid UTF-8 | Unchanged | Discarded; resource read-failed | Close/reopen only |
| EOF with retained bytes | Unchanged until delivered | Preserved | `FileEnd` stays false |
| Close/release | No further access | Freed | Reopen required |

Retry never duplicates bytes because buffered bytes are removed only after a
successful append. Retry never silently omits bytes because the buffer survives
all recoverable failures.

## EOF

`FileEnd` reports true only when native EOF was observed and `read_length == 0`.
Retained bytes keep `FileEnd` false. An empty file and a zero-byte request are
successful, distinct states.

## Beginner 64 MiB limit

The beginner helper validates the destination before open, checks regular-file
size when available, and otherwise reads with requests bounded by the remaining
logical limit. At the boundary it uses a four-byte probe destination so the
64 MiB staged result cannot grow materially beyond the limit. A file exactly at
64 MiB succeeds; one byte or a multibyte scalar beyond it fails without
replacing the destination. Peak staging is the 64 MiB logical result plus the
bounded probe/native buffer.

## Advanced size policy

Advanced `FileRead` has no arbitrary 64 MiB destination limit. It is bounded by
signed 64-bit lengths, checked capacity arithmetic, `size_t` representability,
available memory and the per-call requested limit. Each call may deliver at
most the retained buffer/requested amount; callers loop for larger files.

## Windows redirected input

Redirected Windows stdin uses `ReadFile` on the native standard-input handle,
not CRT `_read`, so bytes are not newline- or `0x1A`-translated. Interactive
consoles continue to use `ReadConsoleW`. POSIX uses `read` with EINTR handling.
EOF and partial reads share the persistent input buffer.

## Tests

`file_runtime_faults.rs` injects native read failures after partial
consumption, repeated destination allocation failures, buffer allocation
failure, invalid UTF-8, impossible progress and null outputs. The beginner
integration test covers 0, 1, 64 MiB−1, 64 MiB, 64 MiB+1 and multibyte exact/
over-limit files. `standard_input.rs` verifies `0x1A`, NUL, CRLF, standalone CR
and a CRLF split at the native buffer boundary.
