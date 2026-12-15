#include "scalar.h"

int32_t doubler(int32_t value) {
    return value * 2;
}

int64_t add_long(int64_t left, int64_t right) {
    return left + right;
}

float half(float value) {
    return value / 2.0f;
}

_Bool is_positive(int32_t value) {
    return value > 0;
}

void notify(int32_t value) {
    (void)value;
}
