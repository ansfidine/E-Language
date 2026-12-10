@lang en;

function integer classify(integer value) {
    if (value >= 0 and not false) {
        return 1;
    } else if (value < 0 or false) {
        return 0;
    } else {
        return 2;
    }
}

function main() {
    define integer i = 0;

    while (i < 3) {
        i = i + 1;
        if (i == 2) {
            continue;
        }
        if (i == 3) {
            break;
        }
    }

    for (define integer j = 0; j < 2; j = j + 1) {
        display j;
    }

    do {
        i = i - 1;
    } while (i > 0);

    return 0;
}
