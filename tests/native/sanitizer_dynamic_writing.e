@lang en;
#include<file.eh>
#include<string.eh>

function main() {
    define DynamicString report = StringCreate();
    if (not StringAppend(PointerAddress(report), "café\0ok")) {
        return 1;
    }
    if (not write("sanitizer-dynamic.txt", report)) {
        return 2;
    }
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "sanitizer-dynamic-advanced.txt", WriteMode) != FileSuccess) {
        return 3;
    }
    if (FileWrite(PointerAddress(file), report, PointerAddress(bytes)) != FileSuccess) {
        return 4;
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) {
        return 5;
    }
    display StringLength(report);
    StringFree(PointerAddress(report));
    return 0;
}
