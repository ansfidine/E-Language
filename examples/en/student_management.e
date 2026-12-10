@lang en;

struct Student {
    integer id;
    integer scores[3];
}

function integer average(integer first, integer second, integer third) {
    return (first + second + third) / 3;
}

function main() {
    define Student students[3] = {
        {101, {80, 90, 100}},
        {102, {70, 75, 80}},
        {103, {60, 65, 70}}
    };
    define integer position = 1;

    students[position].scores[2] = 95;

    display students[position].id;
    display average(
        students[position].scores[0],
        students[position].scores[1],
        students[position].scores[2]
    );
    return 0;
}
