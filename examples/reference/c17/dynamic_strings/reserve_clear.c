#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    size_t capacity = 100;
    size_t length = 0;
    char *message = malloc(capacity + 1);
    if (message == NULL) return 1;
    memcpy(message, "Bonjour", 7);
    length = 7;
    message[length] = '\0';
    printf("%zu\n", length);
    length = 0;
    message[0] = '\0';
    printf("%zu\n", length);
    memcpy(message, "Easy C", 6);
    length = 6;
    message[length] = '\0';
    puts(message);
    free(message);
    return 0;
}
