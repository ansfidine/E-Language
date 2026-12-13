#include <stdbool.h>
#include <stdio.h>

#if defined(_WIN32)
#include <windows.h>
static bool exists(const wchar_t *path) {
    return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES;
}
#else
#include <sys/stat.h>
static bool exists(const char *path) {
    struct stat metadata;
    return stat(path, &metadata) == 0;
}
#endif

int main(void) {
    FILE *file = fopen("queries.txt", "wb");
    if (file == NULL) return 1;
    if (fwrite("query", 1, 5, file) != 5 || fclose(file) != 0) return 1;
#if defined(_WIN32)
    if (!exists(L"queries.txt")) return 1;
    if (exists(L"missing-query.txt")) return 1;
    HANDLE handle = CreateFileW(L"queries.txt", GENERIC_READ,
                                FILE_SHARE_READ | FILE_SHARE_WRITE,
                                NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (handle == INVALID_HANDLE_VALUE) return 1;
    LARGE_INTEGER size;
    bool ok = GetFileSizeEx(handle, &size) != 0;
    CloseHandle(handle);
    if (!ok || size.QuadPart != 5) return 1;
#else
    if (!exists("queries.txt")) return 1;
    if (exists("missing-query.txt")) return 1;
    struct stat metadata;
    if (stat("queries.txt", &metadata) != 0 || metadata.st_size != 5) return 1;
#endif
    puts("5");
    return 0;
}
