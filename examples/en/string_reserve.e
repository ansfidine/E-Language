@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringReserve(PointerAddress(message), 100)) { return 1; }
    if (not StringAppend(PointerAddress(message), "Bonjour")) { return 2; }
    display StringLength(message);
    StringClear(PointerAddress(message));
    display StringLength(message);
    if (StringCapacity(message) < 100) { return 3; }
    if (not StringAppend(PointerAddress(message), "Easy C")) { return 4; }
    display message;
    StringFree(PointerAddress(message));
    return 0;
}
