@lang en;

function integer factorial(integer number) {
    if (number <= 1) {
        return 1;
    }
    return number * factorial(number - 1);
}

function main() {
    define integer total = 0;

    for (define integer i = 0; i < 5; i = i + 1) {
        if (i == 2) {
            continue;
        }
        total = total + i;
    }
    display total;

    while (total > 0) {
        total = total - 1;
        if (total == 2) {
            break;
        }
    }
    display total;

    do {
        total = total + 1;
    } while (total < 4);
    display total;

    display factorial(5);
    display (true and not false) or false;
    return 0;
}
