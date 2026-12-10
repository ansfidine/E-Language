// FUTURE REFERENCE — not parser-supported.
// Requires arithmetic operators (ADR-015), the ELib Prelude (ADR-017/018),
// type checking (M04.2) and code generation (M05). No import is required.
@lang en;

function main() {
    define integer a = 10;
    define integer b = 5;

    display addition(a, b);
    display subtraction(a, b);
    display multiplication(a, b);
    display division(a, b);
    display modulo(a, b);

    display a + b;
    display a - b;
    display a * b;
    display a / b;
    display a % b;

    return 0;
}
