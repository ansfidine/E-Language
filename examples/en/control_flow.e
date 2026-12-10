@lang en;

function integer classify(integer age) {
    if (age >= 18) {
        return 1;
    } else {
        return 0;
    }
}

function main() {
    define integer i = 0;

    while (i < 3) {
        i = i + 1;
        if (i == 2) {
            continue;
        }
        display i;
    }

    if (classify(19) == 1) {
        display "adult";
    } else {
        display "minor";
    }

    return 0;
}
