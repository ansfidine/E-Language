@lang fr;
#inclure<collection.eh>

fonction principal() {
    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);

    si (non TableauAjouter(PointeurAdresse(nombres), 10)) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }
    si (non TableauAjouter(PointeurAdresse(nombres), 20)) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }
    si (non TableauAjouter(PointeurAdresse(nombres), 30)) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }

    definir long i = 0;
    tantque (i < TableauTaille(nombres)) {
        afficher nombres[i];
        i = i + 1;
    }

    TableauLiberer(PointeurAdresse(nombres));
    returner 0;
}
