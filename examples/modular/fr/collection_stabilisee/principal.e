@lang fr;
#inclure<collection.eh>
#inclure "statistiques.eh"

fonction principal() {
    definir TableauDynamique<entier> nombres =
        TableauCreer<entier>(0);

    si (non TableauRedimensionner(
        PointeurAdresse(nombres), 5, 20
    )) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }

    afficher calculerSomme(PointeurAdresse(nombres));

    TableauLiberer(PointeurAdresse(nombres));

    returner 0;
}
