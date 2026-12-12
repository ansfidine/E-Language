#include <inttypes.h>
#include <stdio.h>

#include "point.h"

int main(void) {
    Point point = createPoint(10, 20);
    printf("%" PRId32 "\n", sumPoint(point));
    return 0;
}
