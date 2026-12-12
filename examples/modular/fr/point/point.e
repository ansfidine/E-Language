@lang fr;
#inclure "point.eh"

fonction Point creerPoint(entier x, entier y) {
    returner Point { x: x, y: y };
}

fonction entier sommePoint(Point point) {
    returner point.x + point.y;
}
