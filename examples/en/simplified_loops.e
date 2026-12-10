@lang en;

function main() {
    display "ascending";
    loop (from 0 to 4) {
        display counter;
    }

    display "descending";
    loop (from 5 to 1) {
        display counter;
    }

    display "step";
    loop (from 0 to 10 step 2) {
        display counter;
    }

    display "explicit";
    loop (define integer i from 1 to 3) {
        display i;
    }

    display "nested";
    loop (define integer i from 1 to 2) {
        loop (from 1 to 3) {
            display multiplication(i, counter);
        }
    }

    return 0;
}
