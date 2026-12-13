# ADR-081: Standard input and string ownership proposals

- **Status:** **Proposals remain; refined by ADR-091/092 and STRING_OWNERSHIP_MODEL.md**
- **Date:** 2026-12-13
- **Related:** ADR-012, ADR-016, ADR-077

## Proposal

Standard input is not implemented in DO019. Future input should not reuse
`lire`/`read` for console input without approval. Bounded caller-provided
buffers are the least risky initial read/input model. Owned strings, views,
caller buffers and hybrid models are compared in the string-ownership proposal;
none is authorized.

No dynamic strings, string builders, numeric formatting, automatic GC or
ownership transfer are introduced.
