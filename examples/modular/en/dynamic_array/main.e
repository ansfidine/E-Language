@lang en;
#include "array_ops.eh"
#include<collection.eh>

function main() {
    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);
    define Pointer<DynamicArray<integer>> reference = PointerAddress(numbers);

    if (not appendValue(reference, 10)) { ArrayFree(reference); return 1; }
    if (not appendValue(reference, 20)) { ArrayFree(reference); return 2; }
    if (not appendValue(reference, 30)) { ArrayFree(reference); return 3; }

    display ArrayLength(numbers);
    display ArrayCapacity(numbers);
    display sumValues(reference);

    if (not resizeValues(reference, 5, 7)) { ArrayFree(reference); return 4; }
    display ArrayLength(numbers);
    display numbers[4];
    display sumValues(reference);

    ArrayFree(reference);
    return 0;
}
