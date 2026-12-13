@lang en;
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long total = 0;
    define long size = 0;
    define boolean exists = false;

    if (FileOpen(PointerAddress(file), "resources.txt", WriteMode) != FileSuccess) {
        display "Unable to open file.";
        return 1;
    }
    if (FileWrite(PointerAddress(file), "Bonjour", PointerAddress(bytes)) != FileSuccess) {
        display "Unable to write file.";
        return 2;
    }
    total = total + bytes;
    if (FileWrite(PointerAddress(file), " Easy C", PointerAddress(bytes)) != FileSuccess) {
        display "Unable to write file.";
        return 3;
    }
    total = total + bytes;
    if (FileSize(PointerAddress(file), PointerAddress(size)) != FileSuccess or size != total) {
        display "Unable to query file size.";
        return 4;
    }
    if (FileClose(PointerAddress(file)) != FileSuccess) {
        display "Unable to close file.";
        return 5;
    }
    if (FileExists("resources.txt", PointerAddress(exists)) != FileSuccess or not exists) {
        display "Unable to query file existence.";
        return 6;
    }
    display total;
    return 0;
}
