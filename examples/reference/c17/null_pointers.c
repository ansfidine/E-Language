/* Pedagogical C17 equivalent of examples/{en,fr}/null_pointers.e.
   This is not the compiler's exact generated C. */
#include <stdio.h>
#include <stddef.h>
#include <stdint.h>
#include <stdbool.h>

static int32_t *choose(bool available, int32_t *value) {
    if (available) {
        return value;
    }
    return NULL;
}

static int32_t readValue(int32_t *value) {
    if (value != NULL) {
        return *value;
    }
    return -1;
}

int main(void) {
    int32_t age = 25;
    int32_t *first = &age;
    int32_t *second = first;
    first = NULL;
    if (first == NULL) {
        printf("Null pointer\n");
    }
    printf("%d\n", readValue(second));
    printf("%d\n", readValue(choose(false, second)));
    *second = 30;
    printf("%d\n", age);
    return 0;
}
