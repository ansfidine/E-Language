@lang en;
#include "storage.eh"
#include<memory.eh>

function main() {
    define Pointer<integer> values = create(2);
    if (values == null) { return 1; }
    values[0] = 10;
    values[1] = 20;
    define Pointer<integer> grown = resize(values, 4);
    if (grown == null) { MemoryFree(values); return 1; }
    values = grown;
    values[3] = 40;
    display values[0];
    display values[3];
    MemoryFree(values);
    values = null;
    return 0;
}
