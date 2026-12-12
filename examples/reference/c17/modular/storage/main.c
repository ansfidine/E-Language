#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

#include "storage.h"

int main(void) {
    int32_t *values = create(3);
    if (values == NULL) {
        return 1;
    }

    values[0] = 10;
    values[1] = 20;
    values[2] = 30;

    int32_t *grown = resize(values, 4);
    if (grown == NULL) {
        free(values);
        return 1;
    }
    values = grown;
    values[3] = 40;

    for (int32_t i = 0; i < 4; ++i) {
        printf("%" PRId32 "\n", values[i]);
    }

    free(values);
    values = NULL;
    return 0;
}
