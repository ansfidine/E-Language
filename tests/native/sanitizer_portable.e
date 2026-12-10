@lang en;

function main() {
    define integer near = 46340;
    display near * near;

    define integer negative = -46340;
    display negative * near;

    define integer minimum = -2147483648;
    define integer one = 1;
    display minimum / one;
    display minimum % one;

    define long high = 3037000499;
    display high * high;
    return 0;
}
