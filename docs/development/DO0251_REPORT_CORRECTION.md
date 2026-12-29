# Correction Record — DO025.1 Claims Superseded by DO025.2

Historical DO025.1 reports are preserved unchanged. DO025.2 corrects the
following claims through executed evidence.

| DO025.1 claim/implication | Correction |
|---|---|
| Destination locking was safe against stale/racing contenders | Sidecar creation, PID/age stealing and unconditional drop-unlink were race-prone. DO025.2 uses OS-backed locks on persistent inert sidecars; no text-based ownership or stealing. |
| Manifest interface digest was complete | It used name, parameter count and return type index. DO025.2 hashes ordered parameter types, return/field/layout structure and canonical module/source identity. |
| Manifest validation was strict | Duplicate singleton fields could overwrite; source matching was suffix-based; native libraries were unbound. DO025.2 uses exact module source maps, duplicate rejection, object size/SHA-256 and native records. |
| Test hooks were “test-only” | They were compiled into ordinary binaries and could append arbitrary paths or inject failures. DO025.2 gates them behind non-default `test-support` and proves ordinary isolation. |
| Native sources were object-isolated | They were passed to the link invocation. DO025.2 compiles separately hashed native objects before link. |
| Approved per-module/header/entry layout was implemented | Only a common `ec_program.h` existed, entry was in a module, runtime linked first, and single-unit names changed. DO025.2 implements `ec_types.h`, `ec_runtime.h`, per-module headers, `ec_entry.c`, entry-first order and restores legacy single-unit naming. |
| “701 tests” represented the full corrective matrix | 701 was the baseline count. DO025.2 has 699 ordinary tests plus 7 feature-gated controlled tests (707 total), reconciled explicitly. |
| Separate sanitizer coverage was broad | It was one modular case. DO025.2 adds separate memory/collection/math and negative-path ASan/UBSan; Windows sanitizer remains unsupported and unclaimed. |

Authoritative corrective evidence:

- `DO0252_AUDIT_DISPOSITIONS.md`
- `DO0252_CONTRACT_TRACEABILITY.md`
- `DO0252_BENCHMARKS.md`
- `DO0252_GATE_H_VERIFICATION.md`
- `DO0252_TECHNICAL_REPORT.md`
