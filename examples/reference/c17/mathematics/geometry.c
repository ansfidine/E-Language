#include <stdio.h>
#include <math.h>

int main(void) {
    float side = 3.0f;
    printf("%g\n", (double)sqrtf(side * side + 4.0f * 4.0f));
    return 0;
}
