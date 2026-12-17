#define main ec_program_main
#include "program.c"
#undef main
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static ec_string text(const char *value) {
    return ec_make_string(value, strlen(value));
}

static double now_ms(void) {
    return (double)clock() * 1000.0 / (double)CLOCKS_PER_SEC;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    size_t count = (size_t)strtoull(argv[1], NULL, 10);
    if (count == 0) return 2;
    ec_dynamic_string *values = malloc(count * sizeof(ec_dynamic_string));
    if (values == NULL) return 1;
    double start = now_ms();
    for (size_t index = 0; index < count; index++) {
        values[index] = ec_string_create();
        if (!ec_string_append(&values[index], text("value"), "bench", 1)) return 1;
        if (ec_string_length(&values[index], "bench", 1) != 5) return 1;
    }
    double created = now_ms();
    uint64_t state = 1;
    for (size_t iteration = 0; iteration < count * 10; iteration++) {
        state = state * UINT64_C(6364136223846793005) + 1;
        size_t index = (size_t)(state % count);
        if (ec_string_length(&values[index], "bench", 1) != 5) return 1;
    }
    double queried = now_ms();
    double validation_start = now_ms();
    for (size_t index = 0; index < count; index++) {
        if (ec_string_compare(&values[index], &values[(index + 1) % count],
                              "bench", 1) != 0) return 1;
    }
    double validated = now_ms();
    for (size_t index = 0; index < count; index++) {
        ec_string_clear(&values[index], "bench", 1);
    }
    double cleared = now_ms();
    for (size_t index = 0; index < count; index++) {
        ec_string_free(&values[index], "bench", 1);
    }
    double freed = now_ms();
    printf("n=%zu register_append=%.3f lookup10x=%.3f validate=%.3f clear=%.3f remove=%.3f total=%.3f\n",
           count, created - start, queried - created, validated - validation_start,
           cleared - validated, freed - cleared, freed - start);
    free(values);
    return 0;
}
