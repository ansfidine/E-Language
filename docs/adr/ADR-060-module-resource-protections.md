# ADR-060: Module resource protections

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-038, ADR-053, ADR-060

## Decision

DO016 applies project-wide limits in addition to per-file limits:

- maximum 256 loaded source/header files;
- maximum 64 MiB total loaded source bytes;
- maximum import depth 64;
- per-file source limit 16 MiB;
- existing token, parser, semantic, diagnostic and generated-C limits remain.

Paths are canonicalized and checked against the project root. Duplicate canonical
files are loaded once. Import traversal is iterative/bounded and dependency
ordering is deterministic. Native build artifacts continue to use the existing
transactional publication path.

The proposed project-wide values are internal conservative defaults; measured
public limits require owner confirmation.
