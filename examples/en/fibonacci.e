@lang en;

function main() {
    define integer a = 0;
    define integer b = 1;

    for (define integer i = 0; i < 10; i = i + 1) {
        display a;

        define integer next = addition(a, b);
        a = b;
        b = next;
    }

    return 0;
}
