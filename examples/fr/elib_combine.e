@lang fr;
#inclure<memoire.eh>
#inclure<collection.eh>
#inclure<texte.eh>
#inclure<fichier.eh>

fonction principal() {
    definir Pointeur<entier> valeurs = MemoireAllouer<entier>(2);
    si (valeurs == nul) { returner 1; }
    MemoireRemplir(valeurs, 0, 2, 7);
    definir TableauDynamique<entier> liste = TableauCreer<entier>(0);
    si (non TableauAjouter(PointeurAdresse(liste), 3)) {
        MemoireLiberer(valeurs);
        returner 2;
    }
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour")) {
        TableauLiberer(PointeurAdresse(liste));
        MemoireLiberer(valeurs);
        returner 3;
    }
    si (non TexteAjouter(PointeurAdresse(message), " Easy C")) {
        TexteLiberer(PointeurAdresse(message));
        TableauLiberer(PointeurAdresse(liste));
        MemoireLiberer(valeurs);
        returner 4;
    }
    si (non ecrire("combine.txt", "immutable")) {
        TexteLiberer(PointeurAdresse(message));
        TableauLiberer(PointeurAdresse(liste));
        MemoireLiberer(valeurs);
        returner 5;
    }
    afficher message;
    afficher TexteLongueur(message);
    afficher liste[0];
    afficher MemoireTaille(valeurs);
    TexteLiberer(PointeurAdresse(message));
    TableauLiberer(PointeurAdresse(liste));
    MemoireLiberer(valeurs);
    returner 0;
}
