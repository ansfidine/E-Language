#include "statistics.h"

#include <stdio.h>
#include <stdlib.h>
#include <inttypes.h>

int main(void) {
    const size_t length = 5;
    int32_t *numbers = malloc(length * sizeof(*numbers));
    if (numbers == NULL) {
        return 1;
    }
    for (size_t i = 0; i < length; i++) {
        numbers[i] = 20;
    }
    printf("%" PRId64 "\n", calculate_sum(numbers, length));
    free(numbers);
    return 0;
}
