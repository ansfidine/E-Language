@lang fr;

fonction principal() {
    definir entier a = 0;
    definir entier b = 1;

    pour (definir entier i = 0; i < 10; i = i + 1) {
        afficher a;

        definir entier prochain = addition(a, b);
        a = b;
        b = prochain;
    }

    returner 0;
}
