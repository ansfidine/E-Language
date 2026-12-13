@lang en;
#include<memory.eh>
#include<collection.eh>
#include<string.eh>
#include<file.eh>

function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(2);
    if (values == null) { return 1; }
    MemoryFill(values, 0, 2, 7);
    define DynamicArray<integer> list = ArrayCreate<integer>(0);
    if (not ArrayAppend(PointerAddress(list), 3)) {
        MemoryFree(values);
        return 2;
    }
    define DynamicString text = StringCreate();
    if (not StringAppend(PointerAddress(text), "Bonjour")) {
        ArrayFree(PointerAddress(list));
        MemoryFree(values);
        return 3;
    }
    if (not StringAppend(PointerAddress(text), " Easy C")) {
        StringFree(PointerAddress(text));
        ArrayFree(PointerAddress(list));
        MemoryFree(values);
        return 4;
    }
    if (not write("combined.txt", "immutable")) {
        StringFree(PointerAddress(text));
        ArrayFree(PointerAddress(list));
        MemoryFree(values);
        return 5;
    }
    display text;
    display StringLength(text);
    display list[0];
    display MemorySize(values);
    StringFree(PointerAddress(text));
    ArrayFree(PointerAddress(list));
    MemoryFree(values);
    return 0;
}
