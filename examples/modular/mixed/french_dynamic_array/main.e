@lang en;
#include "operations.eh"
#include<collection.eh>

function main() {
    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);
    define Pointer<DynamicArray<integer>> reference = PointerAddress(numbers);

    if (not ajouterValeur(reference, 10)) { ArrayFree(reference); return 1; }
    if (not ajouterValeur(reference, 20)) { ArrayFree(reference); return 2; }
    display ArrayLength(numbers);
    display sommeValeurs(reference);

    ArrayFree(reference);
    return 0;
}
