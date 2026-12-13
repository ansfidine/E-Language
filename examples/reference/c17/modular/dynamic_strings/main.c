#include "text.h"
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    char *message = NULL;
    size_t length = 0;
    size_t capacity = 0;
    size_t completed = 0;
    if (!text_append(&message, &length, &capacity, "Bonjour", 7, &completed)) return 1;
    if (!text_append(&message, &length, &capacity, " Easy C", 7, &completed)) {
        free(message);
        return 1;
    }
    puts(message);
    printf("%zu\n", length);
    free(message);
    return 0;
}
