@lang fr;
#inclure "array_ops.eh"
#inclure<collection.eh>

fonction principal() {
    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);
    definir Pointeur<TableauDynamique<entier>> reference = PointeurAdresse(nombres);

    si (non appendValue(reference, 10)) { TableauLiberer(reference); returner 1; }
    si (non appendValue(reference, 20)) { TableauLiberer(reference); returner 2; }
    afficher TableauTaille(nombres);
    afficher sumValues(reference);

    TableauLiberer(reference);
    returner 0;
}
