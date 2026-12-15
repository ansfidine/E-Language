@lang en;
extern "C" {
    function integer doubler(integer value);
    function long addLong(long left, long right) symbol "add_long";
    function decimal half(decimal value);
    function boolean isPositive(integer value) symbol "is_positive";
    function void notify(integer value);
}

function main() {
    display doubler(21);
    display addLong(40, 2);
    display half(21.0);
    display isPositive(3);
    notify(1);
    return 0;
}
