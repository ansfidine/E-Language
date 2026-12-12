@lang en;
#include<memory.eh>

function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(4);
    if (values == null) { return 1; }
    MemoryCopy(values, 1, values, 0, 3);
    MemoryFree(values);
    return 0;
}
