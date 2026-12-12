@lang fr;
#inclure<memoire.eh>

fonction principal() {
    definir Pointeur<entier> nombres = MemoireAllouer<entier>(3);

    si (nombres == nul) { returner 1; }

    nombres[1] = 25;

    definir Pointeur<entier> element = PointeurAdresse(nombres[1]);

    PointeurValeur(element) = 50;

    afficher nombres[1];

    element = nul;
    MemoireLiberer(nombres);
    nombres = nul;

    returner 0;
}
