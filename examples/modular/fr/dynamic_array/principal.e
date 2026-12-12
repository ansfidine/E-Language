@lang fr;
#inclure "operations.eh"
#inclure<collection.eh>

fonction principal() {
    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);
    definir Pointeur<TableauDynamique<entier>> reference = PointeurAdresse(nombres);

    si (non ajouterValeur(reference, 10)) { TableauLiberer(reference); returner 1; }
    si (non ajouterValeur(reference, 20)) { TableauLiberer(reference); returner 2; }
    si (non ajouterValeur(reference, 30)) { TableauLiberer(reference); returner 3; }

    afficher TableauTaille(nombres);
    afficher TableauCapacite(nombres);
    afficher sommeValeurs(reference);

    si (non redimensionnerValeurs(reference, 5, 7)) { TableauLiberer(reference); returner 4; }
    afficher TableauTaille(nombres);
    afficher nombres[4];
    afficher sommeValeurs(reference);

    TableauLiberer(reference);
    returner 0;
}
