#include <stdio.h>

int main(void) {
    static const char content[] = { 'A', 0, 'B' };
    fwrite(content, 1, sizeof(content), stdout);
    fputc('\n', stdout);
    printf("%zu\n", sizeof(content));
    return 0;
}
