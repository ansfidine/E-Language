#ifndef TEXT_H
#define TEXT_H
#include <stdbool.h>
#include <stddef.h>
bool text_append(char **data, size_t *length, size_t *capacity,
                 const char *text, size_t text_length, size_t *completed);
#endif
