# ADR-061: Project source containment and classification

- **Status:** **Approved and implemented (DO017)**
- **Date:** 2026-12-12
- **Related:** ADR-007, ADR-023, ADR-053, ADR-060

## Decision

Every loaded source passes one centralized validator:

- canonicalize the path (resolving symbolic links);
- require the canonical path to remain inside the root source directory;
- require a regular file;
- require the correct `.e` / `.eh` extension;
- require the expected sibling filename for automatic associations.

The validator applies to the root source, an automatically associated root
header, explicitly imported headers, automatically discovered implementations
and nested dependencies. Absolute quoted imports are rejected. Lexical
normalization alone is not accepted as containment.

Canonicalization is a containment check, not a complete filesystem security
sandbox. Time-of-check/time-of-use races remain an operating-system concern.
Hard-link identity is not portable; bounded loading and canonical-path
deduplication mitigate repeated physical loading.

## Consequences

A symbolic-link implementation outside the project is rejected even when its
header is inside. A dangling automatic association produces a controlled
module-association diagnostic rather than being silently ignored.
