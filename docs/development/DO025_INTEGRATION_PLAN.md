# DO025 Integration Plan

| Gate | Scope | Owner checkpoint | Status |
|---|---|---|---|
| A | Eight DO024 audit findings | Compatibility check if material | Implemented; CI `50152391259` green |
| B | Runtime safety/performance consolidation | None beyond approved direction | Implemented; runtime identity review recorded |
| C | Separate compilation architecture | Mandatory approval | Approved 2026-12-18 (ADR-133) |
| D | Module graph, HIR and codegen | Stage C approval | Corrected and verified (DO025.1) |
| E | Incremental manifests/cache | Stage C approval | Content-hash manifest implemented/validated; cache reuse deferred |
| F | Canonical examples/documentation | Stage C approval | Implemented |
| G | Verification/performance | Stage C approval | Verified (DO025.1) |
| H | Integrated quality gate | Approved architecture only | CI `52444825469` green (DO025.2) |
| I | Final report | Independent review | DO025.2 report prepared |

Stage A corrections: deterministic native library resolution, protected build
inputs, platform-aware header paths, native symbol validation, executable math
fixtures, corrected reference generation, mandatory native test policy and
expanded registry evidence. Stage B review records one runtime instance in the
existing single-unit backend.

Stage C was approved on 2026-12-18 (ADR-133). The internal
`EC_SEPARATE_COMPILATION=1` backend generates per-module C17 units, one shared
runtime object, native objects, and a validated `ec-manifest-v1` foundation.
The single-unit backend remains the default. Cache reuse, public object/library
formats and public CLI options remain deferred.
