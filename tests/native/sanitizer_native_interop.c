#include <stdint.h>

static int32_t counter = 0;

int32_t sanitizer_double(int32_t value) {
    return value * 2;
}

void sanitizer_bump(void) {
    counter++;
}

int32_t sanitizer_total(void) {
    return counter;
}
