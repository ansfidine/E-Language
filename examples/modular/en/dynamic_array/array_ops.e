@lang en;
#include "array_ops.eh"
#include<collection.eh>

function integer normalize(integer value) {
    return value;
}

function boolean appendValue(Pointer<DynamicArray<integer>> values, integer value) {
    return ArrayAppend(values, normalize(value));
}

function boolean resizeValues(Pointer<DynamicArray<integer>> values, long length, integer fill) {
    return ArrayResize(values, length, normalize(fill));
}

function integer sumValues(Pointer<DynamicArray<integer>> values) {
    define integer total = 0;
    define long i = 0;
    while (i < ArrayLength(PointerValue(values))) {
        total = total + PointerValue(values)[i];
        i = i + 1;
    }
    return total;
}
