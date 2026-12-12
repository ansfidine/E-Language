@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(5);

    if (numbers == null) { return 1; }

    loop (from 0 to 4) {
        numbers[counter] = counter * 10;
    }

    loop (from 0 to 4) {
        display numbers[counter];
    }

    MemoryFree(numbers);
    numbers = null;

    return 0;
}
