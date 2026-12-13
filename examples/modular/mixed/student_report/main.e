@lang en;
#include "rapport.eh"

function main() {
    define string content = "Student report\n";
    if (not enregistrerRapport("students.txt", content)) {
        display "Unable to save report.";
        return 1;
    }
    display "Report saved.";
    return 0;
}
