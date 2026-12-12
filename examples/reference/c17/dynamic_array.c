#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <inttypes.h>

typedef struct {
    int32_t *data;
    size_t length;
    size_t capacity;
} DynamicArray;

static bool array_append(DynamicArray *array, int32_t value) {
    if (array->length == array->capacity) {
        if (array->capacity > SIZE_MAX / 2) {
            return false;
        }

        size_t capacity = array->capacity == 0
            ? 1
            : array->capacity * 2;

        if (capacity > SIZE_MAX / sizeof(int32_t)) {
            return false;
        }

        int32_t *data = realloc(
            array->data,
            capacity * sizeof(int32_t)
        );

        if (data == NULL) {
            return false;
        }

        array->data = data;
        array->capacity = capacity;
    }

    array->data[array->length] = value;
    array->length++;

    return true;
}

static void array_free(DynamicArray *array) {
    free(array->data);
    array->data = NULL;
    array->length = 0;
    array->capacity = 0;
}

int main(void) {
    DynamicArray numbers = {0};

    if (!array_append(&numbers, 10) ||
        !array_append(&numbers, 20) ||
        !array_append(&numbers, 30)) {
        array_free(&numbers);
        return 1;
    }

    for (size_t i = 0; i < numbers.length; i++) {
        printf("%" PRId32 "\n", numbers.data[i]);
    }

    array_free(&numbers);
    return 0;
}
