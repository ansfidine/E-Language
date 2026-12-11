@lang en;
#include<memory.eh>
function Pointer<integer> resize(Pointer<integer> value) {
    return MemoryReallocate<integer>(value, 2);
}
function main() {
    define integer local = 1;
    define Pointer<integer> value = resize(PointerAddress(local));
    return 0;
}
