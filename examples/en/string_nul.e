@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "A\0B")) { return 1; }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
