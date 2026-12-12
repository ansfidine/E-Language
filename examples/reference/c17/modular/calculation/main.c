#include <inttypes.h>
#include <stdio.h>

#include "calculation.h"

int main(void) {
    printf("%" PRId32 "\n", square(5));
    printf("%" PRId32 "\n", cube(3));
    return 0;
}
