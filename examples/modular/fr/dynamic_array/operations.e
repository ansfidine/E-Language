@lang fr;
#inclure "operations.eh"
#inclure<collection.eh>

fonction entier normaliser(entier valeur) {
    returner valeur;
}

fonction booleen ajouterValeur(Pointeur<TableauDynamique<entier>> valeurs, entier valeur) {
    returner TableauAjouter(valeurs, normaliser(valeur));
}

fonction booleen redimensionnerValeurs(Pointeur<TableauDynamique<entier>> valeurs, long longueur, entier remplissage) {
    returner TableauRedimensionner(valeurs, longueur, normaliser(remplissage));
}

fonction entier sommeValeurs(Pointeur<TableauDynamique<entier>> valeurs) {
    definir entier total = 0;
    definir long i = 0;
    tantque (i < TableauTaille(PointeurValeur(valeurs))) {
        total = total + PointeurValeur(valeurs)[i];
        i = i + 1;
    }
    returner total;
}
