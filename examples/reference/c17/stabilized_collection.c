#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <inttypes.h>

typedef struct {
    int32_t *data;
    size_t length;
    size_t capacity;
} IntegerArray;

static bool array_reserve(IntegerArray *array, size_t required) {
    if (required <= array->capacity) {
        return true;
    }
    const size_t maximum = SIZE_MAX / sizeof(*array->data);
    if (required > maximum) {
        return false;
    }
    size_t capacity = array->capacity == 0 ? 1 : array->capacity;
    while (capacity < required) {
        if (capacity > maximum / 2) {
            capacity = required;
            break;
        }
        capacity *= 2;
    }
    int32_t *data = realloc(array->data, capacity * sizeof(*array->data));
    if (data == NULL) {
        return false;
    }
    array->data = data;
    array->capacity = capacity;
    return true;
}

static bool array_append(IntegerArray *array, int32_t value) {
    if (array->length == SIZE_MAX) {
        return false;
    }
    if (!array_reserve(array, array->length + 1)) {
        return false;
    }
    array->data[array->length] = value;
    array->length++;
    return true;
}

static bool array_resize(IntegerArray *array, size_t length, int32_t fill) {
    if (!array_reserve(array, length)) {
        return false;
    }
    for (size_t i = array->length; i < length; i++) {
        array->data[i] = fill;
    }
    array->length = length;
    return true;
}

static void array_free(IntegerArray *array) {
    free(array->data);
    array->data = NULL;
    array->length = 0;
    array->capacity = 0;
}

int main(void) {
    IntegerArray numbers = {0};

    for (int32_t i = 1; i <= 5; i++) {
        if (!array_append(&numbers, i * 10)) {
            array_free(&numbers);
            return 1;
        }
    }

    puts("Initial length:");
    printf("%zu\n", numbers.length);

    if (!array_resize(&numbers, 8, 100)) {
        array_free(&numbers);
        return 1;
    }

    numbers.data[2] = 35;

    int64_t sum = 0;
    for (size_t i = 0; i < numbers.length; i++) {
        printf("%" PRId32 "\n", numbers.data[i]);
        sum += numbers.data[i];
    }

    puts("Sum:");
    printf("%" PRId64 "\n", sum);

    array_free(&numbers);
    array_free(&numbers);

    puts("Final length:");
    printf("%zu\n", numbers.length);
    return 0;
}
