@lang en;
#include<math.eh>

function main() {
    define decimal result = 99.0;
    define MathStatus status = MathTrySqrt(-4.0, PointerAddress(result));
    display status == MathDomainError;
    display result;
    if (MathTrySqrt(81.0, PointerAddress(result)) != MathSuccess) { return 1; }
    display result;
    display status == MathDomainError;
    return 0;
}
