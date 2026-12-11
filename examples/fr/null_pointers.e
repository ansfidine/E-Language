@lang fr;

fonction Pointeur<entier> selectionner(booleen disponible, Pointeur<entier> valeur) {
    si (disponible) {
        returner valeur;
    }
    returner nul;
}

fonction entier lireValeur(Pointeur<entier> valeur) {
    si (valeur != nul) {
        returner PointeurValeur(valeur);
    }
    returner -1;
}

fonction principal() {
    definir entier age = 25;
    definir Pointeur<entier> premier = PointeurAdresse(age);
    definir Pointeur<entier> second = premier;
    premier = nul;
    si (premier == nul) {
        afficher "Pointeur vide";
    }
    afficher lireValeur(second);
    afficher lireValeur(selectionner(faux, second));
    PointeurValeur(second) = 30;
    afficher age;
    returner 0;
}
