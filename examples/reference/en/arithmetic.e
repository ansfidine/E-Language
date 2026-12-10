// FUTURE REFERENCE — not parser-supported.
// Arithmetic expressions and named mathematical functions are planned for a
// later milestone (ADR-017). Do not use this file as a current fixture.
@lang en;
#include<lib.eh>

function main() {
    define integer age = 19;
    define integer result = addition(age, 10);

    display result;
    display division(10, 5);
    display 10 / 5;

    return 0;
}
