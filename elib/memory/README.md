# elib.memory

Canonical specialized ELib module for explicit native allocation.

- French header: `memoire.eh`
- English header: `memory.eh`
- One shared implementation and one canonical runtime.
- Public names are library functions, never lexer keywords.
- Requires the compiler-assisted native memory runtime.

Implemented in DO013:

- typed allocation (`MemoireAllouer<T>` / `MemoryAllocate<T>`)
- explicit release (`MemoireLiberer` / `MemoryFree`)
- typed reallocation (`MemoireReallouer<T>` / `MemoryReallocate<T>`)
- live-allocation registry validation and debug leak reporting

Deferred: size/copy/move/fill, pointer fields, pointer arithmetic, dynamic
arrays, general FFI and package management.
