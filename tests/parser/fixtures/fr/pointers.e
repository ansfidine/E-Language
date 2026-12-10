@lang fr;

fonction principal() {
    definir entier number = 100;
    definir Pointeur<entier> p = PointeurAdresse(number);
    definir Pointeur<Pointeur<entier>> pp = p;
    PointeurValeur(p) = 200;
    afficher number;
    returner 0;
}
