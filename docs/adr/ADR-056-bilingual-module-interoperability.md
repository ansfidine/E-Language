# ADR-056: Bilingual module interoperability

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-003, ADR-019, ADR-053, ADR-055

## Decision

- Every source or header is lexed and parsed in its own `@lang` mode.
- Built-in types resolve to the same canonical semantic types regardless of mode.
- A French application may import an English header and vice versa.
- User-defined identifiers are never translated automatically: `carre` remains
  `carre` when called from English code; `square` remains `square` when called
  from French code.
- Diagnostics use the root source's diagnostic locale; spans retain the original
  module source.
- Generated C is not required to be byte-identical when file names, identifiers
  or source mapping legitimately differ; semantic behavior and output must match.

Explicit bilingual aliases for user functions remain deferred.
