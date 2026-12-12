#ifndef ARRAY_OPS_H
#define ARRAY_OPS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct {
    int32_t *data;
    size_t length;
    size_t capacity;
} DynamicArray;

bool array_append(DynamicArray *array, int32_t value);
bool array_resize(DynamicArray *array, size_t length, int32_t fill);
int32_t array_sum(const DynamicArray *array);
void array_free(DynamicArray *array);

#endif
