@lang en;
#include<memory.eh>
function main() {
    define long count = -1;
    define Pointer<integer> value = MemoryAllocate<integer>(count);
    return 0;
}
