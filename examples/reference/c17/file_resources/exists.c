#include <stdbool.h>
#include <stdio.h>

#if defined(_WIN32)
#include <windows.h>
static bool exists(const wchar_t *path) {
    DWORD attributes = GetFileAttributesW(path);
    return attributes != INVALID_FILE_ATTRIBUTES;
}
#else
#include <sys/stat.h>
static bool exists(const char *path) {
    struct stat metadata;
    return stat(path, &metadata) == 0;
}
#endif

int main(void) {
    FILE *file = fopen("exists.txt", "wb");
    if (file == NULL) return 1;
    fclose(file);
#if defined(_WIN32)
    bool present = exists(L"exists.txt");
#else
    bool present = exists("exists.txt");
#endif
    if (!present) return 1;
    puts("exists");
    return 0;
}
