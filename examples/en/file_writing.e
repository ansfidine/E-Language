@lang en;
#include<file.eh>

function main() {
    define string content = "Hello, World!\n";

    if (not write("report.txt", content)) {
        display "Unable to write the file.";
        return 1;
    }

    display "File saved.";

    return 0;
}
