@lang en;
#include<collection.eh>

function main() {
    define DynamicArray<integer> numbers =
        ArrayCreate<integer>(0);

    loop (from 1 to 5) {
        if (not ArrayAppend(
            PointerAddress(numbers),
            counter * 10
        )) {
            ArrayFree(PointerAddress(numbers));
            return 1;
        }
    }

    display "Initial length:";
    display ArrayLength(numbers);

    if (not ArrayResize(
        PointerAddress(numbers), 8, 100
    )) {
        ArrayFree(PointerAddress(numbers));
        return 1;
    }

    numbers[2] = 35;

    define long i = 0;
    define long sum = 0;

    while (i < ArrayLength(numbers)) {
        display numbers[i];
        sum = sum + numbers[i];
        i = i + 1;
    }

    display "Sum:";
    display sum;

    ArrayFree(PointerAddress(numbers));
    ArrayFree(PointerAddress(numbers));

    display "Final length:";
    display ArrayLength(numbers);

    return 0;
}
