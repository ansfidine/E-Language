@lang fr;

fonction entier factorielle(entier nombre) {
    definir entier resultat = 1;

    pour (definir entier i = 2; i <= nombre; i = i + 1) {
        resultat = multiplication(resultat, i);
    }

    returner resultat;
}

fonction principal() {
    afficher factorielle(5);
    returner 0;
}
