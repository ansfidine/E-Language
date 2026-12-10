@lang en;
#include<lib.eh>

function main(integer argumentA, string argumentB[]) {
    define integer age = 19;
    define string name = "Ansfidine";

    define Pointer<integer> ptr = PointerAddress(age);

    PointerValue(ptr) = 20;

    write name;
    write age;

    return 0;
}
