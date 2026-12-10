// FUTURE REFERENCE — NOT PARSER-SUPPORTED, NOT EXECUTABLE.
// Demonstrates the intended future language. The following are NOT implemented
// or approved yet: structures, arrays, initializer lists, while/if loops,
// indexing, member access, casts/conversions, library headers, named arithmetic
// functions, operators. Syntax shown here is illustrative and requires
// architectural approval.
@lang en;

#include<collection.eh>
#include<string.eh>

struct Student {
    integer id;
    string name;
    decimal average;
}

function decimal classAverage(Pointer<Student> students, integer count) {
    define decimal total = 0.0;
    define integer i = 0;

    while (i < count) {
        total = addition(total, students[i].average);
        i = addition(i, 1);
    }

    if (count > 0) {
        return division(total, convert<decimal>(count));
    }

    return 0.0;
}

function main() {
    define Student students[3] = {
        { 1, "Awa", 17.5 },
        { 2, "Koffi", 15.0 },
        { 3, "Mariam", 18.25 }
    };

    display "Class average:";
    display classAverage(PointerAddress(students[0]), 3);

    return 0;
}
