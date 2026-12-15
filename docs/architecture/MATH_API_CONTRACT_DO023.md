# DO023 Mathematical API Contract

**Status:** APPROVED by the project owner at the mandatory Gate C checkpoint.
The module, signatures, dispatch, constants, statuses, edge-case semantics,
numerical tolerances and native linkage policy are frozen for DO023
implementation.

## 1. Module

| Item | Value |
|---|---|
| canonical | `elib.math` |
| French header | `maths.eh` |
| English header | `math.eh` |
| status type | `StatutMath` / `MathStatus` |
| runtime capability | `math`, emitted only when required |
| native linkage | C17 math library when decimal operations are used |

No separate compiler, runtime or user overloading system is introduced.

## 2. Approved vocabulary

| Français | English | Purpose |
|---|---|---|
| `MathAbsolu` | `MathAbs` | Absolute value |
| `MathMinimum` | `MathMin` | Minimum |
| `MathMaximum` | `MathMax` | Maximum |
| `MathPuissance` | `MathPow` | Exponentiation |
| `MathRacine` | `MathSqrt` | Square root |
| `MathArrondir` | `MathRound` | Nearest integral, halfway away from zero |
| `MathPlancher` | `MathFloor` | Toward negative infinity |
| `MathPlafond` | `MathCeil` | Toward positive infinity |
| `MathSinus` | `MathSin` | Sine, radians |
| `MathCosinus` | `MathCos` | Cosine, radians |
| `MathTangente` | `MathTan` | Tangent, radians |
| `MathLogarithme` | `MathLog` | Natural logarithm |
| `MathLogarithme10` | `MathLog10` | Base-10 logarithm |
| `MathExponentielle` | `MathExp` | Natural exponential |

Constants are `MathPi` and `MathE` in both language modes.

## 3. Beginner signatures

| Operation | Accepted operand(s) | Result |
|---|---|---|
| `MathAbs` | `integer`, `long` or `decimal` | Same type |
| `MathMin` | Two operands of the same numeric type | Same type |
| `MathMax` | Two operands of the same numeric type | Same type |
| `MathPow` | `(decimal, decimal)` | `decimal` |
| `MathSqrt` | `decimal` | `decimal` |
| `MathRound` | `decimal` | `decimal` |
| `MathFloor` | `decimal` | `decimal` |
| `MathCeil` | `decimal` | `decimal` |
| `MathSin` | `decimal` | `decimal` |
| `MathCos` | `decimal` | `decimal` |
| `MathTan` | `decimal` | `decimal` |
| `MathLog` | `decimal` | `decimal` |
| `MathLog10` | `decimal` | `decimal` |
| `MathExp` | `decimal` | `decimal` |

French names have exactly the same signatures, return types and behavior.

## 4. Advanced signatures

