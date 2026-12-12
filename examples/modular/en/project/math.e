@lang en;
#include "math.eh"
#include "base.eh"

function integer privateScale(integer value) {
    return value * 2;
}

function integer square(integer value) {
    define integer checked = identity(value);
    return privateScale(checked) * checked / 2;
}
