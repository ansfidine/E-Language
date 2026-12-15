@lang en;
#include "report.eh"
extern "C" {
    function integer doubler(integer value);
}
function integer doubleViaC(integer value) {
    return doubler(value);
}
