@lang en;
#include<input.eh>
#include<string.eh>

function main() {
    define DynamicString line = StringCreate();
    if (not input(PointerAddress(line))) {
        display "input failed";
        return 1;
    }
    display line;
    display StringLength(line);
    if (not input(PointerAddress(line))) {
        display "second failed";
        return 2;
    }
    display line;
    display StringLength(line);
    StringFree(PointerAddress(line));
    return 0;
}
