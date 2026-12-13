@lang en;
#include<input.eh>
#include<string.eh>

function main() {
    define DynamicString line = StringCreate();
    if (not input(PointerAddress(line))) {
        display "No input.";
        StringFree(PointerAddress(line));
        return 0;
    }
    display line;
    display StringLength(line);
    StringFree(PointerAddress(line));
    return 0;
}
