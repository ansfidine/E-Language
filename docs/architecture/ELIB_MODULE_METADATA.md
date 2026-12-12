# ELib Module Metadata

**Status:** Implemented and validated in DO018.

## Authoritative sources

- `elib/memory/module.toml`
- `elib/collection/module.toml`

`compiler/semantic/elib_metadata.rs` is the single parser/validator, included
by the semantic build script and exposed to unit tests. The build script emits
`elib_contract.rs` with `ELIB_MODULES`, `ELIB_EXPORTS`, module-specific
metadata and the backward-compatible memory descriptors.

## Schema

Module fields: schema version, canonical identity, version, kind, native-runtime
requirement, shared implementation, French/English headers and optional
descriptor type names/canonical identity.

Export fields: operation, canonical identity, French/English names, category,
implementation classification, type/value argument counts, return contract,
status and runtime capabilities.

No metadata contains executable code. The compiler remains responsible for
type checking, operation semantics, code generation and diagnostics.

## Validation

Validation runs at build time and in unit tests. It rejects duplicate module or
export identities, conflicting bilingual names/headers, missing fields, unknown
sections/keys, invalid schema versions, invalid classifications/statuses/
categories/runtime capabilities, malformed values and exports outside their
module canonical prefix.

## Runtime selection

Collection metadata declares memory runtime capability. Generated C includes
one memory runtime and one collection runtime, never duplicate registries.
Memory-only programs do not include collection descriptors; collection-only
programs include the internal memory implementation without exposing memory
source names.

## Prelude

The Prelude remains automatically available and E-authored. It is not replaced
by metadata-generated intrinsics. Its exports are ordinary functions with the
existing five arithmetic names.

## Deferred

Public package manifests, external module metadata, remote discovery, plugin
registries, native library descriptors and user-defined metadata remain
deferred.
