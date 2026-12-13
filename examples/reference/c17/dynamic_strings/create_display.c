#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    const char *first = "Bonjour";
    const char *second = " Easy C";
    size_t length = strlen(first) + strlen(second);
    char *message = malloc(length + 1);
    if (message == NULL) return 1;
    memcpy(message, first, strlen(first));
    memcpy(message + strlen(first), second, strlen(second));
    message[length] = '\0';
    puts(message);
    printf("%zu\n", length);
    free(message);
    return 0;
}
