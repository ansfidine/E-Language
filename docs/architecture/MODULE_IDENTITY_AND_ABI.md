# Module Identity and Cross-Module ABI (DO025 proposal)

**Status:** Proposed with the Stage C contract; not implemented.

## Identity

Module identity is the canonical project-relative header or implementation path
with `/` separators. It excludes absolute machine paths, traversal order and
build/cache locations. Header/implementation pairs share one logical identity.
French and English files remain distinct source identities but map to the same
canonical semantic exports through the existing canonical vocabulary.

## Symbols

Public/private symbols use `ec_m_<sha256(identity)[..12]>_<canonical>_<kind>`.
Declaration order and symbol-table indices are excluded. Sanitized-name
collisions and case-only module collisions are rejected. Native external
symbols retain the approved DO024 identity.

## ABI

Internal generated headers define fixed scalar types, structure layouts with
`_Static_assert` checks, pointer representations and function prototypes using
the platform-default calling convention. Existing resource descriptors remain
internal and are never a promised public C ABI. Interface hashes cover exported
declarations and layouts; native linker success is not treated as E semantic
compatibility proof.

## Visibility

Existing `.eh` public/private semantics are unchanged. No new visibility keyword
is introduced. Private definitions remain in their owning module object.


## DO025.2 canonical ABI fingerprint

Public ABI fingerprints encode module identity, ordered parameter types, return
type, structure/array layouts (size, alignment, fields, offsets and referenced
type structure), calling convention and visibility. Incidental `SymbolId` or
`TypeId` indices and absolute paths are excluded. Recursive references are
rendered by stable reference names with bounded recursion.
