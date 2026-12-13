@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long size = 0;

    if (FileOpen(PointerAddress(file), "append.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileWrite(PointerAddress(file), "Bonjour", PointerAddress(bytes)) != FileSuccess) { return 2; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    if (FileOpen(PointerAddress(file), "append.txt", AppendMode) != FileSuccess) { return 4; }
    if (FileWrite(PointerAddress(file), " Easy C", PointerAddress(bytes)) != FileSuccess) { return 5; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 6; }
    if (FileOpen(PointerAddress(file), "append.txt", ReadMode) != FileSuccess) { return 7; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess or size != 14) { return 8; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 9; }
    display size;
    return 0;
}
