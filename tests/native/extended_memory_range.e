@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    MemoryFill(values, 1, 2, 7);
    MemoryFree(values);
    return 0;
}
