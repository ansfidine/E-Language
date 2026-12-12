#include "array_ops.h"

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static bool array_reserve(DynamicArray *array, size_t needed) {
    if (needed <= array->capacity) {
        return true;
    }
    size_t capacity = array->capacity == 0 ? 1 : array->capacity;
    while (capacity < needed) {
        if (capacity > SIZE_MAX / 2) {
            return false;
        }
        capacity *= 2;
    }
    if (capacity > SIZE_MAX / sizeof(int32_t)) {
        return false;
    }
    int32_t *data = realloc(array->data, capacity * sizeof(int32_t));
    if (data == NULL) {
        return false;
    }
    array->data = data;
    array->capacity = capacity;
    return true;
}

bool array_append(DynamicArray *array, int32_t value) {
    if (!array_reserve(array, array->length + 1)) {
        return false;
    }
    array->data[array->length] = value;
    array->length++;
    return true;
}

bool array_resize(DynamicArray *array, size_t length, int32_t fill) {
    if (!array_reserve(array, length)) {
        return false;
    }
    for (size_t index = array->length; index < length; index++) {
        array->data[index] = fill;
    }
    array->length = length;
    return true;
}

int32_t array_sum(const DynamicArray *array) {
    int32_t total = 0;
    for (size_t index = 0; index < array->length; index++) {
        total += array->data[index];
    }
    return total;
}

void array_free(DynamicArray *array) {
    free(array->data);
    array->data = NULL;
    array->length = 0;
    array->capacity = 0;
}
