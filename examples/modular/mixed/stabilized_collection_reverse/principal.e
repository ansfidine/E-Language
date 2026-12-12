@lang fr;
#inclure<collection.eh>
#inclure "statistics.eh"

fonction principal() {
    definir TableauDynamique<entier> nombres =
        TableauCreer<entier>(0);

    si (non TableauRedimensionner(
        PointeurAdresse(nombres), 5, 20
    )) {
        TableauLiberer(PointeurAdresse(nombres));
        returner 1;
    }

    afficher calculateSum(PointeurAdresse(nombres));

    TableauLiberer(PointeurAdresse(nombres));

    returner 0;
}
