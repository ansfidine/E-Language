# DO025 — Runtime Identity Review (Stage B)

**Status:** Completed for the existing single-unit backend. Separate-compilation
runtime identity is a Stage C/D requirement and is not implemented yet.

## Mutable state inventory

| State | Owner | Cross-module evidence |
|---|---|---|
| Allocation registry | Generated runtime | `modular_cross_module_memory_operations_share_one_registry` |
| Dynamic string registry | Generated runtime | dynamic-string and modular reference tests |
| Collection ownership metadata | Generated runtime | modular dynamic-array tests |
| File resource registry | Generated runtime | file-resource and modular tests |
| Console input buffering | Generated runtime | standard-input tests |
| Runtime diagnostics/source mapping | Generated runtime | modular source-mapping tests |
| Debug accounting | Generated runtime | debug/release parity tests |

The existing single-unit backend emits one runtime instance in one translation
unit, so cross-module calls already share one authoritative state. No new
registry copy was introduced by DO025 Stage A/B.

## Stage C/D requirement

The approved separate backend must emit exactly one runtime object per
executable and must not place mutable registry definitions in module objects.
Stage D acceptance must include cross-module allocation, validation, release,
dynamic strings, collections, files and math capability selection.
