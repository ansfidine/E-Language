@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> source = MemoryAllocate<integer>(8);
    if (source == null) { return 1; }
    define Pointer<integer> destination = MemoryAllocate<integer>(8);
    if (destination == null) { MemoryFree(source); return 1; }

    MemoryFill(source, 0, 8, 3);
    source[2] = 9;
    MemoryCopy(destination, 0, source, 0, 8);
    MemoryMove(destination, 2, destination, 0, 6);
    display MemorySize(destination);
    display destination[0];
    display destination[2];
    display destination[7];
    MemoryFree(destination);
    MemoryFree(source);
    return 0;
}
