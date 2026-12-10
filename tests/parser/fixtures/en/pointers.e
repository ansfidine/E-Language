@lang en;

function main() {
    define integer number = 100;
    define Pointer<integer> p = PointerAddress(number);
    define Pointer<Pointer<integer>> pp = p;
    PointerValue(p) = 200;
    display number;
    return 0;
}
