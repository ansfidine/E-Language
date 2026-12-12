@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> numbers = MemoryAllocate<integer>(2);
    if (numbers == null) { return 1; }
    display numbers[2];
    return 0;
}
