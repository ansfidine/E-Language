#include <inttypes.h>
#include <stdio.h>

#include "array_ops.h"

int main(void) {
    DynamicArray numbers = {0};

    if (!array_append(&numbers, 10) ||
        !array_append(&numbers, 20) ||
        !array_append(&numbers, 30)) {
        array_free(&numbers);
        return 1;
    }

    printf("%zu\n", numbers.length);
    printf("%zu\n", numbers.capacity);
    printf("%" PRId32 "\n", array_sum(&numbers));

    if (!array_resize(&numbers, 5, 7)) {
        array_free(&numbers);
        return 2;
    }
    printf("%zu\n", numbers.length);
    printf("%" PRId32 "\n", numbers.data[4]);
    printf("%" PRId32 "\n", array_sum(&numbers));

    array_free(&numbers);
    return 0;
}
