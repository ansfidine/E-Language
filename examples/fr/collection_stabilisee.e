@lang fr;
#inclure<collection.eh>

fonction principal() {
    definir TableauDynamique<entier> nombres =
        TableauCreer<entier>(0);

    boucle (de 1 a 5) {
        si (non TableauAjouter(
            PointeurAdresse(nombres),
            compter * 10
        )) {
            TableauLiberer(PointeurAdresse(nombres));
            returner 1;
        }
    }

    afficher "Taille initiale :";
    afficher TableauTaille(nombres);

    si (non TableauRedimensionner(
        PointeurAdresse(nombres), 8, 100
    )) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }

    nombres[2] = 35;

    definir long i = 0;
    definir long somme = 0;

    tantque (i < TableauTaille(nombres)) {
        afficher nombres[i];
        somme = somme + nombres[i];
        i = i + 1;
    }

    afficher "Somme :";
    afficher somme;

    TableauLiberer(PointeurAdresse(nombres));
    TableauLiberer(PointeurAdresse(nombres));

    afficher "Taille finale :";
    afficher TableauTaille(nombres);

    returner 0;
}
