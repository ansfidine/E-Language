#include <stdio.h>
#include <stdlib.h>

int main(void) {
    FILE *file = fopen("data.txt", "rb");
    if (file == NULL) return 1;
    char *content = NULL;
    size_t length = 0;
    unsigned char chunk[4096];
    for (;;) {
        size_t count = fread(chunk, 1, sizeof(chunk), file);
        if (count > 0) {
            char *resized = realloc(content, length + count);
            if (resized == NULL) {
                free(content);
                fclose(file);
                return 1;
            }
            content = resized;
            for (size_t index = 0; index < count; index++) {
                content[length + index] = (char)chunk[index];
            }
            length += count;
        }
        if (ferror(file)) {
            free(content);
            fclose(file);
            return 1;
        }
        if (feof(file)) break;
        if (count == 0) {
            free(content);
            fclose(file);
            return 1;
        }
    }
    if (fclose(file) != 0) {
        free(content);
        return 1;
    }
    fwrite(content, 1, length, stdout);
    putchar('\n');
    printf("%zu\n", length);
    free(content);
    return 0;
}
