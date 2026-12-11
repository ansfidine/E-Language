@lang fr;

#inclure<memoire.eh>

structure Etudiant {
    texte nom;
    entier age;
}

fonction principal() {
    definir Pointeur<entier> valeurs = MemoireAllouer<entier>(1);
    si (valeurs == nul) {
        afficher "Échec de l'allocation";
        returner 1;
    }
    PointeurValeur(valeurs) = 25;

    definir Pointeur<entier> agrandi = MemoireReallouer<entier>(valeurs, 4);
    si (agrandi == nul) {
        afficher "Échec de la réallocation ; allocation d'origine conservée";
        MemoireLiberer(valeurs);
        returner 1;
    }
    valeurs = agrandi;
    afficher PointeurValeur(valeurs);
    MemoireLiberer(valeurs);
    valeurs = nul;

    definir Pointeur<Etudiant> etudiant = MemoireAllouer<Etudiant>(1);
    si (etudiant == nul) {
        afficher "Échec de l'allocation";
        returner 1;
    }
    PointeurValeur(etudiant).age = 21;
    afficher PointeurValeur(etudiant).age;
    MemoireLiberer(etudiant);
    etudiant = nul;
    returner 0;
}
