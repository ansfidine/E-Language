# Mathematical Numerical Model — DO023

**Status:** Implemented in DO023 under the approved Gate C contract. This model
describes the numerical behavior verified by the math runtime and references.

## Representation

`decimal` is IEEE binary32. Integer and long remain signed two's-complement
types. `MathPi`/`MathE` are decimal constants with bits `0x40490FDB` /
`0x402DF854`. No binary64, NaN or infinity literal is introduced.

## Accuracy classes

| Class | Operations | Requirement |
|---|---|---|
| Exact integer | Abs/min/max integer/long | Exact or controlled signed-min overflow |
| Exact decimal | Abs/min/max decimal | Exact binary32 value and approved signed-zero policy |
| Exact rounding | Round/floor/ceil | Exact representable result, no implicit integer conversion |
| Square root | Sqrt | Correctly rounded binary32; ≤1 ULP |
| Elementary | Pow/log/log10/exp | ≤4 ULP or relative 2^-20, whichever larger; absolute floor near zero |
| Trigonometric | Sin/cos/tan | ≤8 ULP for `|x| ≤ 2^20`; documented degradation for larger finite arguments |

Every test fixture records its reference generator, precision, binary32 rounding
method and tolerance. Expected values are not generated solely by the same
native function under test.

## Underflow, overflow and non-finite values

- Valid subnormals and correctly rounded zero are success.
- A finite mathematical result exceeding binary32 range is overflow.
- Native `ERANGE` alone is not proof of overflow; underflow must be classified
  separately.
- Non-finite operands/results are invalid. No NaN/infinity propagation is added
  to ordinary decimal semantics.
- Signed-zero behavior is explicit for abs/min/max and documented for native
  rounding/trigonometric cases.

## Native environment

Default round-to-nearest, no global fenv mutation, no flush-to-zero/denormals-
are-zero requirements, exceptions masked. `-ffast-math`, `-Ofast`,
`-ffinite-math-only` and equivalents are prohibited. Existing
`-ffp-contract=off` policy is retained.

## Cross-platform policy

GCC, Clang and MSVC must agree on domains, statuses and tolerances, not
necessarily bit-identical transcendental values. Platform differences are
recorded as measured evidence, not hidden by widened tolerances.
