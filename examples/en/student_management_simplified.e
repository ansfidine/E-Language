@lang en;

struct Student {
    string name;
    integer age;
    decimal average;
}

function main() {
    define Student students[3] = {
        {"Steve", 25, 16.5},
        {"Maria", 24, 18.0},
        {"Alex", 22, 9.5}
    };

    define integer passed = 0;

    loop (from 0 to 2) {
        display students[counter].name;

        if (students[counter].average >= 10.0) {
            display "Passed";
            passed = addition(passed, 1);
        } else {
            display "Failed";
        }
    }

    display "Total passed:";
    display passed;

    return 0;
}
