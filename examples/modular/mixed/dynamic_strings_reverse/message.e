@lang en;
#include "message.eh"
#include<string.eh>

function integer buildMessage(
    Pointer<DynamicString> message
) {
    if (not StringAppend(message, "Bonjour")) {
        return 0;
    }
    if (not StringAppend(message, " Easy C")) {
        return 0;
    }
    return 14;
}
