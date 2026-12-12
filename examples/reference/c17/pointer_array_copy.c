/* Pedagogical traditional C17 equivalent of
 * examples/{en,fr}/pointer_array_copy.e.
 * Hand-written documentation, not compiler-generated C17. */
#include <inttypes.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    int32_t *data[2];
} PointerArray2;

int main(void) {
    int32_t value = 10;
    PointerArray2 original = {{&value, NULL}};
    PointerArray2 copy = original;

    *copy.data[0] = 99;
    printf("%" PRId32 "\n", *original.data[0]);

    copy.data[0] = NULL;
    printf("%" PRId32 "\n", value);
    return 0;
}
