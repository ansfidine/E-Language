@lang en;
#include<memory.eh>
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    MemoryFree(value);
    MemoryFree(value);
    return 0;
}
