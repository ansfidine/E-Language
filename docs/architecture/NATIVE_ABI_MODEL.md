# Native ABI Model — DO024 Proposal

**Status:** Implemented under the approved Gate C contract (DO024).

## Scalar ABI

| E | C17 | Width/representation |
|---|---|---|
| integer | int32_t | signed 32-bit two's complement |
| long | int64_t | signed 64-bit two's complement |
| decimal | float | IEEE binary32 |
| boolean | bool | C17 `_Bool`, strict true/false |
| void | void | no return value |

Native C `long`, `int`, `double`, `char` and `size_t` are not assumed to match E
types. Fixed-width types are emitted. Boolean integer conventions, pointers,
strings, arrays, structs, unions, bitfields, variadic arguments and vectors are
deferred.

## Calling convention

Platform-default C calling convention only. No E-side calling-convention
annotation is accepted in DO024.

## Verification

Generated C declarations and optional `--native-header` includes let the C
compiler detect conflicting declarations. This is not complete ABI proof when no
trusted header exists; successful linking alone is not proof of signature
compatibility. The native ABI is trusted code outside E's memory-safety model.
