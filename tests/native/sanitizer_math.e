@lang en;
#include<math.eh>

function main() {
    display MathSqrt(144.0);
    display MathPow(2.0, 8.0);
    display MathRound(2.5);
    display MathMin(-0.0, 0.0);
    define decimal result = 99.0;
    if (MathTrySqrt(-4.0, PointerAddress(result)) != MathDomainError) { return 1; }
    if (result != 99.0) { return 2; }
    if (MathTryExp(-200.0, PointerAddress(result)) != MathSuccess) { return 3; }
    display MathSuccess == MathSuccess;
    return 0;
}
