#include <stdio.h>
#include <stdlib.h>
#include <math.h>

int main(void) {
    printf("%d\n", abs(-25));
    printf("%d\n", 10 < 20 ? 10 : 20);
    printf("%d\n", 10 > 20 ? 10 : 20);
    printf("%g\n", (double)powf(2.0f, 3.0f));
    printf("%g\n", (double)sqrtf(81.0f));
    printf("%g\n", (double)roundf(2.5f));
    printf("%g\n", (double)floorf(-2.7f));
    printf("%g\n", (double)ceilf(-2.7f));
    return 0;
}
