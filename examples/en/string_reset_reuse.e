@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "Bonjour")) { return 1; }
    display message;
    StringFree(PointerAddress(message));
    StringFree(PointerAddress(message));
    if (not StringAppend(PointerAddress(message), "again")) { return 2; }
    display message;
    StringFree(PointerAddress(message));
    return 0;
}
