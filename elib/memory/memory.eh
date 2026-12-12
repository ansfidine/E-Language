/* ELib memory module — English public header (DO013).
 *
 * Canonical module: elib.memory
 *
 * Public API (implemented by the compiler-assisted native memory runtime):
 *   MemoryAllocate<T>(count) -> Pointer<T>
 *   MemoryFree(pointer) -> void
 *   MemoryReallocate<T>(pointer, count) -> Pointer<T>
 *   MemorySize(pointer) -> long
 *   MemoryCopy(destination, destinationOffset, source, sourceOffset, count) -> void
 *   MemoryMove(destination, destinationOffset, source, sourceOffset, count) -> void
 *   MemoryFill(destination, offset, count, value) -> void
 *
 * These names are library API names, not reserved language keywords.
 * The French alias is memoire.eh / MemoireAllouer / MemoireLiberer /
 * MemoireReallouer. There is one canonical module and one runtime.
 */
