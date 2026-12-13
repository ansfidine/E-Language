# ADR-070: Unified validated ELib module metadata

- **Status:** **Approved and implemented (DO018); DO019 adds `elib.file`
  through the same schema**
- **Date:** 2026-12-12
- **Related:** ADR-018, ADR-019, ADR-053, ADR-058, ADR-068, ADR-069

## Decision

`elib/memory/module.toml` and `elib/collection/module.toml` are the single
authoritative public contracts for their standard modules. DO019 adds
`elib/file/module.toml` to the same registry. The build script
loads both through one shared parser/validator and generates:

- module identity, versions, headers, descriptor type names and runtime flags;
- canonical export identities;
- bilingual export names;
- categories, implementation classification, arity, return contracts, status
  and runtime capabilities;
- backward-compatible memory constants and collection metadata slices.

The semantic crate uses the generated contracts for standard-module resolution,
operation names, type names, semantic dispatch and documentation-facing tests.
Compiler code still implements type checking, operation identity and code
generation; metadata strings never replace semantic validation.

Validation rejects malformed metadata at compiler construction time:

- unsupported schema versions;
- missing required fields;
- duplicate module/export/operation/canonical identifiers;
- duplicate or conflicting bilingual names/headers;
- invalid kinds, categories, implementations, statuses or runtime capabilities;
- unknown fields/sections and malformed values;
- export canonicals outside their module;
- incomplete descriptor type tables.

The Prelude remains E-authored and automatically available. Its five arithmetic
exports are not converted into compiler intrinsics. Collection runtime
capability metadata includes the memory runtime requirement, so collection-only
programs include the shared memory implementation internally without exposing
memory-library source names in E code.

## Deferred

Package manifests, external metadata files, network/package discovery,
user-defined modules in the registry and native external-library descriptors
remain deferred.
