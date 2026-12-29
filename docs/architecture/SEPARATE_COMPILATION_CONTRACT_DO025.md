# DO025 Separate Compilation Architecture Contract

**Status:** APPROVED by the project owner on 2026-12-18 at the mandatory
Stage C checkpoint (all 23 items). ADR-133 records the approval. Stage D–I
implementation is authorized.

**Baseline:** `dfe74dd8005665976ff4c72b28bb858f6f0b70e2`  
**Branch:** `feature/do025-separate-compilation`  
**Related:** ADR-133 onwards (to be recorded after approval),
`MODULE_IDENTITY_AND_ABI.md`, `SHARED_RUNTIME_LINKAGE.md`,
`BUILD_MANIFEST_AND_INCREMENTAL_COMPILATION.md`,
`OBJECT_AND_LIBRARY_FORMAT_RESEARCH.md`.

## 1. Objective and non-goals

DO025 adds an internal native-object backend while preserving the existing
single-unit backend as the default and compatibility reference. The objective is
reliable module-specific C17 units, one shared runtime instance per executable,
deterministic dependency metadata and safe incremental foundations.

Non-goals: public `.eo` or `.elib` formats, package management, native pointer or
string interoperability, callbacks, variadics, aggregates by value at the
native C boundary, C++, dynamic loading, general FFI, automatic memory
management, OOP, remote or global caches, and changing beginner `ec run main.e`
behavior.

## 2. Compilation model

```text
E sources and .eh headers
        |
whole-project loading, module graph, semantic analysis
        |
module-specific typed HIR partitions
        |
generated internal headers + module C17 units
        |
native object compilation (one object per module)
        |
one generated shared-runtime C17 unit -> one runtime object
        |
native linker (deterministic input order)
        |
transactional executable publication
```

Whole-project semantic analysis is retained initially. Separate native
compilation does not require independently type-checking a module without its
dependencies.

## 3. Backend selection and migration

Recommended staged migration:

1. **Phase 1 (DO025 implementation):** the separate backend is an internal
   experimental path selected only by `EC_SEPARATE_COMPILATION=1`. It is not a
   public CLI option and is not advertised to beginners.
2. **Phase 2 (after differential verification):** propose an explicit
   `--separate` option for `build`/`run` in a later approved checkpoint.
3. **Phase 3 (after broader verification):** consider making it the default;
   removal of the single-unit backend requires a separate approved decision.

The default backend remains the existing single unit for every DO025 public
command. Existing commands (`check`, `translate`, `build`, `run`) keep their
current syntax and behavior. `translate --to c` continues to emit one C unit.

## 4. Module identity

- Identity is the canonical project-relative source path using `/` separators,
  anchored at the project root selected from the entry source.
- Header/implementation pairs share one logical module identity derived from the
  header path when present, otherwise the implementation path.
- French and English source roots are distinct files but share semantic
  identities through the existing canonical module/export mapping.
- Absolute machine paths, traversal order, temporary directories and object
  cache locations are excluded from identity.
- Duplicate logical identity, case-only collisions on case-insensitive
  filesystems, and paths escaping the project root are rejected.
- The manifest records both logical identity and project-relative path.

## 5. Symbol identity

- Public module symbols are named
  `ec_m_<module-hash-12>_<canonical-name>_<kind-suffix>`; private symbols use the
  same scheme with a `p` marker.
- `<module-hash-12>` is the first 12 lowercase hex digits of SHA-256 over the
  module identity string, not over file contents.
- `<canonical-name>` uses the existing French/English canonical semantic name
  and is sanitized to `[A-Za-z0-9_]`; collisions after sanitization are rejected.
- Generated runtime/prelude names keep the existing `ec_runtime_`, `ec_prelude_`
  and `ec_string_` namespaces. Module symbols cannot enter those namespaces.
- Native external symbols keep the approved DO024 alias/name exactly and are
  emitted once per compatible declaration.
- Function-local, structure, constant and helper identities are deterministic
  functions of module identity + canonical name + kind; declaration order and
  symbol table indices are not part of the public identity.

## 6. Visibility and interfaces

Existing `.eh` public declarations and private implementation declarations keep
their current semantics. No new visibility keyword is introduced. A module's
generated interface contains only declarations visible through its `.eh` plus
the internal representations required by participating units. Private
definitions are emitted only in their owning module object.

