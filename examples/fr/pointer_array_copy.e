@lang fr;

fonction principal() {
    definir entier valeur = 10;

    definir Pointeur<entier> original[2] = {
        PointeurAdresse(valeur), nul
    };

    definir Pointeur<entier> copie[2] = original;

    PointeurValeur(copie[0]) = 99;

    afficher PointeurValeur(original[0]);

    copie[0] = nul;

    afficher valeur;

    returner 0;
}
