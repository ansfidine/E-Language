@lang en;
#include "statistics.eh"

function long calculateSum(
    Pointer<DynamicArray<integer>> numbers
) {
    define long sum = 0;
    define long i = 0;

    while (
        i < ArrayLength(PointerValue(numbers))
    ) {
        sum = sum + PointerValue(numbers)[i];
        i = i + 1;
    }

    return sum;
}
