@lang en;

function integer factorial(integer number) {
    define integer result = 1;

    for (define integer i = 2; i <= number; i = i + 1) {
        result = multiplication(result, i);
    }

    return result;
}

function main() {
    display factorial(5);
    return 0;
}
