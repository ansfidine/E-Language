@lang en;
struct Point { integer x; integer y; }
function integer[3] values(integer input[3]) {
    define Point point = Point { y: 2, x: 1 };
    define integer result[3] = {input[0], point.x, point.y};
    return result;
}
