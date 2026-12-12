@lang en;
#include<memory.eh>
function integer first(Pointer<integer> value) { return value[0]; }
function main() {
    define integer local = 1;
    return first(PointerAddress(local));
}
