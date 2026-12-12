/* Pedagogical traditional C17 equivalent of examples/{en,fr}/heap_array.e.
 * Hand-written documentation, not compiler-generated C17. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int32_t *numbers = malloc(5u * sizeof *numbers);
    if (numbers == NULL) {
        return 1;
    }
    for (int32_t i = 0; i < 5; i++) {
        numbers[i] = i * 10;
    }
    for (int32_t i = 0; i < 5; i++) {
        printf("%" PRId32 "\n", numbers[i]);
    }
    free(numbers);
    numbers = NULL;
    return 0;
}
