@lang fr;
#inclure<memoire.eh>

fonction principal() {
    definir Pointeur<entier> source = MemoireAllouer<entier>(4);
    si (source == nul) {
        returner 1;
    }

    definir Pointeur<entier> destination = MemoireAllouer<entier>(4);
    si (destination == nul) {
        MemoireLiberer(source);
        returner 1;
    }

    MemoireRemplir(source, 0, 4, 5);
    source[1] = 10;

    MemoireCopier(destination, 0, source, 0, 4);
    MemoireDeplacer(destination, 1, destination, 0, 3);

    afficher MemoireTaille(destination);

    boucle (de 0 a 3) {
        afficher destination[compter];
    }

    MemoireLiberer(destination);
    MemoireLiberer(source);
    returner 0;
}
