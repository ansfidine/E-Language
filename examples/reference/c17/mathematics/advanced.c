#include <stdio.h>
#include <math.h>

typedef enum {
    MATH_SUCCESS,
    MATH_DOMAIN_ERROR,
    MATH_OVERFLOW,
    MATH_POLE_ERROR,
    MATH_INVALID
} MathStatus;

static MathStatus try_sqrt(float value, float *out) {
    if (out == NULL || !isfinite(value)) return MATH_INVALID;
    if (value < 0.0f) return MATH_DOMAIN_ERROR;
    *out = sqrtf(value);
    return MATH_SUCCESS;
}

int main(void) {
    float result = 99.0f;
    MathStatus status = try_sqrt(-4.0f, &result);
    printf("%s\n", status == MATH_DOMAIN_ERROR ? "true" : "false");
    printf("%g\n", (double)result);
    status = try_sqrt(81.0f, &result);
    printf("%g\n", (double)result);
    printf("%s\n", status == MATH_DOMAIN_ERROR ? "false" : "true");
    return 0;
}
