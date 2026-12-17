# DO025 Integration Plan

| Gate | Scope | Owner checkpoint | Status |
|---|---|---|---|
| A | Eight DO024 audit findings | Compatibility check if material | Implemented; CI `50152391259` green |
| B | Runtime safety/performance consolidation | None beyond approved direction | Implemented; runtime identity review recorded |
| C | Separate compilation architecture | Mandatory approval | Contract prepared; awaiting approval |
| D | Module graph, HIR and codegen | Stage C approval | Blocked |
| E | Incremental manifests/cache | Stage C approval | Blocked |
| F | Canonical examples/documentation | Stage C approval | Blocked |
| G | Verification/performance | Stage C approval | Blocked |
| H | Integrated quality gate | Approved architecture only | Blocked |
| I | Final report | Independent review | Blocked |

Stage A corrections: deterministic native library resolution, protected build
inputs, platform-aware header paths, native symbol validation, executable math
fixtures, corrected reference generation, mandatory native test policy and
expanded registry evidence. Stage B review records one runtime instance in the
existing single-unit backend.

Stage C is the mandatory stopping point. No separate-compilation code is written
until `SEPARATE_COMPILATION_CONTRACT_DO025.md` is explicitly approved.
