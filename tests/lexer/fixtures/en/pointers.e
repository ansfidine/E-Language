@lang en;

define integer number = 100;

define Pointer<integer> ptr = PointerAddress(number);

PointerValue(ptr) = 200;

display number;
