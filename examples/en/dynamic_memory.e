@lang en;

#include<memory.eh>

struct Student {
    string name;
    integer age;
}

function main() {
    define Pointer<integer> values = MemoryAllocate<integer>(1);
    if (values == null) {
        display "Allocation failed";
        return 1;
    }
    PointerValue(values) = 25;

    define Pointer<integer> resized = MemoryReallocate<integer>(values, 4);
    if (resized == null) {
        display "Reallocation failed; original allocation preserved";
        MemoryFree(values);
        return 1;
    }
    values = resized;
    display PointerValue(values);
    MemoryFree(values);
    values = null;

    define Pointer<Student> student = MemoryAllocate<Student>(1);
    if (student == null) {
        display "Allocation failed";
        return 1;
    }
    PointerValue(student).age = 21;
    display PointerValue(student).age;
    MemoryFree(student);
    student = null;
    return 0;
}
