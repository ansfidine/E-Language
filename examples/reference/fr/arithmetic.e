// FUTURE REFERENCE — not parser-supported.
// Requires arithmetic operators (ADR-015), the ELib Prelude (ADR-017/018),
// type checking (M04.2) and code generation (M05). No import is required.
@lang fr;

fonction principal() {
    definir entier a = 10;
    definir entier b = 5;

    afficher addition(a, b);
    afficher soustraction(a, b);
    afficher multiplication(a, b);
    afficher division(a, b);
    afficher modulo(a, b);

    afficher a + b;
    afficher a - b;
    afficher a * b;
    afficher a / b;
    afficher a % b;

    returner 0;
}
