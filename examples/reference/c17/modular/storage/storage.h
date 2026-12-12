#ifndef STORAGE_H
#define STORAGE_H

#include <stdint.h>

int32_t *create(int32_t size);
int32_t *resize(int32_t *values, int32_t size);

#endif
