@lang en;
#include<math.eh>
function main() {
    define decimal result = 0.0;
    if (MathTrySqrt(-4.0, PointerAddress(result)) != MathDomainError) { return 1; }
    if (result != 0.0) { return 2; }
    if (MathTrySqrt(81.0, PointerAddress(result)) != MathSuccess) { return 3; }
    display result;
    return 0;
}
