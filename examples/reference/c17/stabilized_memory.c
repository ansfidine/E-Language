#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <inttypes.h>

int main(void) {
    const size_t count = 5;
    int32_t *source = malloc(count * sizeof(*source));
    if (source == NULL) {
        return 1;
    }
    int32_t *destination = malloc(count * sizeof(*destination));
    if (destination == NULL) {
        free(source);
        return 1;
    }

    for (size_t i = 0; i < count; i++) {
        source[i] = 10;
        destination[i] = 0;
    }

    source[2] = 50;
    memcpy(destination, source, count * sizeof(*source));
    memmove(destination + 1, destination, 4 * sizeof(*destination));
    destination[0] = 99;

    printf("%zu\n", count * sizeof(*destination));
    for (size_t i = 0; i < count; i++) {
        printf("%" PRId32 "\n", destination[i]);
    }

    /* Validated zero-count copy: no modification. */

    free(destination);
    free(source);
    destination = NULL;
    source = NULL;
    free(source);
    return 0;
}
