/* Pedagogical traditional C17 equivalent of examples/{en,fr}/pointer_array.e.
 * Hand-written documentation, not compiler-generated C17. */
#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    int32_t first = 10;
    int32_t second = 20;
    int32_t *references[3] = {&first, &second, NULL};

    *references[0] = 100;

    printf("%" PRId32 "\n", first);
    printf("%" PRId32 "\n", *references[1]);

    if (references[2] == NULL) {
        puts("Empty reference");
    }
    return 0;
}
