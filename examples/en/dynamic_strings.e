@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(message), " Easy C")) { return 2; }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
