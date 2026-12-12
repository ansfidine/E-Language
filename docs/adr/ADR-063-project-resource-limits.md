# ADR-063: Cumulative project resource limits

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-038, ADR-060, ADR-061

## Decision

In addition to existing per-file and generated-output limits, DO017 applies
cumulative checked limits:

| Resource | Internal default |
|---|---:|
| Source/header files | 256 |
| Total source bytes | 64 MiB |
| Per source file | 16 MiB |
| Lexical tokens | 4,000,000 |
| Declarations (items, fields, parameters) | 100,000 |
| Module import edges | 4,096 |
| Loader diagnostics | 1,024 |
| Import depth | 64 |
| Semantic function declarations | 10,000 |
| Nominal structures | 10,000 |
| Generated C translation unit | 64 MiB |

All cumulative arithmetic is checked. Canonical-path deduplication prevents
equivalent paths from multiplying physical loads; hard links are not portable
and remain bounded by the same source/file/byte limits. Intermediate
allocations are bounded transitively by source bytes, token counts,
declaration counts and the generated-C budget.

The values are conservative internal safety defaults, not permanent public
guarantees. Boundary tests lower them through test-only configuration.

## Consequences

Malformed projects fail deterministically before unbounded lexer, parser,
semantic, diagnostic or code-generation growth.
