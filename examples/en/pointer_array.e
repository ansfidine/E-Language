@lang en;

function main() {
    define integer first = 10;
    define integer second = 20;

    define Pointer<integer> references[3] = {
        PointerAddress(first),
        PointerAddress(second),
        null
    };

    PointerValue(references[0]) = 100;

    display first;
    display PointerValue(references[1]);

    if (references[2] == null) {
        display "Empty reference";
    }

    return 0;
}
