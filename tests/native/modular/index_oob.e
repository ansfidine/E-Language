@lang en;
#include "storage.eh"
#include<memory.eh>

function main() {
    define Pointer<integer> values = create(1);
    if (values == null) { return 1; }
    display values[1];
    return 0;
}
