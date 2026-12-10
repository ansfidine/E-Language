// FUTURE REFERENCE — front-end validated, not executable until M05.
// Arithmetic, the ELib Prelude and type checking are implemented for this
// program; execution requires the native backend (M05). No import is required.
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
