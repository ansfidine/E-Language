@lang en;
function main() {
    loop (from 2147483645 to 2147483647) { display counter; }
    loop (from 5 to 1 step 2) { display counter; }
    loop (define integer i from 0 to 4) {
        if (i == 2) { continue; }
        display i;
    }
    loop (from 0 to 2 step 3) { display counter; }
    return 0;
}
