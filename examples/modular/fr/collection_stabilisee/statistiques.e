@lang fr;
#inclure "statistiques.eh"

fonction long calculerSomme(
    Pointeur<TableauDynamique<entier>> nombres
) {
    definir long somme = 0;
    definir long i = 0;

    tantque (
        i < TableauTaille(PointeurValeur(nombres))
    ) {
        somme = somme + PointeurValeur(nombres)[i];
        i = i + 1;
    }

    returner somme;
}
