#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    char *message = NULL;
    size_t capacity = 0;
    const char *first = "Bonjour";
    const char *second = "again";
    capacity = strlen(first) + 1;
    message = malloc(capacity);
    if (message == NULL) return 1;
    memcpy(message, first, strlen(first) + 1);
    puts(message);
    free(message);
    message = NULL;
    capacity = 0;
    capacity = strlen(second) + 1;
    message = malloc(capacity);
    if (message == NULL) return 1;
    memcpy(message, second, strlen(second) + 1);
    puts(message);
    free(message);
    return 0;
}
