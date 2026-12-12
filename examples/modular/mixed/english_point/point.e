@lang en;
#include "point.eh"

function Point createPoint(integer x, integer y) {
    return Point { x: x, y: y };
}

function integer sumPoint(Point point) {
    return point.x + point.y;
}
