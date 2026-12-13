#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

static bool write_all(FILE *file, const char *data, size_t length) {
    size_t offset = 0;
    while (offset < length) {
        size_t written = fwrite(data + offset, 1, length - offset, file);
        if (written == 0 || ferror(file)) return false;
        offset += written;
    }
    return true;
}

int main(void) {
    static const char first[] = "Bonjour";
    static const char second[] = " Easy C";
    FILE *file = fopen("report.txt", "wb");
    if (file == NULL) return 1;
    if (!write_all(file, first, sizeof(first) - 1) ||
        !write_all(file, second, sizeof(second) - 1)) {
        fclose(file);
        return 1;
    }
    if (fclose(file) != 0) return 1;
    printf("%zu\n", (sizeof(first) - 1) + (sizeof(second) - 1));
    return 0;
}
