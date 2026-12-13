# DO023 — Runtime Safety Stabilization (Gate B)

**Status:** Implemented after the Gate A corrections. This record covers the
cross-subsystem integration audit required before mathematical work.

## Scope

Raw memory, dynamic arrays, dynamic strings, file resources, standard input,
writable-output pointers, resource registries, native allocation helpers and
UTF-8 validation were inspected together after the A1–A8 corrections.

## Resource state model

The existing file generation/identity model is unchanged:

- closed/reset descriptors have zero identity and slot `-1`;
- open descriptors require a live generation and matching mode;
- stale identities and corrupted descriptors remain controlled fatal
  diagnostics;
- close failure resets the descriptor and records unresolved native ownership;
- read buffers are freed on close/release and never shared between slots.

String ownership remains descriptor-address-based with registry logical length,
capacity, allocation identity and owner validation.

## Read recovery state

`FILE_READ_RECOVERY_MODEL.md` defines the open read resource transitions:
new/open, buffered complete text, incomplete UTF-8, recoverable native error,
destination allocation failure, invalid encoding, native EOF, logical EOF after
drain, close and reopen. `FileEnd` is false while retained bytes remain.

## Registry policy

The linear file/string registries are retained. DO023 adds one bounded 64 KiB
read buffer per open read resource; no registry redesign was approved. Existing
capacity growth, generation retirement and validation behavior remain.

## Native aliasing

The DO021/DO022 replacement of `(void **)&typed_pointer` with genuine `void *`
objects remains. New read-buffer code uses byte pointers only. File and string
fault harnesses compile with strict aliasing; sanitizer coverage remains.

## Debug and release parity

Ownership, allocation identity, resource identity, logical length,
writable-output provenance, UTF-8 validity and native arithmetic checks are
active in both configurations. Debug-only leak and unresolved-close reports are
diagnostic, not cleanup.

## Cross-subsystem regression checks

- File writing and dynamic-text sources still use non-owning string views.
- File reading no longer depends on the destination as recovery storage.
- Standard input validates its destination before reading and preserves the
  approved delimiter/NUL rules.
- Dynamic strings preserve content/capacity/owner across reserve failure.
- Collections and memory keep their checked range/identity logic.
- Input and file runtimes do not share descriptor state.

## Compatibility policy

No public signature changed. The compatible tightening is that indirect
pointer variables, heap output pointers, member/index addresses and unknown
provenance are rejected with `E-T0097`. Direct addresses and approved parameter
forwarding remain supported. Advanced reading removes an arbitrary destination
cap; beginner reading keeps 64 MiB. No owner compatibility checkpoint was
required because the approved output-pointer contract already described direct
addresses/output parameters.

## Evidence

- `cargo fmt`, clippy, workspace tests, build and sanitizers pass locally.
- `file_runtime_faults.rs` covers native and allocation recovery.
- `standard_input.rs` covers byte-exact redirected input.
- `file_reading.rs` covers beginner boundaries.
- Gate A/B commit `6882b8b`; exact-commit CI `49149489803` passed Ubuntu,
  macOS and Windows. The earlier run `49148952218` failed Windows redirected
  input at a broken-pipe EOF boundary; the corrective commit treats
  `ERROR_BROKEN_PIPE`/`ERROR_HANDLE_EOF` as EOF.
