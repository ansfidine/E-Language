@lang en;

function main() {
    define integer value = 10;

    define Pointer<integer> original[2] = {
        PointerAddress(value), null
    };

    define Pointer<integer> copy[2] = original;

    PointerValue(copy[0]) = 99;

    display PointerValue(original[0]);

    copy[0] = null;

    display value;

    return 0;
}
