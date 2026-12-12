#include "storage.h"

#include <stdint.h>
#include <stdlib.h>

int32_t *create(int32_t size) {
    if (size <= 0) {
        return NULL;
    }
    if ((uintmax_t)size > SIZE_MAX / sizeof(int32_t)) {
        return NULL;
    }
    return malloc((size_t)size * sizeof(int32_t));
}

int32_t *resize(int32_t *values, int32_t size) {
    if (size <= 0) {
        free(values);
        return NULL;
    }
    if ((uintmax_t)size > SIZE_MAX / sizeof(int32_t)) {
        return NULL;
    }
    return realloc(values, (size_t)size * sizeof(int32_t));
}