## 7. Cross-module ABI

Generated internal headers define:

- fixed scalar typedefs used by E (`int32_t`, `int64_t`, `float`, `bool`);
- existing structure layouts with `_Static_assert` size/alignment assertions;
- pointer representations as ordinary C pointers to existing internal types;
- function prototypes with the platform-default calling convention;
- resource value types by value where E already passes them by value, never as
  a promised public C ABI.

The E resource descriptors (`ec_dynamic_string`, file/resource handles, memory
registry identities) remain internal. No generated header is a stable public
interface. ABI compatibility is checked by compiler version + runtime ABI
version + representation assertions; native linker success alone is not proof
of E interface compatibility.

## 8. Generated headers

Internal artifacts:

- `ec_runtime.h`: runtime capability declarations and selected runtime types;
- `ec_module_<hash>.h`: public module interface, shared type declarations and
  representation assertions;
- `ec_entry.c`: exactly one entry unit for `main`/`principal`;
- `ec_module_<hash>.c`: one translation unit per module.

These files live under a controlled build directory and are not installed as a
public SDK.

## 9. Shared runtime linkage

One `ec_runtime.c` translation unit is generated per executable from the union
of runtime capabilities required by the whole module graph, compiled once into
one runtime object and linked exactly once. Module objects never embed mutable
registry definitions. The runtime object owns the allocation registry, dynamic
string registry, collection metadata, file registry, input buffering, runtime
diagnostics and debug accounting. DO024 selective mathematical emission is
preserved: core math only for integer/status use, decimal helpers and `-lm` only
for decimal math.

## 10. Native object architecture

One native object per E module, using the platform format (ELF, Mach-O, COFF).
Object names are content-independent deterministic build names derived from
module identity. Native external C sources may compile to separate native
objects. Final linking order is deterministic: entry object, module objects in
canonical module order, runtime object, native objects, native libraries,
platform libraries.

## 11. Public object and library formats

`.eo` remains deferred. DO025 does not define or emit a public E object. Native
objects are internal implementation artifacts. `.elib` remains deferred; the
existing ELib standard library is not a distributable package format. Research
options and tradeoffs are recorded in `OBJECT_AND_LIBRARY_FORMAT_RESEARCH.md`.

## 12. Dependency graph

Nodes: module headers, module implementations, imported E modules, native
sources, native headers, generated module interfaces, runtime capability set,
runtime unit, native objects, native libraries, final executable.
Edges: include/import, generated-interface dependency, capability requirement,
object link input. Existing module resolution and cycle diagnostics are
preserved. Unsupported cycles remain controlled diagnostics; recursive function
calls and existing legal module graphs are unchanged.

## 13. Build manifest

Deterministic, versioned, line-oriented text manifest (no new serialization
dependency), for example:

```text
format=ec-manifest-v1
compiler=<ec version>
runtime_abi=<integer>
target=<os>-<arch>
toolchain=<compiler identity>
profile=debug|release
module=<identity>\t<relative-path>\t<source-sha256>\t<interface-sha256>\t<object-id>
capability=<name>
link_input=<ordered identity>
```

Required fields: compiler version, runtime ABI, target, native toolchain
identity, profile, module identities, source/interface/dependency hashes,
native options, runtime capabilities, object identities and ordered link inputs.
Timestamps and native object bytes are not semantic identity. Manifest parsing
rejects unknown versions, malformed rows, duplicate modules and missing fields.

## 14. Incremental compilation and invalidation

A module object is reusable only when the manifest records an exact match for:
source content, header/interface content, transitive dependency hashes, compiler
version, runtime ABI, target, profile, native compiler identity, relevant native
flags and required runtime capabilities. Content SHA-256 is authoritative;
modification times are advisory only.

A cache hit never bypasses whole-project semantic validation. Implementation-only
changes may reuse dependants when interface hashes are unchanged; interface
changes invalidate all dependants. Runtime ABI/capability changes invalidate the
runtime object and affected modules. Native source/header changes rebuild
conservatively when complete dependency discovery is unavailable.

## 15. Cache scope and security

Initial cache is project-local under the build directory. No global, remote or
network cache is introduced. Entries are written to a temporary sibling,
validated, then atomically renamed. A project-local lock rejects unsupported
concurrent builds or serializes them. Symlink traversal, path escape, stale
metadata, target/profile contamination, unexpected object replacement and
corrupted entries are rejected or rebuilt safely. Cached native objects are
treated as executable build inputs: filename match alone never authorizes reuse.

