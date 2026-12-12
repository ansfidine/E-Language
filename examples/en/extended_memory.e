@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> source = MemoryAllocate<integer>(4);
    if (source == null) {
        return 1;
    }

    define Pointer<integer> destination = MemoryAllocate<integer>(4);
    if (destination == null) {
        MemoryFree(source);
        return 1;
    }

    MemoryFill(source, 0, 4, 5);
    source[1] = 10;

    MemoryCopy(destination, 0, source, 0, 4);
    MemoryMove(destination, 1, destination, 0, 3);

    display MemorySize(destination);

    loop (from 0 to 3) {
        display destination[counter];
    }

    MemoryFree(destination);
    MemoryFree(source);
    return 0;
}
