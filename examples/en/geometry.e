@lang en;
#include<math.eh>

function main() {
    define decimal side = 3.0;
    define decimal hypotenuse = MathSqrt(side * side + 4.0 * 4.0);
    display hypotenuse;
    return 0;
}
