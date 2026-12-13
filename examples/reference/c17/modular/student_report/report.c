#include "report.h"
#include <stdio.h>
bool save_report(const char *path, const char *content, size_t length) {
    FILE *file = fopen(path, "wb");
    if (file == NULL) return false;
    size_t written = fwrite(content, 1, length, file);
    bool success = written == length && !ferror(file);
    if (fclose(file) != 0) success = false;
    return success;
}
