@lang en;
#include<lib.eh>

function main(integer argumentC, string argumentV[]) {
    define integer age = 19;
    define string name = "Ansfidine";

    define Pointer<integer> ptr = PointerAddress(age);

    PointerValue(ptr) = 20;

    write name;
    write age;

    return 0;
}