## 16. Transactional publication and diagnostics

Executable publication remains staged and transactional; failed module
compilation, runtime compilation or linking never replaces a valid executable.
Generated C/object/manifest artifacts stay in controlled build directories.
Native compiler errors identify the generated unit and originating module where
possible. E diagnostics retain source locations.

## 17. Approval items

The owner must explicitly approve or amend each item:

1. [x] Separate compilation backend scope and internal Phase 1 selector
   (`EC_SEPARATE_COMPILATION=1`).
2. [x] Existing single-unit backend retained as default and differential
   reference.
3. [x] Public CLI behavior unchanged; no `--separate` option in DO025.
4. [x] Module identity rules (project-relative canonical path + logical module).
5. [x] Symbol identity rules (stable module hash + canonical name + kind).
6. [x] Existing visibility semantics; no new visibility keyword.
7. [x] Internal generated-header interface and `_Static_assert` policy.
8. [x] One shared runtime object per executable; no per-module registries.
9. [x] Runtime capability selection across the whole module graph.
10. [x] Native object generation as internal `.o`/COFF/Mach-O artifacts.
11. [x] `.eo` remains deferred.
12. [x] `.elib` remains deferred.
13. [x] Dependency graph nodes/edges and preservation of existing cycles.
14. [x] Manifest schema `ec-manifest-v1` and required fields.
15. [x] Content-hash incremental invalidation rules.
16. [x] Semantic validation always runs; cache never bypasses it.
17. [x] Project-local cache, atomic publication and lock policy.
18. [x] Cache security and corrupted-artifact behavior.
19. [x] Native static library generation remains research-only in DO025.
20. [x] Compatibility consequences (internal artifacts are not public contracts).
21. [x] Deferred capabilities listed in section 1 remain deferred.
22. [x] Test and CI plan in section 18 is sufficient for Stage D–H.
23. [x] Stage A A4 native-symbol namespace restriction (C17 keywords,
    implementation-reserved leading underscores, `main`, and the generated
    `ec_` namespace) is approved as a compatibility consequence.

## 18. Proposed verification

- Differential tests compare single-unit and separate backends for stdout,
  stderr contracts, exit status, runtime diagnostics, resource accounting and
  observable side effects; generated C text need not match.
- Module graph tests: single, multiple, diamond, duplicate imports, missing
  modules/headers, supported recursion, unsupported cycles, conflicting
  declarations, mixed language.
- Object tests compile and link actual objects, then execute them; object
  existence alone is not proof.
- Runtime identity tests allocate in one module and validate/release in another
  under existing ownership rules.
- Manifest/cache tests cover content, interface, compiler, runtime ABI, target,
  profile, toolchain and native-dependency invalidation; corrupted, truncated,
  stale, symlinked and concurrently written entries.
- Fault injection at module compile, runtime compile, object publication, final
  link, manifest publication and executable publication.
- Sanitizers, ASan/UBSan, exact-commit Ubuntu/macOS/Windows CI, benchmark suite
  for 1/10/50/100 modules.

## 19. Compatibility and deferred consequences

All E language semantics, French/English parity, existing public syntax,
diagnostics, runtime representations and CLI commands are preserved. The
single-unit backend remains available. Internal generated headers, native
objects, manifests and cache layouts are explicitly non-public and may change.
Deferred: public object/library formats, packages, native pointers/strings,
callbacks, variadics, aggregates by value at the native boundary, C++, dynamic
loading, automatic memory management and remote caches.

## 20. Approval record

- [x] Stage C contract approved as written.
- [x] Amendments recorded (if any).
- [x] ADR-133+ authorized.
- [x] Stage D implementation authorized.

**Approval record:** the owner approved all 23 items on 2026-12-18. Stage D–I
implementation proceeded under this contract; no public CLI or format was frozen.


## Implementation note — DO025.2

The approved internal layout is implemented: `ec_types.h`, `ec_runtime.h`,
`ec_module_<hash>.h/.c`, `ec_entry.c` and one `ec_runtime.c`. Link order is
entry, modules sorted by canonical identity, runtime, native objects, native
libraries and platform libraries. Headers/objects are internal and not public
contracts. See `DO0252_CONTRACT_TRACEABILITY.md`.
