@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(3);

    if (numbers == null) { return 1; }

    numbers[1] = 25;

    define Pointer<integer> element = PointerAddress(numbers[1]);

    PointerValue(element) = 50;

    display numbers[1];

    element = null;
    MemoryFree(numbers);
    numbers = null;

    return 0;
}
