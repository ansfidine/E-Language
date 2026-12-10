@lang en;
struct Entry { integer id; integer values[2]; }
function main() {
    define Entry entries[2] = {{1, {10, 20}}, {2, {30, 40}}};
    define integer index = 1;
    entries[index].values[0] = entries[0].values[1] + 2;
    display entries[index].values[0];
    define Entry chosen = entries[index];
    define Pointer<Entry> pointer = PointerAddress(chosen);
    display PointerValue(pointer).id;
    return 0;
}
