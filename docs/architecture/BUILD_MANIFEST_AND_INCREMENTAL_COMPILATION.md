# Build Manifest and Incremental Compilation (DO025 proposal)

**Status:** Proposed with the Stage C contract; not implemented.

## Manifest

The proposed `ec-manifest-v1` is a deterministic line-oriented text format with
no new serialization dependency. It records compiler version, runtime ABI,
target, native toolchain identity, profile, module identities, relative paths,
source/interface/dependency SHA-256 hashes, native options, runtime
capabilities, object identities and ordered link inputs. Unknown versions,
malformed rows, duplicate modules and missing fields are rejected.

## Invalidation

A cached module object is reusable only when source, header/interface,
transitive dependency, compiler, runtime ABI, target, profile, native compiler,
relevant native flags and capability hashes all match. Content hashes are
authoritative; timestamps are advisory. Whole-project semantic validation always
runs. Interface changes invalidate dependants; implementation-only changes may
reuse unaffected dependants.

## Cache

Initial scope is project-local. Entries are written to temporary siblings,
validated and atomically renamed under a project-local lock. Symlink traversal,
path escape, stale metadata, target/profile contamination, unexpected object
replacement and corrupted entries are rejected or rebuilt. Native objects are
treated as executable inputs; a filename match never authorizes reuse. No
global, remote or network cache is introduced.


## DO025.2 strict manifest

`ec-manifest-v1` binds canonical ABI fingerprints, exact resolved module source
identities and content hashes, native source/header/library identities, object
size and SHA-256, and ordered link inputs. Duplicate singleton/unknown fields,
unsafe paths, mismatched target/profile and tampered artifacts are rejected. No
cache is read; every build is clean.
