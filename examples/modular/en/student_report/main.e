@lang en;
#include "report.eh"

function main() {
    define string content = "Student report\n";

    if (not saveReport("students.txt", content)) {
        display "Unable to save report.";
        return 1;
    }

    display "Report saved.";
    return 0;
}
