@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(3);
    if (numbers == null) { return 1; }
    numbers[0] = 3;
    numbers[2] = 5;
    display numbers[0] + numbers[2];
    numbers[1] = 4;
    define Pointer<integer> element = PointerAddress(numbers[1]);
    PointerValue(element) = 8;
    display numbers[1];
    define Pointer<integer> refs[2] = { PointerAddress(numbers[2]), null };
    display PointerValue(refs[0]);
    element = null;
    refs[0] = null;
    MemoryFree(numbers);
    numbers = null;
    return 0;
}
