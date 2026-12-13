@lang en;
#include<file.eh>
#include<string.eh>

function main() {
    define DynamicString content = StringCreate();
    if (not read("sanitizer-read.txt", PointerAddress(content))) {
        display "read failed";
        return 1;
    }
    display content;
    display StringLength(content);
    StringFree(PointerAddress(content));
    return 0;
}
