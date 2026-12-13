# ELib Math Library — `elib.math`

**Status:** Implemented in DO023 after explicit Gate C owner approval of
`MATH_API_CONTRACT_DO023.md`. The module provides fourteen bilingual beginner
operations, two constants, five statuses and seven advanced recoverable
operations.

## Module

| Item | Value |
|---|---|
| canonical | `elib.math` |
| French header | `maths.eh` |
| English header | `math.eh` |
| status type | `StatutMath` / `MathStatus` |
| runtime capability | `math`, with C17 math-library linkage when required |

## Beginner operations

| Français | English | Accepted operands | Result |
|---|---|---|---|
| `MathAbsolu` | `MathAbs` | `integer`, `long` or `decimal` | Same type |
| `MathMinimum` | `MathMin` | Two same-type numeric operands | Same type |
| `MathMaximum` | `MathMax` | Two same-type numeric operands | Same type |
| `MathPuissance` | `MathPow` | `(decimal, decimal)` | `decimal` |
| `MathRacine` | `MathSqrt` | `decimal` | `decimal` |
| `MathArrondir` | `MathRound` | `decimal` | `decimal` |
| `MathPlancher` | `MathFloor` | `decimal` | `decimal` |
| `MathPlafond` | `MathCeil` | `decimal` | `decimal` |
| `MathSinus` | `MathSin` | `decimal` radians | `decimal` |
| `MathCosinus` | `MathCos` | `decimal` radians | `decimal` |
| `MathTangente` | `MathTan` | `decimal` radians | `decimal` |
| `MathLogarithme` | `MathLog` | `decimal` | `decimal` |
| `MathLogarithme10` | `MathLog10` | `decimal` | `decimal` |
| `MathExponentielle` | `MathExp` | `decimal` | `decimal` |

`MathAbs`/`MathMin`/`MathMax` use restricted same-type dispatch. Mixed numeric
types are rejected; there is no general overloading or implicit widening.
Integer literals remain integer; decimal literals use decimal point syntax.

## Constants

`MathPi` and `MathE` are immutable `decimal` constants with binary32 bits
`0x40490FDB` and `0x402DF854`. They are approximations; trig/log results using
them may have small residuals.

## Advanced operations

| Français | English | Signature |
|---|---|---|
| `MathEssayerAbsolu` | `MathTryAbs` | `(numeric, Pointer<numeric>) -> StatutMath` |
| `MathEssayerPuissance` | `MathTryPow` | `(decimal, decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerRacine` | `MathTrySqrt` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerTangente` | `MathTryTan` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerLogarithme` | `MathTryLog` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerLogarithme10` | `MathTryLog10` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerExponentielle` | `MathTryExp` | `(decimal, Pointer<decimal>) -> StatutMath` |

Success commits the output; recoverable failure preserves the previous output.
Output pointers follow the DO023 writable-pointer provenance model.

## Statuses

| Value | Français | English | Meaning |
|---:|---|---|---|
| 0 | `MathSucces` | `MathSuccess` | Result committed |
| 1 | `MathErreurDomaine` | `MathDomainError` | Operand outside domain |
| 2 | `MathDebordement` | `MathOverflow` | Result out of binary32 range |
| 3 | `MathErreurPole` | `MathPoleError` | Pole, such as log zero |
| 4 | `MathValeurInvalide` | `MathInvalidValue` | Invalid/non-finite operand or result |

Underflow is a successful IEEE-compatible result, including valid subnormals and
correctly rounded zero. Beginner failures are controlled diagnostics
`E-R0034`–`E-R0038`; advanced failures return status and do not terminate.

## Numerical policy

Integer/rounding operations are exact within their types. `MathSqrt` is tested
to ≤1 ULP; elementary functions use ≤4 ULP or relative 2^-20 (absolute floor
near zero); trig uses ≤8 ULP for moderate arguments. Native transcendental
results need not be bit-identical across GCC/Clang/MSVC; domains/statuses must
match. Unsafe fast-math options are prohibited.

## Examples

- `examples/en/mathematics.e`, `examples/fr/mathematiques.e`
- `examples/en/geometry.e`, `examples/fr/geometrie.e`
- `examples/en/trigonometry.e`, `examples/fr/trigonometrie.e`
- `examples/en/advanced_mathematics.e`, `examples/fr/mathematiques_avancees.e`
- mixed/reverse modular examples under `examples/modular/mixed/`

<!-- verified-example: math-basic-en -->
<!-- verified-example: math-basic-fr -->
<!-- verified-example: math-geometry-en -->
<!-- verified-example: math-geometry-fr -->
<!-- verified-example: math-trig-en -->
<!-- verified-example: math-trig-fr -->
<!-- verified-example: math-advanced-en -->
<!-- verified-example: math-advanced-fr -->
