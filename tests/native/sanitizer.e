@lang en;

function integer add(integer a, integer b) {
    return a + b;
}

function main() {
    define integer near_max = 2147483640;
    define integer seven = 7;
    display add(near_max, seven);

    define integer minimum = -2147483648;
    define integer one = 1;
    display minimum / one;
    display minimum % one;

    define long maximum_long = 9223372036854775807;
    display maximum_long;

    define byte maximum_byte = 255;
    display maximum_byte - 1;

    define double fractional = 19.95;
    display convert<integer>(fractional);

    define integer value = 5;
    define Pointer<integer> pointer = PointerAddress(value);
    PointerValue(pointer) = 9;
    display value;

    display "héllo 😀";
    display 'é';

    return 0;
}
