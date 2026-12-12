@lang en;
#include "storage.eh"
#include<memory.eh>

function Pointer<integer> create(integer size) {
    return MemoryAllocate<integer>(size);
}

function Pointer<integer> resize(Pointer<integer> values, integer size) {
    return MemoryReallocate<integer>(values, size);
}
