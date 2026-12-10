@lang fr;
structure Point { entier x; entier y; }
fonction principal() {
    definir entier values[2] = {1, 2};
    definir Point point = {values[0], values[1]};
    point.x = point.y;
    afficher point.x;
    returner 0;
}
