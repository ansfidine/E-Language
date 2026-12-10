// REFERENCE ONLY — NOT COMPILED OR IMPORTED YET.
// ELib Prelude, integer-only reference implementation (ADR-017/018).
// The English public names (subtraction, …) resolve to the same canonical
// symbols through export metadata; one implementation is shared.
// Requires arithmetic operators, type checking and bootstrap support.
@lang fr;

fonction entier addition(entier a, entier b) {
    returner a + b;
}

fonction entier soustraction(entier a, entier b) {
    returner a - b;
}

fonction entier multiplication(entier a, entier b) {
    returner a * b;
}

fonction entier division(entier a, entier b) {
    returner a / b;
}

fonction entier modulo(entier a, entier b) {
    returner a % b;
}
