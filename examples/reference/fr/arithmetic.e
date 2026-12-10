// FUTURE REFERENCE — front-end validated, not executable until M05.
// Arithmetic, the ELib Prelude and type checking are implemented for this
// program; execution requires the native backend (M05). No import is required.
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
