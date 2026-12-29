# DO025.2 — Approved Contract Traceability

**Contract:** `SEPARATE_COMPILATION_CONTRACT_DO025.md`, ADR-133, 23 items.  
**Implementation:** `14307c9` (compiler `7f7334c`), CI `52444825469`.

| # | Decision | Implementation / evidence | Status |
|---:|---|---|---|
| 1 | Internal `EC_SEPARATE_COMPILATION=1` | Selector retained for build/run; ordinary trace/fault hooks gated | Implemented |
| 2 | Single-unit default/reference | Default codegen retains `ec_fn_*`/`ec_struct_*`; all baseline tests pass | Implemented |
| 3 | No public `--separate`; `--keep-c` rejected in separate | CLI surface unchanged | Implemented |
| 4 | Module identity rules | Normalized project-relative `local:` identity; absolute/root escape/case collision checks; exact module source map | Implemented |
| 5 | Stable symbols | `ec_m_<module-sha256[..12]>_<name>_<f|p>` in separate mode only; relocation/order/insertion test | Implemented |
| 6 | Visibility | Public-only module headers; private prototypes in owner module/entry only | Implemented |
| 7 | Internal generated headers/assertions | `ec_types.h`, `ec_runtime.h`, `ec_module_<hash>.h`; ABI/layout assertions | Implemented |
| 8 | One shared runtime | One `ec_runtime.c`/object; private registries only there; cross-module memory test | Implemented |
| 9 | Capability selection | Existing selective runtime blocks; math/string/file/collection/input tests | Implemented |
| 10 | Native objects | Module, entry, runtime and native source objects in staging; hash names | Implemented |
| 11 | `.eo` deferred | No public object format | Deferred as approved |
| 12 | `.elib` deferred | No public library format | Deferred as approved |
| 13 | Dependency graph/cycles | Whole-project semantic analysis; existing cycle tests | Implemented |
| 14 | `ec-manifest-v1` | Canonical ABI, content hashes, object size+SHA-256, native records, ordered links | Implemented |
| 15 | Invalidation foundations | Content/interface/dependency fingerprints; no reuse | Foundation only |
| 16 | Semantic validation always | Separate backend uses analyzed HIR before generation | Implemented |
| 17 | Project-local cache/lock | No cache; OS-backed destination locks | Locks implemented; cache deferred |
| 18 | Cache security | No cache read; malformed manifests rejected | Deferred cache |
| 19 | Static libraries research-only | No generation | Deferred as approved |
| 20 | Internal artifacts | Staging-only headers/objects/manifest; no public SDK | Implemented |
| 21 | Deferred ABI capabilities | DO024 scalar ABI unchanged | Preserved |
| 22 | Test/CI plan | Ordinary + test-support suites, native required, separate sanitizers, tri-platform CI | Implemented |
| 23 | A4 symbol restriction | C17 keywords/leading underscore/`main`/`ec_` rejected | Implemented |

**Approved layout (R05):** dedicated `ec_entry.c`, per-module
`ec_module_<hash>.h/.c`, `ec_types.h`, `ec_runtime.h`, one `ec_runtime.c`.
Link order: entry, modules sorted by canonical identity, runtime, native objects,
native libraries, platform libraries. No public format is exposed.

Cache reuse, public `.eo`/`.elib`, package distribution, static-library
distribution, public `--separate`, global/remote caches and general FFI remain
deferred.
