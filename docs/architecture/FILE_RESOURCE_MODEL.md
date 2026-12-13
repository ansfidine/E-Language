# Opaque File Resource Model — Proposal

**Status:** Proposed only. `File`/`Fichier` source type and advanced operations
are not implemented until focused owner approval.

## Descriptor

Proposed portable internal descriptor:

```c
typedef struct {
    uint64_t identity;   /* 0 = empty/reset; nonzero generation-based identity */
    int64_t native_slot; /* registry slot, never exposed */
    int32_t mode;        /* proposed Read/Write/Append encoding */
    int32_t state;       /* proposed open/closed/reset state */
} ec_file;
```

Native OS handles are stored in a separate registry, never directly in E
source or public ABI. The descriptor is opaque to E; fields are not accessible.
File identities are distinct from memory allocation identities.

## Identity and stale handles

- Each open allocates a new generation identity, not the native handle value.
- Registry slots may be reused; generation/identity distinguishes lifetimes.
- A stale descriptor identity must not become valid because the OS reused a
  handle number.
- Identity exhaustion returns a recoverable failure; registry corruption is a
  controlled diagnostic.
- Exact descriptor size/ABI is pending approval.

## Modes

Proposed typed constants, not a general enum and not global keywords:

| French | English | Proposed value |
|---|---|---:|
| `ModeLecture` | `ReadMode` | 1 |
| `ModeEcriture` | `WriteMode` | 2 |
| `ModeAjout` | `AppendMode` | 3 |

No implicit integer-to-mode conversion, user construction or general enum is
approved. Exact representation/ABI requires approval.

## Ownership

The resource is not a copyable value. Reject:

- implicit/by-value copy or ownership transfer;
- resource structure fields/fixed arrays/dynamic arrays;
- heap allocation/copy/fill through memory APIs;
- unapproved resource returns;
- resource-address escapes beyond valid lifetime;
- descriptor duplication through aliases that create two closers.

Creation (`FileOpen`) may initialize a resource without an observable duplicate.
Non-owning access is proposed through a restricted typed reference
(`Pointeur<Fichier>` / `Pointer<File>`) for approved operations; whether
user-defined functions may receive it remains pending. Queries must not copy
ownership.

## Empty/reset and null

A reset descriptor has identity 0, length-like fields zero and no native handle.
Repeated `FileClose(PointerAddress(resource))` on a valid reset descriptor is a
no-op. Failed open returns an empty/failed result according to the approved
error contract. Whether `resource == null` is legal is **pending**: the existing
`null` model is pointer-only, so extending it to a value resource requires
focused approval. Do not silently add it.

## Closure

`FileClose(PointerAddress(report))` must validate identity, close exactly the
recorded native resource, record close failure, reset the descriptor, and avoid
closing a reused native handle. Ambiguous close results are not blindly retried.
Repeated close of a reset descriptor is a no-op; stale descriptor pointers are
not resurrected.

## Registry

Proposed open-addressed/resource registry separate from the memory registry:
identity, native handle/slot, mode, state, generation, open source location.
Preparation/reservation occurs before publishing/opening when possible; failed
publication closes the native handle. Debug leak reports include identity,
source location and mode, avoiding full paths/content. Mandatory validation
remains in release. Exact capacity, identity bits and exhaustion policy are
pending approval.

## Deferred

Read/Eof destination ownership, callbacks, locking, seeking, atomic replace,
durability, directory management, external native file handles and public ABI
exposure.
