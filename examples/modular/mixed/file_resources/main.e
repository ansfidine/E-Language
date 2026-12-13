@lang en;
#include "rapport.eh"
#include<file.eh>

function main() {
    define File file = FileInit();
    define long bytes = 0;
    define long total = 0;

    if (FileOpen(PointerAddress(file), "resources.txt", WriteMode) != FileSuccess) { return 1; }
    if (ecrireRapport(PointerAddress(file), "Bonjour", PointerAddress(bytes)) != FileSuccess) { return 2; }
    total = total + bytes;
    if (ecrireRapport(PointerAddress(file), " Easy C", PointerAddress(bytes)) != FileSuccess) { return 3; }
    total = total + bytes;
    if (FileClose(PointerAddress(file)) != FileSuccess) { return 4; }
    display total;
    return 0;
}
