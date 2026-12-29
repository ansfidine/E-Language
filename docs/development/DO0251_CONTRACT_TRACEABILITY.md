# DO025.1 — Approved Contract Traceability

**Contract:** `SEPARATE_COMPILATION_CONTRACT_DO025.md` (23 owner-approved items)  
**Implementation:** `7176972`, CI `52414531535`

| # | Approved decision | Implementation | Evidence | Status |
|---:|---|---|---|---|
| 1 | Internal Phase 1 selector `EC_SEPARATE_COMPILATION=1` | `separate_enabled`; `build`/`run` route through it | selector and trace tests | Implemented |
| 2 | Single-unit default/reference | Default path unchanged; differential tests | `separate_compilation.rs`, all baseline tests | Implemented |
| 3 | Public CLI unchanged; no `--separate` | No new public option; `--keep-c` rejected only in separate mode | CLI tests | Implemented |
| 4 | Module identity rules | `normalize_module_identity`; project-relative `local:` identities; separator normalization; escape/absolute rejection | identity unit test; relocation test | Implemented |
| 5 | Symbol identity `ec_m_<hash>_<name>_<kind>` | Module-SHA-256 prefix, public `_f`/private `_p`, collision rejection | generated symbols and stability test | Implemented |
| 6 | Existing visibility; no new keyword | `HirFunction.is_public` from semantic declarations; public-only shared header | public/private header inspection | Implemented |
| 7 | Internal generated headers and ABI assertions | `ec_program.h`; structure/array/ABI `_Static_assert`s | generated header tests | Implemented |
| 8 | One shared runtime object | One `ec_runtime.c` unit; registries only there | runtime header/state test; cross-module memory test | Implemented |
| 9 | Whole-graph capability selection | Existing memory/string/input/math/collection/file selection | math/runtime tests | Implemented |
| 10 | Native objects internal | `compile_object`, hash-named `.o`/`.obj` | trace/build tests | Implemented |
| 11 | `.eo` deferred | No public object format | source absence | Deferred as approved |
| 12 | `.elib` deferred | No public library format | source absence | Deferred as approved |
| 13 | Dependency graph/cycles preserved | Whole-project loader/semantic analysis retained | existing modular/cycle tests | Implemented |
| 14 | `ec-manifest-v1` schema | Content hashes, module/object/link/native records | manifest validation tests | Implemented |
| 15 | Content-hash invalidation rules | SHA-256 source/interface/dependency/object data; no reuse | fingerprint tests | Implemented as foundation |
| 16 | Semantic validation always runs | Separate backend uses existing analyzed HIR | all separate tests | Implemented |
| 17 | Project-local cache/lock policy | No cache; destination locks for publication | lock tests | Lock implemented; cache deferred |
| 18 | Cache security/corruption | No cache is read; malformed manifests rejected | manifest tests | Cache deferred as approved |
| 19 | Static-library generation research-only | No generation | source absence | Deferred as approved |
| 20 | Internal artifacts not public | Generated header/objects/manifest in staging | staging inspection | Implemented |
| 21 | Deferred capabilities remain deferred | No pointers/strings/callbacks/variadics/aggregates at native boundary, no C++/FFI | DO024 tests | Preserved |
| 22 | Test/CI plan sufficient | 701 tests; separate sanitizer; tri-platform CI | Gate H evidence | Implemented |
| 23 | A4 native namespace restriction approved | C17 keywords/leading underscore/`main`/`ec_` rejected | semantic tests | Implemented |

Cache reuse, public `.eo`, `.elib`, static-library distribution, public
`--separate`, global/remote caches and native ownership transfer remain deferred
under the approved contract.
