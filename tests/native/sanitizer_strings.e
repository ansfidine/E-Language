@lang en;
#include<string.eh>

function main() {
    define DynamicString a = StringCreate();
    define DynamicString b = StringCreate();
    if (not StringAppend(PointerAddress(a), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(a), " Easy C")) { return 2; }
    if (not StringAppend(PointerAddress(b), "Bonjour Easy C")) { return 3; }
    if (StringCompare(a, b) != 0) { return 4; }
    if (not StringReserve(PointerAddress(a), 100)) { return 5; }
    StringClear(PointerAddress(a));
    if (not StringAppend(PointerAddress(a), "A\0B")) { return 6; }
    display a;
    display StringLength(a);
    StringFree(PointerAddress(a));
    StringFree(PointerAddress(a));
    if (not StringAppend(PointerAddress(a), "again")) { return 7; }
    display a;
    StringFree(PointerAddress(a));
    StringFree(PointerAddress(b));
    return 0;
}
