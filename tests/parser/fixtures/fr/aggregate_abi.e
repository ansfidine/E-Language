@lang fr;
structure Point { entier x; entier y; }
fonction entier[3] values(entier input[3]) {
    definir Point point = Point { y: 2, x: 1 };
    definir entier result[3] = {input[0], point.x, point.y};
    returner result;
}
