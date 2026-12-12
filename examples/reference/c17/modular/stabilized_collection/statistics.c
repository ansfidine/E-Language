#include "statistics.h"

int64_t calculate_sum(const int32_t *numbers, size_t length) {
    int64_t sum = 0;
    for (size_t i = 0; i < length; i++) {
        sum += numbers[i];
    }
    return sum;
}
