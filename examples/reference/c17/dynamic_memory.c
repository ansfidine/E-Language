/* Pedagogical traditional C17 equivalent of examples/{en,fr}/dynamic_memory.e.
 *
 * This is hand-written documentation, not generated C17. It mirrors the public
 * behaviour: element-count allocation, checked size arithmetic, reallocation
 * that preserves the original block on failure, and explicit release.
 *
 * Build: cc -std=c17 -Wall -Wextra -Werror -pedantic dynamic_memory.c -o dynamic_memory
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

struct Student {
    const char *name;
    int32_t age;
};

int main(void) {
    const size_t element_size = sizeof(int32_t);
    const size_t count = 1u;
    if (count > SIZE_MAX / element_size) {
        fputs("Allocation size overflow\n", stderr);
        return 1;
    }
    int32_t *values = malloc(count * element_size);
    if (values == NULL) {
        puts("Allocation failed");
        return 1;
    }
    values[0] = 25;

    const size_t resized_count = 4u;
    if (resized_count > SIZE_MAX / element_size) {
        fputs("Reallocation size overflow\n", stderr);
        free(values);
        return 1;
    }
    int32_t *resized = realloc(values, resized_count * element_size);
    if (resized == NULL) {
        puts("Reallocation failed; original allocation preserved");
        free(values);
        return 1;
    }
    values = resized;
    printf("%d\n", (int)values[0]);
    free(values);

    struct Student *student = malloc(1u * sizeof(struct Student));
    if (student == NULL) {
        puts("Allocation failed");
        return 1;
    }
    student->age = 21;
    printf("%d\n", (int)student->age);
    free(student);
    return 0;
}
