# ADR-058: Reusable standard-module registry

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-018, ADR-041, ADR-053

## Decision

Specialized standard headers resolve through a reusable registry with:

- canonical module identity;
- French and English header names;
- exports and arity contracts;
- native-runtime requirements;
- implemented/deferred surface.

DO016 registers one standard module, `elib.memory`. Future mathematics, strings,
file, time, random, collection, network and system modules can be added as
registry entries rather than another hardcoded resolver.

The Prelude remains automatic and header-free. Memory remains the canonical
specialized module with allocation/release/reallocation and checked indexing;
the four deferred memory operations remain deferred.
