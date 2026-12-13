@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long size = 0;
    define boolean exists = false;

    if (FileOpen(PointerAddress(file), "sanitizer-resource.txt", WriteMode) != FileSuccess) {
        display "open failed";
        return 1;
    }
    if (FileWrite(PointerAddress(file), "resource", PointerAddress(bytes)) != FileSuccess) {
        display "write failed";
        return 2;
    }
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess) {
        display "size failed";
        return 3;
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) {
        display "close failed";
        return 4;
    }
    if (FileExists("sanitizer-resource.txt", PointerAddress(exists)) != FileSuccess) {
        display "exists failed";
        return 5;
    }
    if (not exists or size != 8) {
        display "verification failed";
        return 6;
    }
    display "resource ok";
    return 0;
}
