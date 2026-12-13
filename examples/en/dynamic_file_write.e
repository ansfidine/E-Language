@lang en;
#include<file.eh>
#include<string.eh>

function main() {
    define DynamicString report = StringCreate();
    if (not StringAppend(PointerAddress(report), "café\0ok")) {
        return 1;
    }
    if (not write("dynamic-beginner.txt", report)) {
        StringFree(PointerAddress(report));
        return 2;
    }
    define File file = FileInit();
    define long bytes = 0;
    if (FileOpen(PointerAddress(file), "dynamic-advanced.txt", WriteMode) != FileSuccess) {
        StringFree(PointerAddress(report));
        return 3;
    }
    if (FileWrite(PointerAddress(file), report, PointerAddress(bytes)) != FileSuccess) {
        StringFree(PointerAddress(report));
        return 4;
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) {
        StringFree(PointerAddress(report));
        return 5;
    }
    display StringLength(report);
    StringFree(PointerAddress(report));
    return 0;
}
