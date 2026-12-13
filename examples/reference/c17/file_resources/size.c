#include <stdbool.h>
#include <stdio.h>

#if defined(_WIN32)
#include <windows.h>
#else
#include <sys/stat.h>
#endif

int main(void) {
    FILE *file = fopen("size.txt", "wb");
    if (file == NULL) return 1;
    if (fwrite("Bonjour", 1, 7, file) != 7 || fclose(file) != 0) return 1;
#if defined(_WIN32)
    HANDLE handle = CreateFileW(L"size.txt", GENERIC_READ,
                                FILE_SHARE_READ | FILE_SHARE_WRITE,
                                NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (handle == INVALID_HANDLE_VALUE) return 1;
    LARGE_INTEGER value;
    bool ok = GetFileSizeEx(handle, &value) != 0;
    CloseHandle(handle);
    if (!ok || value.QuadPart != 7) return 1;
    printf("%lld\n", (long long)value.QuadPart);
#else
    struct stat metadata;
    if (stat("size.txt", &metadata) != 0 || metadata.st_size != 7) return 1;
    printf("%lld\n", (long long)metadata.st_size);
#endif
    return 0;
}
