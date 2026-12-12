@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> source =
        MemoryAllocate<integer>(5);

    if (source == null) {
        return 1;
    }

    define Pointer<integer> destination =
        MemoryAllocate<integer>(5);

    if (destination == null) {
        MemoryFree(source);
        return 1;
    }

    MemoryFill(source, 0, 5, 10);
    MemoryFill(destination, 0, 5, 0);

    source[2] = 50;

    MemoryCopy(destination, 0, source, 0, 5);

    MemoryMove(
        destination, 1,
        destination, 0,
        4
    );

    MemoryFill(destination, 0, 1, 99);

    display MemorySize(destination);

    loop (from 0 to 4) {
        display destination[counter];
    }

    MemoryCopy(destination, 5, source, 5, 0);

    MemoryFree(destination);
    MemoryFree(source);

    destination = null;
    source = null;

    MemoryFree(source);

    return 0;
}
