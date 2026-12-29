# Shared Runtime Linkage (DO025 proposal)

**Status:** Proposed with the Stage C contract; not implemented.

Exactly one generated runtime C17 unit is compiled per executable and linked
exactly once. It contains the union of runtime capabilities required by the
whole module graph. Module objects never define private copies of mutable
registries.

The runtime object owns the allocation registry, dynamic string registry,
collection metadata, file registry, input buffering, runtime diagnostics and
debug accounting. DO024 selective mathematical emission is preserved: core math
only for integer/status operations, decimal helpers and `-lm` only for decimal
operations, and no runtime for unused imports or constants only.

Cross-module allocation and release continue under existing ownership rules. A
value created in one module is validated by the same registry in another module;
ownership restrictions are not weakened. Runtime ABI version and capability
identity participate in manifest/cache invalidation.


## DO025.2 link order

Dedicated entry object first, module objects sorted by canonical module identity,
then the single runtime object, then native objects and libraries. The runtime
header is `ec_runtime.h`; module interfaces include only public declarations.
