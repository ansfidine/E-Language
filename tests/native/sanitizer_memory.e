@lang en;
#include<memory.eh>
struct Pair { integer first; integer second; }
function main() {
    define Pointer<integer> value = MemoryAllocate<integer>(1);
    if (value == null) { return 1; }
    PointerValue(value) = 25;
    display PointerValue(value);
    define Pointer<integer> resized = MemoryReallocate<integer>(value, 4);
    if (resized == null) { MemoryFree(value); return 2; }
    value = resized;
    display PointerValue(value);
    MemoryFree(value);
    value = null;

    define Pointer<Pair> pair = MemoryAllocate<Pair>(1);
    if (pair == null) { return 3; }
    PointerValue(pair).first = 7;
    display PointerValue(pair).first;
    MemoryFree(pair);
    pair = null;

    define Pointer<integer> empty = MemoryAllocate<integer>(0);
    if (empty == null) { display 0; }
    MemoryFree(empty);
    MemoryFree(null);
    return 0;
}
