# ADR-082: DO019 audit corrections

- **Status:** Accepted and implemented (DO020)
- **Date:** 2026-12-13
- **Related:** ADR-075, ADR-077, DO020_AUDIT_DISPOSITIONS.md

## Decision

Resolve the six DO019 findings before advanced file APIs: injected open failures
occur before native open; documentation markers are validated bidirectionally;
manifest paths use canonical containment; executable documentation verifies
filesystem artifacts; metadata runtime/category/implementation/status
combinations are validated; and the DO019 report is reconciled with its actual
final baseline and intermediate CI failures.

No finding is treated as a confirmed compiler defect without reproduction.
Local failures and corrected runs remain recorded rather than rewritten.
