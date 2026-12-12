@lang fr;

fonction principal() {
    definir entier premier = 10;
    definir entier deuxieme = 20;

    definir Pointeur<entier> references[3] = {
        PointeurAdresse(premier),
        PointeurAdresse(deuxieme),
        nul
    };

    PointeurValeur(references[0]) = 100;

    afficher premier;
    afficher PointeurValeur(references[1]);

    si (references[2] == nul) {
        afficher "Reference vide";
    }

    returner 0;
}
