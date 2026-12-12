@lang en;
#include<collection.eh>

function boolean appendValue(Pointer<DynamicArray<integer>> values, integer value);
function boolean resizeValues(Pointer<DynamicArray<integer>> values, long length, integer fill);
function integer sumValues(Pointer<DynamicArray<integer>> values);
