#include "report.h"
#include <stdio.h>
int main(void) {
    static const char content[] = "Student report\n";
    if (!save_report("students.txt", content, sizeof(content) - 1)) {
        puts("Unable to save report.");
        return 1;
    }
    puts("Report saved.");
    return 0;
}
