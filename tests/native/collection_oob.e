@lang en;
#include<collection.eh>

function main() {
    define DynamicArray<integer> values = ArrayCreate<integer>(0);
    if (not ArrayAppend(PointerAddress(values), 1)) { return 1; }
    display values[1];
    return 0;
}
