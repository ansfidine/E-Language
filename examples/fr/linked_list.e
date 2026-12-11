@lang fr;
#inclure<memoire.eh>

structure Noeud {
    entier valeur;
    Pointeur<Noeud> lien;
}

fonction Pointeur<Noeud> creerNoeud(entier valeur) {
    definir Pointeur<Noeud> ptr = MemoireAllouer<Noeud>(1);

    si (ptr != nul) {
        PointeurValeur(ptr).valeur = valeur;
        PointeurValeur(ptr).lien = nul;
    }

    returner ptr;
}

fonction vide libererListe(Pointeur<Noeud> tete) {
    definir Pointeur<Noeud> courant = tete;

    tantque (courant != nul) {
        definir Pointeur<Noeud> prochain = PointeurValeur(courant).lien;

        MemoireLiberer(courant);

        courant = prochain;
    }
}

fonction principal() {
    definir Pointeur<Noeud> tete = creerNoeud(10);

    si (tete == nul) { returner 1; }

    definir Pointeur<Noeud> second = creerNoeud(20);

    si (second == nul) {
        libererListe(tete);
        returner 1;
    }

    PointeurValeur(tete).lien = second;

    definir Pointeur<Noeud> dernier = creerNoeud(30);

    si (dernier == nul) {
        libererListe(tete);
        returner 1;
    }

    PointeurValeur(second).lien = dernier;

    definir Pointeur<Noeud> courant = tete;

    tantque (courant != nul) {
        afficher PointeurValeur(courant).valeur;

        courant = PointeurValeur(courant).lien;
    }

    libererListe(tete);

    tete = nul;
    second = nul;
    dernier = nul;

    returner 0;
}
