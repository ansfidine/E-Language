@lang en;
#include<collection.eh>

function main() {
    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);

    if (not ArrayAppend(PointerAddress(numbers), 10)) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }
    if (not ArrayAppend(PointerAddress(numbers), 20)) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }
    if (not ArrayAppend(PointerAddress(numbers), 30)) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }

    define long i = 0;
    while (i < ArrayLength(numbers)) {
        display numbers[i];
        i = i + 1;
    }

    ArrayFree(PointerAddress(numbers));
    return 0;
}
