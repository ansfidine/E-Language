@lang fr;
#inclure "stockage.eh"
#inclure<memoire.eh>

fonction principal() {
    definir Pointeur<entier> valeurs = creer(3);

    si (valeurs == nul) {
        returner 1;
    }

    valeurs[0] = 10;
    valeurs[1] = 20;
    valeurs[2] = 30;

    definir Pointeur<entier> agrandies = redimensionner(valeurs, 4);
    si (agrandies == nul) {
        MemoireLiberer(valeurs);
        returner 1;
    }
    valeurs = agrandies;
    valeurs[3] = 40;

    boucle (de 0 a 3) {
        afficher valeurs[compter];
    }

    MemoireLiberer(valeurs);
    valeurs = nul;

    returner 0;
}
