@lang en;
extern "C" {
    function integer sanitizer_double(integer value);
    function void sanitizer_bump();
    function integer sanitizer_total();
}
function main() {
    display sanitizer_double(21);
    sanitizer_bump();
    display sanitizer_total();
    return 0;
}
