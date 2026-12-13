#include "report.h"
#include <stdio.h>

int main(void) {
    size_t completed = 0;
    if (!write_report("resources.txt", "Bonjour", " Easy C", 7, 7, &completed)) {
        return 1;
    }
    if (completed != 14) return 1;
    printf("%zu\n", completed);
    return 0;
}
