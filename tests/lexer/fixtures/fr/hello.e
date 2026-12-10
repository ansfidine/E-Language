@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentC, texte argumentV[]) {
    definir entier age = 19;
    definir texte nom = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    afficher nom;
    afficher age;

    returner 0;
}
