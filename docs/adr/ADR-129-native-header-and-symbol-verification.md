# ADR-129: Native headers and symbol aliases

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** ADR-126, C_INTEROPERABILITY_CONTRACT_DO024.md

## Proposal

Optional `--native-header PATH` includes trusted C headers in generated C so the
native compiler rejects conflicting declarations. EC does not parse C headers.
Optional `symbol`/`symbole "name"` aliases the C symbol with a validated C
identifier; the default is the E name unchanged. Successful linking alone is not
ABI proof.
