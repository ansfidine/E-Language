@lang en;
#include "message.eh"
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (construireMessage(PointerAddress(message)) != 14) {
        StringFree(PointerAddress(message));
        return 1;
    }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
