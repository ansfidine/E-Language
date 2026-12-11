@lang en;

function Pointer<integer> choose(boolean available, Pointer<integer> value) {
    if (available) {
        return value;
    }
    return null;
}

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
    first = null;
    if (first == null) {
        display "Null pointer";
    }
    display readValue(second);
    display readValue(choose(false, second));
    PointerValue(second) = 30;
    display age;
    return 0;
}
