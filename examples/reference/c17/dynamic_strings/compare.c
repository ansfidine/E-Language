#include <stdio.h>

static int compare_bytes(const char *left, size_t left_length,
                         const char *right, size_t right_length) {
    size_t common = left_length < right_length ? left_length : right_length;
    for (size_t index = 0; index < common; index++) {
        unsigned char lhs = (unsigned char)left[index];
        unsigned char rhs = (unsigned char)right[index];
        if (lhs < rhs) return -1;
        if (lhs > rhs) return 1;
    }
    if (left_length < right_length) return -1;
    if (left_length > right_length) return 1;
    return 0;
}

int main(void) {
    const char a[] = "Bonjour";
    const char b[] = "Bonjour";
    const char c[] = "Easy C";
    printf("%d\n", compare_bytes(a, 7, b, 7));
    printf("%d\n", compare_bytes(a, 7, c, 6));
    printf("%d\n", compare_bytes(c, 6, a, 7));
    return 0;
}
