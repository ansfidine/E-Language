@lang fr;
#inclure<lib.eh>

fonction principal(entier argumentA, texte argumentB[]) {
    definir entier age = 19;
    definir texte nom = "Ansfidine";

    definir Pointeur<entier> ptr = PointeurAdresse(age);

    PointeurValeur(ptr) = 20;

    ecrire nom;
    ecrire age;

    returner 0;
}
