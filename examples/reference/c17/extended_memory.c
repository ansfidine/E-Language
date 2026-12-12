#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <inttypes.h>
#include <string.h>

int main(void) {
    const size_t count = 4;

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
        source[i] = 5;
    }

    source[1] = 10;

    memcpy(destination, source, count * sizeof(*source));
    memmove(destination + 1, destination, 3 * sizeof(*destination));

    printf("%zu\n", count * sizeof(*destination));

    for (size_t i = 0; i < count; i++) {
        printf("%" PRId32 "\n", destination[i]);
    }

    free(destination);
    free(source);
    return 0;
}
