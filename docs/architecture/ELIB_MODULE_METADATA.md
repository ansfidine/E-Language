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

Schema version 2 requires explicit module fields: schema version, canonical
identity, version, kind, native-runtime requirement, shared implementation,
French/English headers and optional descriptor type names/canonical identity.

Export fields are mandatory: operation, canonical identity, French/English
names, category, implementation classification, type/value argument counts,
typed argument contracts, typed return contract, status and runtime
capabilities. Missing and explicitly-zero values are distinct. Duplicate export
fields and repeated singleton sections are rejected.

Contract types use a restricted grammar: primitive names, `void`, `T`,
`pointer<T>`, `dynamic_array<T>`, `descriptor_reference<...>`, plus reserved
file resource/mode tokens. Argument count must equal the contract list. Known
memory/collection semantic contracts are validated against metadata at build
time.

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


## DO022 input module

`elib/input/module.toml` registers `elib.input`, headers `saisie.eh`/
`input.eh`, and the approved `saisir`/`input(Pointer<DynamicString>) -> boolean`
export. Its runtime capabilities are `input`, `string` and `memory`; it does not
expose file operations. The same schema-v2 validator checks arity, contract
types, implementation classification and runtime capabilities.


## DO022 writing source contract

`elib.file` beginner `write` and advanced `resource-write` use the restricted
`text_source` argument contract for their content parameter. It means either an
immutable `string`/`texte` value or an existing owned `DynamicString` identifier.
It is a contract token, not a new public type or runtime capability.


## DO023 math module

`elib/math/module.toml` registers `elib.math`, headers `maths.eh`/`math.eh`, the
`StatutMath`/`MathStatus` type and 21 exports. It uses the restricted `numeric`
and `pointer<numeric>` contract tokens for same-type Abs/Min/Max dispatch and
the `math` runtime capability. Constants and status constants remain
compiler-known restricted names.
