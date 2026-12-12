# ADR-053: Semantic module resolution

- **Status:** **Approved and implemented (DO016)**
- **Date:** 2026-12-12
- **Related:** ADR-018, ADR-019, ADR-045, ADR-054, ADR-059

## Decision

Imports resolve **module contracts**, not text:

- `#inclure<...>` / `#include<...>` identify standard ELib modules.
- `#inclure "..."` / `#include "..."` identify project-local `.eh` modules.
- Headers are parsed independently with their own source identity and language
  mode; no preprocessor substitution or header guards are used.
- Module identity is project-relative and extension-free, prefixed `local:`.
- Equivalent canonical paths deduplicate to one logical module.
- Dependencies are loaded recursively and analyzed before importers.
- Unsupported dependency cycles are reported with a readable chain.
- Duplicate imports are idempotent.
- Standard modules use a reusable registry; DO016 registers `elib.memory`.
- Module order is deterministic and dependency-first, independent of include
  order.
- The compiler does not search the whole filesystem or fetch remote sources.

Project root is the root source's directory. Quoted imports must stay inside
that root after canonicalization; absolute paths and traversal outside the root
are rejected. Symlinks are resolved before containment checks.

## Deferred

Project manifests, package roots, remote imports, arbitrary include search
paths, public re-exports and cyclic module contracts remain deferred.
