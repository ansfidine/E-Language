# ADR-076: Exhaustive collection effect coverage

- **Status:** **Approved and implemented (DO019)**
- **Date:** 2026-12-13
- **Related:** ADR-064, ADR-068

## Decision

Collection logical-range mutation is propagated as an explicit transitive
function effect. HIR traversal is exhaustive and newly introduced expression
variants must be classified deliberately. `E-T0075` rejects indexed collection
assignment when the RHS may append, resize or release a collection, including
nested member/index lvalues, initializers, aliases and cross-module/recursive
calls.

Target-index expressions may mutate a collection because bounds are validated
after index evaluation; ordinary earlier-argument value evaluation remains
accepted. This is a conservative safety rule, not complete temporal memory
safety.
