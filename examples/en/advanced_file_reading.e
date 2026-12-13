@lang en;
#include<file.eh>
#include<string.eh>

function main() {
    define File file = FileInit();
    define DynamicString content = StringCreate();
    define long bytes = 0;
    define boolean end = false;
    if (FileOpen(PointerAddress(file), "data.txt", ReadMode) != FileSuccess) { return 1; }
    while (not end) {
        if (FileRead(PointerAddress(file), PointerAddress(content), 4096, PointerAddress(bytes)) != FileSuccess) {
            if (FileClose(PointerAddress(file)) != FileSuccess) {
                StringFree(PointerAddress(content));
                return 2;
            }
            StringFree(PointerAddress(content));
            return 2;
        }
        if (FileEnd(PointerAddress(file), PointerAddress(end)) != FileSuccess) {
            if (FileClose(PointerAddress(file)) != FileSuccess) {
                StringFree(PointerAddress(content));
                return 3;
            }
            StringFree(PointerAddress(content));
            return 3;
        }
        if (bytes == 0 and not end) { return 4; }
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) {
        StringFree(PointerAddress(content));
        return 5;
    }
    display content;
    display StringLength(content);
    display end;
    StringFree(PointerAddress(content));
    return 0;
}
