@lang en;
#include<collection.eh>

function main() {
    define DynamicArray<integer> values = ArrayCreate<integer>(0);
    define integer i = 0;
    while (i < 20) {
        if (not ArrayAppend(PointerAddress(values), i)) { return 1; }
        i = i + 1;
    }
    values[5] = 500;
    display ArrayLength(values);
    display ArrayCapacity(values);
    display values[5];
    if (not ArrayResize(PointerAddress(values), 25, 7)) { return 2; }
    display ArrayLength(values);
    display values[24];
    if (not ArrayResize(PointerAddress(values), 3, 0)) { return 3; }
    display ArrayLength(values);
    display values[2];
    ArrayFree(PointerAddress(values));
    display ArrayLength(values);
    return 0;
}
