@lang en;
struct Point { integer x; integer y; integer scores[2]; }
function Point make(integer value) {
    return Point { y: value + 1, x: value, scores: {value, value + 1} };
}
function integer[2] pair(integer value) {
    define integer values[2] = {value, value + 1};
    return values;
}
function integer first(integer values[2]) { return values[0]; }
function main() {
    define Point point = make(4);
    define Pointer<integer> field = PointerAddress(point.y);
    PointerValue(field) = 9;
    define integer values[2] = pair(7);
    define integer copy[2] = values;
    copy[0] = 8;
    display point.x;
    display point.y;
    display point.scores[1];
    display first(values);
    display values[0];
    display copy[0];
    return 0;
}
