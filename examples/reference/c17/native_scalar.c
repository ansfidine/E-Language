#include <inttypes.h>
#include <stdio.h>
#include "../../native/scalar.h"

int main(void) {
    printf("%" PRId32 "\n", doubler(21));
    return 0;
}
