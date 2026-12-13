#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>

static bool write_text(const char *path, const char *content, size_t length) {
    FILE *file = fopen(path, "wb");
    if (file == NULL) {
        return false;
    }
    size_t completed = 0;
    bool success = true;
    while (completed < length) {
        size_t written = fwrite(content + completed, 1, length - completed, file);
        completed += written;
        if (written == 0 || ferror(file)) {
            success = false;
            break;
        }
    }
    if (fclose(file) != 0) {
        success = false;
    }
    return success;
}

int main(void) {
    static const char content[] = "Hello, World!\n";
    if (!write_text("report.txt", content, sizeof(content) - 1)) {
        puts("Unable to write the file.");
        return 1;
    }
    puts("File saved.");
    return 0;
}
