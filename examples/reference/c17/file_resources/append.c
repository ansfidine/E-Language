#include <stdbool.h>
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
    FILE *file = fopen("append.txt", "wb");
    if (file == NULL) return 1;
    if (!write_all(file, first, sizeof(first) - 1) || fclose(file) != 0) return 1;
    file = fopen("append.txt", "ab");
    if (file == NULL) return 1;
    if (!write_all(file, second, sizeof(second) - 1) || fclose(file) != 0) return 1;
    file = fopen("append.txt", "rb");
    if (file == NULL) return 1;
    if (fseek(file, 0, SEEK_END) != 0) { fclose(file); return 1; }
    long size = ftell(file);
    fclose(file);
    if (size != 14) return 1;
    printf("%ld\n", size);
    return 0;
}
