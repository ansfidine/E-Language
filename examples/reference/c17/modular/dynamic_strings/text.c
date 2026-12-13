#include "text.h"
#include <stdlib.h>
#include <string.h>

bool text_append(char **data, size_t *length, size_t *capacity,
                 const char *text, size_t text_length, size_t *completed) {
    if (completed != NULL) *completed = 0;
    if (*length > (size_t)-1 - text_length) return false;
    size_t required = *length + text_length;
    if (required > *capacity) {
        size_t next = *capacity == 0 ? required : *capacity * 2;
        if (next < required) next = required;
        if (next < required) return false;
        char *resized = realloc(*data, next + 1);
        if (resized == NULL) return false;
        *data = resized;
        *capacity = next;
    }
    memcpy(*data + *length, text, text_length);
    *length = required;
    (*data)[*length] = '\0';
    if (completed != NULL) *completed = text_length;
    return true;
}
