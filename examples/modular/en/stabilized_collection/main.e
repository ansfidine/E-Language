@lang en;
#include<collection.eh>
#include "statistics.eh"

function main() {
    define DynamicArray<integer> numbers =
        ArrayCreate<integer>(0);

    if (not ArrayResize(
        PointerAddress(numbers), 5, 20
    )) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }

    display calculateSum(PointerAddress(numbers));

    ArrayFree(PointerAddress(numbers));

    return 0;
}
