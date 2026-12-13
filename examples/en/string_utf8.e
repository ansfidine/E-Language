@lang en;
#include<string.eh>

function main() {
    define DynamicString bonjour = StringCreate();
    define DynamicString cafe = StringCreate();
    define DynamicString chinese = StringCreate();
    define DynamicString arabic = StringCreate();
    define DynamicString emoji = StringCreate();
    if (not StringAppend(PointerAddress(bonjour), "Bonjour")) { return 1; }
    if (not StringAppend(PointerAddress(cafe), "café")) { return 2; }
    if (not StringAppend(PointerAddress(chinese), "中文")) { return 3; }
    if (not StringAppend(PointerAddress(arabic), "مرحبا")) { return 4; }
    if (not StringAppend(PointerAddress(emoji), "😀")) { return 5; }
    display StringLength(bonjour);
    display StringLength(cafe);
    display StringLength(chinese);
    display StringLength(arabic);
    display StringLength(emoji);
    StringFree(PointerAddress(bonjour));
    StringFree(PointerAddress(cafe));
    StringFree(PointerAddress(chinese));
    StringFree(PointerAddress(arabic));
    StringFree(PointerAddress(emoji));
    return 0;
}
