@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentC, texte argumentV[]) {
    definir entier age = 19;
    definir texte name = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    afficher name;
    afficher age;

    returner 0;
}
