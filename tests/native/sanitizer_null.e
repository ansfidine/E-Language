@lang en;
struct Pair { integer x; integer y; }
function integer readValue(Pointer<integer> value) {
    if (value != null) {
        return PointerValue(value);
    }
    return -1;
}
function main() {
    define integer age = 25;
    define Pointer<integer> first = PointerAddress(age);
    define Pointer<integer> second = first;
    display readValue(first);
    display readValue(null);
    first = null;
    if (first == null) { display "empty"; }
    if (second != null) { display PointerValue(second); }
    PointerValue(second) = 30;
    display age;
    define Pair pair = {1, 2};
    define Pointer<Pair> pointer = PointerAddress(pair);
    display PointerValue(pointer).y;
    return 0;
}
