@lang en;
function Pointer<integer> getNull() { return null; }
function main() {
    define Pointer<integer> value = getNull();
    display PointerValue(value);
    return 0;
}
