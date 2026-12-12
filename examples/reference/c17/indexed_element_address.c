/* Pedagogical traditional C17 equivalent of
 * examples/{en,fr}/indexed_element_address.e.
 * Hand-written documentation, not compiler-generated C17. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int32_t *numbers = malloc(3u * sizeof *numbers);
    if (numbers == NULL) {
        return 1;
    }
    numbers[1] = 25;

    int32_t *element = &numbers[1];
    *element = 50;

    printf("%" PRId32 "\n", numbers[1]);

    element = NULL;
    free(numbers);
    numbers = NULL;
    return 0;
}
