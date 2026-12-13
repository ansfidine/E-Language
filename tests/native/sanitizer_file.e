@lang en;
#include<file.eh>

function main() {
    if (not write("sanitizer-output.txt", "sanitize\n")) {
        display "write failed";
        return 1;
    }
    display "file ok";
    return 0;
}
