# Object and Library Format Research (DO025)

**Status:** Research only. No public format is implemented or frozen.

## Public E object (`.eo`)

| Option | Advantages | Costs |
|---|---|---|
| Native object + metadata sidecar | Toolchain-friendly, debuggable | Two-file integrity, relocation and metadata drift |
| E-specific container | Complete metadata, portable | Custom tooling, inspection and linker integration |
| Native object + deterministic manifest | Simple native pipeline, explicit metadata | Manifest identity/lifetime rules, distribution coupling |
| Deferred public format | No premature freeze | No reusable binary distribution yet |

Recommendation for DO025: keep native objects internal and defer `.eo`. Revisit
after the shared-runtime ABI, manifest and cache rules are stable.

## Public E library (`.elib`)

`.elib` is not the existing ELib standard library, a native static archive, or a
package artifact. A future format would need target/ABI metadata, exported
interfaces, runtime compatibility and integrity checks. DO025 keeps native
static-library generation research-only and freezes no library format.

## Integrity

Any future artifact must bind compiler version, runtime ABI, target, interface
hashes, dependencies and object identities. Native objects are executable build
inputs, not harmless data; validation must precede reuse or distribution.
