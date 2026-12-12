@lang fr;
#inclure<memoire.eh>

fonction principal() {
    definir Pointeur<entier> source =
        MemoireAllouer<entier>(5);

    si (source == nul) {
        returner 1;
    }

    definir Pointeur<entier> destination =
        MemoireAllouer<entier>(5);

    si (destination == nul) {
        MemoireLiberer(source);
        returner 1;
    }

    MemoireRemplir(source, 0, 5, 10);
    MemoireRemplir(destination, 0, 5, 0);

    source[2] = 50;

    MemoireCopier(destination, 0, source, 0, 5);

    MemoireDeplacer(
        destination, 1,
        destination, 0,
        4
    );

    MemoireRemplir(destination, 0, 1, 99);

    afficher MemoireTaille(destination);

    boucle (de 0 a 4) {
        afficher destination[compter];
    }

    MemoireCopier(destination, 5, source, 5, 0);

    MemoireLiberer(destination);
    MemoireLiberer(source);

    destination = nul;
    source = nul;

    MemoireLiberer(source);

    returner 0;
}
