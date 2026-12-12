@lang fr;
#inclure<memoire.eh>

fonction principal() {
    definir Pointeur<entier> nombres = MemoireAllouer<entier>(5);

    si (nombres == nul) { returner 1; }

    boucle (de 0 a 4) {
        nombres[compter] = compter * 10;
    }

    boucle (de 0 a 4) {
        afficher nombres[compter];
    }

    MemoireLiberer(nombres);
    nombres = nul;

    returner 0;
}
