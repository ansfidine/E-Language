@lang en;
#include "rapport.eh"
#include<file.eh>
#include<string.eh>

function main() {
    define DynamicString content = StringCreate();
    if (not lireRapport("data.txt", PointerAddress(content))) {
        StringFree(PointerAddress(content));
        return 1;
    }
    display content;
    display StringLength(content);
    StringFree(PointerAddress(content));
    return 0;
}