| Français | English | Signature |
|---|---|---|
| `MathEssayerAbsolu` | `MathTryAbs` | `(numeric, Pointer<numeric>) -> StatutMath` with matching numeric type |
| `MathEssayerPuissance` | `MathTryPow` | `(decimal, decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerRacine` | `MathTrySqrt` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerTangente` | `MathTryTan` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerLogarithme` | `MathTryLog` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerLogarithme10` | `MathTryLog10` | `(decimal, Pointer<decimal>) -> StatutMath` |
| `MathEssayerExponentielle` | `MathTryExp` | `(decimal, Pointer<decimal>) -> StatutMath` |

Advanced counterparts are provided only for operations with meaningful domain,
pole, overflow or invalid-value outcomes. `MathMin`, `MathMax`, `MathRound`,
`MathFloor`, `MathCeil`, `MathSin` and `MathCos` have no separate advanced form
in DO023; their finite-operand results are always valid or are covered by the
beginner/advanced shared validation where applicable.

Advanced output pointers follow the DO023 writable-output provenance model.
Success commits the result. Recoverable failure preserves the previous output
value. Invalid output provenance is rejected, not silently trusted.

## 5. Constants

`MathPi` and `MathE` are immutable `decimal` constants, identical in both
language modes:

| Constant | Binary32 bits | Decimal approximation |
|---|---|---|
| `MathPi` | `0x40490FDB` | 3.1415927410125732 |
| `MathE` | `0x402DF854` | 2.7182817459106445 |

`MathPi` and `MathE` are binary32 approximations, not exact mathematical
constants. Expressions using them may produce small residuals. No `M_PI` or
nonstandard native macro is used.

## 6. Numeric dispatch

`MathAbs`, `MathMin`, `MathMax` use restricted compiler-known numeric dispatch:

- accepted types are `integer`, `long` and `decimal`;
- `MathMin`/`MathMax` require both operands to have the same type;
- mixed numeric types are rejected, not widened;
- integer literals are `integer`; `long` requires an existing long-typed value
  or explicit conversion; decimal literals use decimal syntax (for example
  `2.0`);
- no general function overloading, user-defined overloads or implicit numeric
  widening is introduced.

`numeric` and `pointer<numeric>` are reserved metadata contract tokens used only
by this restricted dispatch. They do not become general public types.

## 7. Status model

| Value | Français | English | Meaning |
|---:|---|---|---|
| 0 | `MathSucces` | `MathSuccess` | Result committed |
| 1 | `MathErreurDomaine` | `MathDomainError` | Operand outside mathematical domain |
| 2 | `MathDebordement` | `MathOverflow` | Finite mathematical result exceeds binary32 range |
| 3 | `MathErreurPole` | `MathPoleError` | Pole such as logarithm/zero exponent negative |
| 4 | `MathValeurInvalide` | `MathInvalidValue` | Non-finite or otherwise invalid operand/result |

`MathStatus` is a restricted typed status; arbitrary integer construction,
truthiness and unsupported conversions are rejected. Status comparison uses
`==`/`!=`, consistent with `FileStatus`.

Underflow is not a separate status. Valid subnormal results and correctly
rounded zero results are successful IEEE-compatible results. Native `ERANGE`
must not be interpreted as overflow solely from its presence.

## 8. Error behavior

- Beginner operations return direct values. Domain, pole, overflow, invalid
  operand/result and signed-minimum absolute overflow produce controlled fatal
  runtime diagnostics; they never return a silently invalid value.
- Advanced operations return `MathStatus` and preserve the output on failure.
- Proposed beginner runtime codes: `E-R0034` domain, `E-R0035` math overflow,
  `E-R0036` pole, `E-R0037` invalid value, `E-R0038` signed minimum absolute
  overflow. Codes are part of this approval.
- Native library error mechanisms supplement explicit domain/result checks;
  stale `errno` is cleared or not trusted. `errno` alone is not the contract.

## 9. Mathematical rules

### Absolute value

Integer/long minimum values are detected before negation; beginner reports
`E-R0038`, advanced returns `MathOverflow` for the signed-minimum magnitude. Decimal uses
`fabsf`; negative zero becomes positive zero.

### Minimum and maximum

Same-type operands only. Equal operands return the first value. Signed-zero
policy is explicit: `MathMin(-0, +0)` is `-0`; `MathMax(-0, +0)` is `+0`.
Non-finite operands are rejected. Native `fminf`/`fmaxf` may implement the
finite path only after approved checks.

### Exponentiation

| Operand case | Result |
|---|---|
| Positive base, any finite exponent | Native `powf`, range-checked |
| Negative base, integral exponent | Finite result or overflow |
| Negative base, nonintegral exponent | Domain error |
| Zero base, positive exponent | `+0` |
| Zero exponent, any base | `1` |
| `0^0` | `1` |
| Zero base, negative exponent | Pole error |
| Negative exponent | Reciprocal result, range-checked |
| Overflow | `MathOverflow` / beginner `E-R0035` |
| Underflow | Successful subnormal/zero per IEEE |

Signed-zero results follow native IEEE `powf` only where the table does not
override them; the approved contract will record edge fixtures.

### Square root

Positive finite values and positive zero succeed. `sqrtf(-0)` yields `-0`.
Negative finite values are domain errors. Positive subnormal values are valid.
No epsilon workaround.

### Rounding

`MathRound` uses halfway-away-from-zero (`roundf`): `2.5 -> 3`, `-2.5 -> -3`.
`MathFloor` and `MathCeil` follow mathematical floor/ceiling. Results remain
`decimal`; no implicit integer conversion. Signed zero is preserved where the
native operation preserves it.

### Trigonometry

`MathSin`, `MathCos`, `MathTan` use radians. `MathPi` is an approximation, so
`MathSin(MathPi)` need not be exactly zero. Values near a mathematical tangent
pole are not rejected merely for being close to `MathPi / 2`; rejection occurs
only for non-finite/invalid results under the approved range checks. No
arbitrary epsilon pole band is introduced.

### Logarithms

`MathLog`: positive finite operands succeed; `1` is zero; positive zero is a
pole error; negative/negative-zero operands are domain errors; positive
subnormal operands succeed. `MathLog10` follows the same domain/pole rules, with
`10`, `100`, `1000` and exact/near-exact decimal cases tested without requiring
bit-identical cross-library text.

### Exponential

`MathExp`: zero is `1`; positive finite values may overflow; negative values may
produce subnormals or rounded zero, both successful. No underflow status.

### Non-finite policy

No unrestricted NaN or infinity values are introduced. Inputs/results must be
checked with `isfinite`/`isnan`/`isinf`. If existing decimal arithmetic can
produce a non-finite intermediate, mathematical operations reject it rather
than propagate it. Broader decimal arithmetic changes require separate approval.

## 10. Numerical accuracy

| Operation class | Required accuracy |
|---|---|
| Integer abs/min/max | Exact or controlled signed-min overflow |
| Decimal abs/min/max | Exact binary32 value/sign policy |
| Round/floor/ceil | Exact representable result |
| Sqrt | Correct IEEE binary32 result; test tolerance ≤1 ULP |
| Pow/log/log10/exp | Native elementary approximation; test ≤4 ULP or relative 2^-20, whichever is larger, plus absolute floor near zero |
| Sin/cos/tan | Native elementary approximation; ≤8 ULP for `|x| ≤ 2^20`, with documented degradation for larger finite arguments |

Bit-identical transcendental results across GCC/Clang/MSVC are not required.
Error classifications must be identical. Every operation has its own tolerance
and reference fixture provenance; no single global epsilon is used.

## 11. Native and environment policy

- C17 functions: `fabsf`, `fminf`, `fmaxf`, `powf`, `sqrtf`, `roundf`, `floorf`,
  `ceilf`, `sinf`, `cosf`, `tanf`, `logf`, `log10f`, `expf`.
- `-ffast-math`, `-Ofast`, `-ffinite-math-only` and equivalent unsafe MSVC
  options are prohibited. Existing `-ffp-contract=off` policy is retained.
- Default round-to-nearest, no FTZ/DAZ, exceptions masked. No global floating
  point environment mutation.
- Link the math library only when decimal math operations are emitted: `-lm` for
  GCC/Clang where required; MSVC uses its CRT math library without Unix flags.
- Integer-only or constants-only use does not emit unnecessary file/string/
  collection runtimes or library dependencies.

## 12. Examples

```c
@lang en;
#include<math.eh>
function main() {
    define decimal root = MathSqrt(144.0);
    display root;
    display MathRound(2.5);
    display MathLog10(1000.0);
    display MathPi;
    return 0;
}
```

```c
@lang fr;
#inclure<maths.eh>
fonction principal() {
    definir decimal racine = MathRacine(144.0);
    afficher racine;
    afficher MathArrondir(2.5);
    afficher MathLogarithme10(1000.0);
    afficher MathPi;
    returner 0;
}
```

```c
@lang en;
#include<math.eh>
function main() {
    define decimal result = 0.0;
    if (MathTrySqrt(-4.0, PointerAddress(result)) != MathDomainError) { return 1; }
    if (result != 0.0) { return 2; }
    if (MathTrySqrt(81.0, PointerAddress(result)) != MathSuccess) { return 3; }
    display result;
    return 0;
}
```

Canonical executable sources for these examples are
`examples/contracts/math_contract_en.e`, `math_contract_fr.e` and
`math_contract_advanced_en.e`.

<!-- verified-example: math-contract-en -->
<!-- verified-example: math-contract-fr -->
<!-- verified-example: math-contract-advanced-en -->

## 13. Deferred alternatives

General overloading, general enumerations, Result types, exceptions, binary64,
complex numbers, arbitrary precision, matrices, statistics, random numbers,
numeric text conversion, numeric input conversion, borrowed text views, general
FFI and automatic memory management remain deferred.

## 14. Owner decision checklist

- [x] Approve exact `MathAbs`, `MathMin`, `MathMax` numeric dispatch and
  same-type rule.
- [x] Approve exact decimal signatures for the other eleven operations.
- [x] Approve decimal literal/long/integer typing and mixed-type rejection.
- [x] Approve `MathPi`/`MathE` decimal constants and bit patterns.
- [x] Approve beginner direct-value/fatal-diagnostic behavior and E-R0034–0038.
- [x] Approve the seven advanced operations and bilingual names.
- [x] Approve `MathStatus` values and restricted semantics.
- [x] Approve advanced output preservation and provenance model.
- [x] Approve signed-minimum absolute overflow classification.
- [x] Approve signed-zero and min/max policy.
- [x] Approve pow, sqrt, tangent, logarithm and exponential edge cases.
- [x] Approve underflow-as-success and subnormal policy.
- [x] Approve non-finite operand/result rejection.
- [x] Approve numerical tolerances and reference methodology.
- [x] Approve native linkage, runtime emission and unsafe-optimization
  prohibition.
- [x] Approve deferred numeric text conversion and borrowed views.

Approval basis: DO023 Gate C owner answer. Implementation is authorized under
this frozen contract; later changes require a new explicit checkpoint.

---

## DO024 signed-zero correction (Gate C approved)

DO024 audit A3 confirmed that the DO023 zero-base wording (`+0` for a positive
exponent) disagrees with native `powf` for negative zero with odd integral
exponents. The proposed DO024 correction, ADR-132, is IEEE-compatible:
`(+0)^positive = +0`, `(-0)^odd positive integral = -0`,
`(-0)^even positive integral = +0`, zero exponent = 1, and zero base with
negative exponent = pole. Gate C approved the correction; implementation, tests and
fixtures now use IEEE signed-zero behavior.
