@lang en;
#include "storage.eh"
#include<memory.eh>

function main() {
    define Pointer<integer> values = create(3);

    if (values == null) {
        return 1;
    }

    values[0] = 10;
    values[1] = 20;
    values[2] = 30;

    define Pointer<integer> grown = resize(values, 4);
    if (grown == null) {
        MemoryFree(values);
        return 1;
    }
    values = grown;
    values[3] = 40;

    loop (from 0 to 3) {
        display values[counter];
    }

    MemoryFree(values);
    values = null;

    return 0;
}
