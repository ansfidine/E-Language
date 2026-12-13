@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long size = 0;
    define boolean exists = false;

    if (FileOpen(PointerAddress(file), "queries.txt", WriteMode) != FileSuccess) { return 1; }
    if (FileWrite(PointerAddress(file), "query", PointerAddress(bytes)) != FileSuccess) { return 2; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 3; }
    if (FileExists("queries.txt", PointerAddress(exists)) != FileSuccess or not exists) { return 4; }
    if (FileExists("missing-query.txt", PointerAddress(exists)) != FileSuccess or exists) { return 5; }
    if (FileOpen(PointerAddress(file), "queries.txt", ReadMode) != FileSuccess) { return 6; }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess or size != 5) { return 7; }
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 8; }
    display size;
    return 0;
}
