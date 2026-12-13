@lang en;
#include<string.eh>

function main() {
    define DynamicString a = StringCreate();
    define DynamicString b = StringCreate();
    define DynamicString c = StringCreate();
    if (not StringAppend(PointerAddress(a), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(b), "Bonjour")) { return 2; }
    if (not StringAppend(PointerAddress(c), "Easy C")) { return 3; }
    display StringCompare(a, b);
    display StringCompare(a, c);
    display StringCompare(c, a);
    StringFree(PointerAddress(a));
    StringFree(PointerAddress(b));
    StringFree(PointerAddress(c));
    return 0;
}
