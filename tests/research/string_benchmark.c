#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int append_char(char **data, size_t *length, size_t *capacity, char value) {
    if (*length == *capacity) {
        size_t next = *capacity == 0 ? 16 : *capacity * 2;
        if (next <= *capacity) return 0;
        char *resized = realloc(*data, next + 1);
        if (resized == NULL) return 0;
        *data = resized;
        *capacity = next;
    }
    (*data)[(*length)++] = value;
    (*data)[*length] = '\0';
    return 1;
}

static int compare_bytes(const char *left, size_t left_length,
                         const char *right, size_t right_length) {
    size_t common = left_length < right_length ? left_length : right_length;
    for (size_t index = 0; index < common; index++) {
        unsigned char lhs = (unsigned char)left[index];
        unsigned char rhs = (unsigned char)right[index];
        if (lhs < rhs) return -1;
        if (lhs > rhs) return 1;
    }
    if (left_length < right_length) return -1;
    if (left_length > right_length) return 1;
    return 0;
}

int main(void) {
    char *value = NULL;
    size_t length = 0;
    size_t capacity = 0;
    for (int index = 0; index < 100000; index++) {
        if (!append_char(&value, &length, &capacity, 'x')) return 1;
    }
    if (length != 100000) return 1;
    int64_t total = 0;
    for (int index = 0; index < 10000; index++) {
        total += compare_bytes("Bonjour", 7, "Bonjourx", 8);
    }
    printf("%zu\n%lld\n", length, (long long)total);
    free(value);
    return 0;
}
