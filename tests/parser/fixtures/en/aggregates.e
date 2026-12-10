@lang en;
struct Point { integer x; integer y; }
function main() {
    define integer values[2] = {1, 2};
    define Point point = {values[0], values[1]};
    point.x = point.y;
    display point.x;
    return 0;
}
