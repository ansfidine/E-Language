/* Internal benchmark harness for the elib.memory hash registry.
 *
 * Compile against generated program.c with EC_MEMORY_TEST_FAULTS=1. This is
 * not part of the public E Language runtime API and is not emitted for ordinary
 * programs. See scripts/memory_registry_benchmark.sh.
 */
#define main ec_program_main
#include "program.c"
#undef main

#include <stdint.h>
#include <stdio.h>
#include <time.h>

static double now_seconds(void) {
    return (double)clock() / (double)CLOCKS_PER_SEC;
}

int main(void) {
    enum { SYNTHETIC = 200000, REAL = 20000 };
    static void *live[REAL];
    size_t checksum = 0;

    double start = now_seconds();
    for (size_t index = 0; index < SYNTHETIC; index++) {
        void *base = (void *)(uintptr_t)(UINT64_C(0x100000000) + index * 16u);
        if (!ec_memory_test_insert(base, UINT64_C(100), "synthetic")) {
            fprintf(stderr, "synthetic insert failed at %zu\n", index);
            return 1;
        }
    }
    for (size_t index = 0; index < SYNTHETIC; index++) {
        void *base = (void *)(uintptr_t)(UINT64_C(0x100000000) + index * 16u);
        if (!ec_memory_test_lookup(base)) {
            fprintf(stderr, "synthetic lookup failed at %zu\n", index);
            return 1;
        }
        checksum += (size_t)ec_memory_test_hash(base);
    }
    for (size_t index = 0; index < SYNTHETIC; index++) {
        void *base = (void *)(uintptr_t)(UINT64_C(0x100000000) + index * 16u);
        if (!ec_memory_test_remove(base)) {
            fprintf(stderr, "synthetic remove failed at %zu\n", index);
            return 1;
        }
    }
    if (ec_memory_test_length() != 0) {
        fprintf(stderr, "synthetic registry not empty\n");
        return 1;
    }
    double synthetic = now_seconds() - start;

    start = now_seconds();
    for (size_t index = 0; index < REAL; index++) {
        live[index] = ec_memory_allocate(1, 4, 4, UINT64_C(200), "integer",
                                         "benchmark", 1);
        if (live[index] == NULL) {
            fprintf(stderr, "allocation failed at %zu\n", index);
            return 1;
        }
    }
    for (size_t index = 0; index < REAL; index++) {
        if (!ec_memory_test_lookup(live[index])) {
            fprintf(stderr, "allocation lookup failed at %zu\n", index);
            return 1;
        }
        checksum += (size_t)ec_memory_test_hash(live[index]);
    }
    for (size_t index = 0; index < REAL; index++) {
        ec_memory_free(live[index], UINT64_C(200), "benchmark", 1);
    }
    if (ec_memory_test_length() != 0) {
        fprintf(stderr, "real registry not empty\n");
        return 1;
    }
    double real = now_seconds() - start;

    printf("synthetic count=%d operations=%d seconds=%.6f ops_per_second=%.0f\n",
           SYNTHETIC, SYNTHETIC * 3, synthetic,
           (double)(SYNTHETIC * 3) / synthetic);
    printf("real count=%d operations=%d seconds=%.6f ops_per_second=%.0f\n",
           REAL, REAL * 3, real, (double)(REAL * 3) / real);
    printf("checksum=%zu\n", checksum);
    return 0;
}
