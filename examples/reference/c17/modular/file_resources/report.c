#include "report.h"
#include <stdio.h>

static bool write_all(FILE *file, const char *data, size_t length, size_t *completed) {
    size_t offset = 0;
    while (offset < length) {
        size_t written = fwrite(data + offset, 1, length - offset, file);
        if (written == 0 || ferror(file)) return false;
        offset += written;
        *completed += written;
    }
    return true;
}

bool write_report(const char *path, const char *first, const char *second,
                  size_t first_length, size_t second_length, size_t *completed) {
    *completed = 0;
    FILE *file = fopen(path, "wb");
    if (file == NULL) return false;
    bool success = write_all(file, first, first_length, completed) &&
                   write_all(file, second, second_length, completed);
    if (fclose(file) != 0) success = false;
    return success;
}
