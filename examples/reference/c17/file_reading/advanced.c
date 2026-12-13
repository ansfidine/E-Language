#include <stdio.h>

int main(void) {
    FILE *file = fopen("data.txt", "rb");
    if (file == NULL) return 1;
    unsigned char content[4096];
    size_t bytes = fread(content, 1, sizeof(content), file);
    int read_ok = !ferror(file);
    int close_ok = fclose(file) == 0;
    if (!read_ok || !close_ok) return 2;
    fwrite(content, 1, bytes, stdout);
    putchar('\n');
    printf("%zu\n", bytes);
    puts("true");
    return 0;
}
