@lang en;
#include<file.eh>
#include<string.eh>

function main() {
    define DynamicString content = StringCreate();
    if (not read("data.txt", PointerAddress(content))) {
        display "Reading failed.";
        StringFree(PointerAddress(content));
        return 1;
    }
    display content;
    display StringLength(content);
    StringFree(PointerAddress(content));
    return 0;
}
