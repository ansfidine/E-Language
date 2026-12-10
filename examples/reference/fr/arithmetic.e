// FUTURE REFERENCE — not parser-supported.
// Arithmetic expressions and named mathematical functions are planned for a
// later milestone (ADR-017). Do not use this file as a current fixture.
@lang fr;
#inclure<lib.eh>

fonction principal() {
    definir entier age = 19;
    definir entier resultat = addition(age, 10);

    afficher resultat;
    afficher division(10, 5);
    afficher 10 / 5;

    returner 0;
}
