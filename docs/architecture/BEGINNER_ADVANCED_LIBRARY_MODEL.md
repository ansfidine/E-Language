# Beginner and Advanced ELib Interface Model

**Status:** Architecture direction (DO021). No new beginner text/file operations
are authorized for implementation by this document.

## Official principle

> Easy to learn. Ready for C. Simple by default. Powerful when needed.

ELib should offer, where appropriate:

1. a beginner-friendly interface;
2. an advanced explicit-control interface;
3. one shared runtime;
4. consistent behavior across levels;
5. documentation explaining when each is appropriate.

There are no separate beginner/advanced language modes.

## Existing file model

Beginner:

```c
@lang en;
#include<file.eh>
function main() {
    if (not write("report.txt", "Bonjour Easy C")) { return 1; }
    return 0;
}
```

Advanced:

```c
define File file = FileInit();
FileOpen(PointerAddress(file), "report.txt", WriteMode);
FileWrite(PointerAddress(file), "Bonjour", PointerAddress(bytes));
FileClose(PointerAddress(file));
```

Both use one native file runtime and the same UTF-8/error/filesystem semantics.
The beginner API does not expose handles, modes, registries or status enums.

## Future text model

Candidate beginner literal concatenation:

```c
define string message = "Bonjour" + " Easy C";
display message;
```

This is not approved. Literal-only concatenation could be a compile-time
operation with no allocation; runtime/owned concatenation needs an explicit
ownership result and error contract. The owned advanced API remains
`StringCreate`/`StringAppend`/`StringReserve`/`StringFree` after approval.

## Error handling alternatives

| Model | Beginner fit | Tradeoff |
|---|---|---|
| boolean | Simple | Loses cause; empty result ambiguity |
| typed status | Explicit | More vocabulary |
| status query | Compact | Global state/threading ambiguity |
| fatal runtime | Simple | Unsuitable for expected allocation failure |

Beginner operations must not hide allocation failure or terminate on expected
errors. A bounded status or boolean plus explicit error query may be considered,
but no new public error mechanism is approved.

## Shared runtime

Simplified operations must delegate to the same internal primitives as advanced
operations. They must not create divergent UTF-8, allocation, file or resource
semantics. Beginner file writing already delegates to a temporary advanced
resource internally.

## Naming and imports

Additional file words (`lire`, `ajouter`, `existe`, `taille`, `supprimer`,
`renommer`, `copier`) are proposed only, not global keywords. Text operations
remain `elib.string` exports. Import visibility and name collisions require a
focused library review before implementation.

## Unresolved decisions

- Literal-only concatenation semantics.
- Runtime concatenation result ownership.
- Beginner text length/comparison/join/search APIs.
- Beginner error reporting.
- Whether beginner file operations are free functions or a resource wrapper.
- Import-level namespace partitioning.
- Exact interaction between beginner and advanced text types.

## Recommended scope

Approve the owned advanced API first. Implement it with explicit ownership and
checked failures. Research literal-only concatenation and a small beginner
length/display layer separately; do not add automatic allocation or hidden
ownership.
