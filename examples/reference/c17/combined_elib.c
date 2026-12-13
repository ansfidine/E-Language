#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    int32_t *values = malloc(2 * sizeof(int32_t));
    if (values == NULL) return 1;
    values[0] = 7;
    values[1] = 7;
    int32_t *list = malloc(sizeof(int32_t));
    if (list == NULL) {
        free(values);
        return 1;
    }
    list[0] = 3;
    char *text = malloc(15);
    if (text == NULL) {
        free(list);
        free(values);
        return 1;
    }
    memcpy(text, "Bonjour Easy C", 15);
    FILE *file = fopen("combined.txt", "wb");
    if (file == NULL) {
        free(text);
        free(list);
        free(values);
        return 1;
    }
    int ok = fwrite("immutable", 1, 9, file) == 9;
    if (fclose(file) != 0) ok = 0;
    if (!ok) {
        free(text);
        free(list);
        free(values);
        return 1;
    }
    puts(text);
    printf("%zu\n", strlen(text));
    printf("%" PRId32 "\n", list[0]);
    printf("%zu\n", 2 * sizeof(int32_t));
    free(text);
    free(list);
    free(values);
    return 0;
}
