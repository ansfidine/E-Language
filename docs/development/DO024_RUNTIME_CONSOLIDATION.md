# DO024 — Runtime Safety and Performance Consolidation (Gate B)

**Status:** Implemented; Stage A/B + Gate C package commit `c6ce1b3`, CI
`49485586974` green on Ubuntu/macOS/Windows.

## 1. Read delivery optimization

The DO023 read path retained a 64 KiB per-resource buffer but moved the entire
unread tail on every 4 KiB delivery and requested only 4 KiB from the beginner
loop. DO024:

- advances `read_offset` instead of memmoving retained bytes per delivery;
- compacts only when the buffer is full and prefix space is needed;
- delivers beginner chunks up to the 64 KiB recovery-buffer size;
- retains the same buffer ownership, EOF, invalid-encoding, allocation-failure
  and native-failure semantics.

Controlled beginner read throughput rose from 167.1 MiB/s (DO023) to 680.9
MiB/s (DO024), above the DO022 465.9 MiB/s sample. All recovery and exact-limit
tests remain green. No guarantee was removed.

## 2. Selective mathematical runtime

DO023 emitted the whole math runtime and linked `m` for any math import. DO024
tracks core and decimal capabilities in semantic analysis:

- unused math import: no math runtime, no `m`;
- constants only: no math runtime, no `m`;
- integer/status only: core runtime, no `<math.h>`, no `m`;
- advanced integer: core runtime, no decimal helpers, no `m`;
- decimal/advanced decimal: core + decimal helpers, `m` linkage.

Generated C sizes are 25,739 (none), 25,747 (unused), 25,766 (constants),
28,492 (integer), 29,351 (advanced integer) and 35,693 (decimal). No file,
string, input or collection runtime is selected by math.

## 3. Runtime integration

Memory, collections, owned strings, file resources, file reading, console input,
mathematics and writable-output validation remain in one shared set of native
runtimes. Release-mode ownership, identity, length, provenance, UTF-8, native
arithmetic and math domain/range checks stay active.

## 4. Portability and aliasing

The runtime ABI remains 64-bit `size_t`; no narrower architecture is claimed.
The `void *` allocation-output correction, strict-aliasing harnesses, fixed-width
integer mappings and `-ffp-contract=off`/`/fp:precise` policies remain. No unsafe
fast-math option was introduced.

## 5. Compatibility

Public signatures are unchanged. The new Stage A restriction rejects functions
that reassign or take the address of a parameter after it is classified as a
writable output (`E-T0105`). Direct addresses, approved nested/cross-module
forwarding and existing file/string/input/math programs remain valid.

## 6. Evidence

- `cargo test --workspace`: 666 tests pass.
- `scripts/sanitizers.sh`: ASan/UBSan pass.
- fmt, clippy, build: pass.
- Exact-commit Ubuntu/macOS/Windows CI: `c6ce1b3`, run `49485586974`.
- Benchmarks: `DO024_BENCHMARKS.md`.
