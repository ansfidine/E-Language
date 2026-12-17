#!/usr/bin/env python3
"""Generate executable binary32 mathematical reference fixtures.

Development-only tool. Intended inputs are first quantized to binary32, then
decoded to their exact binary32 value before high-precision computation. Results
are rounded directly to binary32 with half-even rounding. The generator does not
call the compiler or the native float functions under test.

The reference is an independently computed high-precision development oracle,
not a demonstrated MPFR equivalence.
"""

from decimal import Decimal, getcontext, ROUND_HALF_EVEN, ROUND_HALF_UP
import struct

getcontext().prec = 80
PI = Decimal(
    "3.14159265358979323846264338327950288419716939937510582097494459230781640628620899"
)
LN2 = Decimal(2).ln()
F32_MAX = (1 << 128) - (1 << 104)


def f32_bits(value: Decimal) -> int:
    sign = 0
    if value < 0:
        sign = 1
        value = -value
    if value == 0:
        return sign << 31
    e2 = int((value.ln() / LN2).to_integral_value(rounding=ROUND_HALF_EVEN))
    while Decimal(2) ** e2 > value:
        e2 -= 1
    while Decimal(2) ** (e2 + 1) <= value:
        e2 += 1
    if e2 < -126:
        m = int(
            (value / (Decimal(2) ** -149)).to_integral_value(rounding=ROUND_HALF_EVEN)
        )
        if m == 0:
            return sign << 31
        if m >= (1 << 23):
            return (sign << 31) | (1 << 23)
        return (sign << 31) | m
    scaled = value / (Decimal(2) ** e2)
    m = int((scaled * (1 << 23)).to_integral_value(rounding=ROUND_HALF_EVEN))
    if m == (1 << 24):
        m >>= 1
        e2 += 1
    if e2 > 127:
        return (sign << 31) | 0x7F800000
    exponent = e2 + 127
    fraction = m - (1 << 23)
    return (sign << 31) | (exponent << 23) | fraction


def decode_f32(bits: int) -> Decimal:
    return Decimal(struct.unpack("<f", struct.pack("<I", bits))[0])


def quantize(value: Decimal) -> tuple[int, Decimal]:
    bits = f32_bits(value)
    return bits, decode_f32(bits)


def sin_dec(x: Decimal) -> Decimal:
    tau = 2 * PI
    x = x % tau
    if x > PI:
        x -= tau
    term = x
    total = x
    n = 1
    while True:
        term = -term * x * x / Decimal((2 * n) * (2 * n + 1))
        n += 1
        if abs(term) < Decimal("1e-70"):
            break
        total += term
    return total


def cos_dec(x: Decimal) -> Decimal:
    return sin_dec(x + PI / 2)


def tan_dec(x: Decimal) -> Decimal:
    return sin_dec(x) / cos_dec(x)


def pow_dec(base_bits: int, exponent_bits: int) -> tuple[int, int]:
    """Return (expected_bits_or_None, status)."""
    base = decode_f32(base_bits)
    exponent = decode_f32(exponent_bits)
    negative_zero = bool(base_bits & 0x80000000) and (base_bits & 0x7FFFFFFF) == 0
    if base == 0:
        if exponent == 0:
            return f32_bits(Decimal(1)), 0
        if exponent < 0:
            return None, 3
        if negative_zero and exponent == exponent.to_integral_value() and int(exponent) % 2 != 0:
            return 0x80000000, 0
        return 0x00000000, 0
    if base < 0 and exponent != exponent.to_integral_value():
        return None, 1
    if base > 0:
        value = (exponent * base.ln()).exp()
    else:
        integral = int(exponent)
        value = (Decimal(abs(base)).ln() * integral).exp()
        if integral % 2:
            value = -value
    if value > Decimal(F32_MAX):
        return None, 2
    bits = f32_bits(value)
    if (bits & 0x7F800000) == 0x7F800000:
        return None, 2
    return bits, 0


rows = []


def add(op, input_bits, expected_bits, status, comparison, preserve, note, second="-"):
    rows.append((op, input_bits, second, expected_bits, status, comparison, preserve, note))


def hex_or_dash(value):
    if value is None or value == "-":
        return "-"
    return f"0x{value:08X}"


# Exact integer helpers.
add("abs_i32", 0x80000000, None, 2, "none", "unchanged", "signed-min overflow (INT32_MIN)", second="-")
add("abs_i32", 0xFFFFFFE7, 0x00000019, 0, "exact_i32", "n/a", "-25 (exact i32)")
add("min_i32", 0x0000000A, 0x0000000A, 0, "exact_i32", "n/a", "min(10, 20)", second=0x00000014)
add("max_i32", 0x0000000A, 0x00000014, 0, "exact_i32", "n/a", "max(10, 20)", second=0x00000014)

# Decimal rounding helpers operate on the exact binary32 input.
for op, bits, expected, note in [
    ("round", 0x40200000, 0x40400000, "round(2.5) -> 3"),
    ("round", 0xC0200000, 0xC0400000, "round(-2.5) -> -3"),
    ("floor", 0xC02CCCCD, 0xC0400000, "floor(-2.7) -> -3"),
    ("ceil", 0xC02CCCCD, 0xC0000000, "ceil(-2.7) -> -2"),
]:
    add(op, bits, expected, 0, "exact_bits", "n/a", note)

# Square root.
for value in [2, Decimal("0.5"), 81]:
    bits, exact = quantize(Decimal(value))
    add("sqrt", bits, f32_bits(exact.sqrt()), 0, "f32_ulp1", "n/a", f"sqrt({exact})")
add("sqrt", 0x80000000, 0x80000000, 0, "exact_bits", "n/a", "sqrt(-0) preserves sign")
add("sqrt", 0xC0800000, None, 1, "none", "unchanged", "sqrt(-4) domain")

# Power.
add(
    "pow",
    f32_bits(Decimal(2)),
    0x44800000,
    0,
    "f32_ulp4",
    "n/a",
    "2^10",
    second=f32_bits(Decimal(10)),
)
add(
    "pow",
    f32_bits(Decimal("0.5")),
    0x3E000000,
    0,
    "f32_ulp4",
    "n/a",
    "0.5^3",
    second=f32_bits(Decimal(3)),
)
add(
    "pow",
    f32_bits(Decimal(2)),
    0x00000000,
    0,
    "f32_ulp4",
    "n/a",
    "2^-200 underflows to +0",
    second=f32_bits(Decimal(-200)),
)
add("pow", 0x80000000, 0x80000000, 0, "exact_bits", "n/a", "(-0)^3 -> -0 IEEE", second=f32_bits(Decimal(3)))
add("pow", 0x00000000, None, 3, "none", "unchanged", "0^-1 pole", second=f32_bits(Decimal(-1)))
add(
    "pow",
    0xC0000000,
    None,
    1,
    "none",
    "unchanged",
    "(-2)^0.5 domain",
    second=f32_bits(Decimal("0.5")),
)

# Trigonometry on the exact binary32 angle.
angle_bits = 0x3F490FDB
angle = decode_f32(angle_bits)
add("sin", angle_bits, f32_bits(sin_dec(angle)), 0, "f32_ulp8", "n/a", "sin(binary32 pi/4)")
add("cos", angle_bits, f32_bits(cos_dec(angle)), 0, "f32_ulp8", "n/a", "cos(binary32 pi/4)")
add("tan", angle_bits, f32_bits(tan_dec(angle)), 0, "f32_ulp8", "n/a", "tan(binary32 pi/4)")
add("tan", 0x3FC90FDB, None, None, "runtime", "n/a", "near-pole value classified by runtime, not fixture")

# Logarithms and exponential.
for value in [2, Decimal("0.5")]:
    bits, exact = quantize(Decimal(value))
    add("log", bits, f32_bits(exact.ln()), 0, "f32_ulp4", "n/a", f"log({exact})")
sub_bits, sub_exact = quantize(Decimal("1e-40"))
add("log", sub_bits, f32_bits(sub_exact.ln()), 0, "f32_ulp4", "n/a", "log(subnormal exact input)")
add("log", 0x00000000, None, 3, "none", "unchanged", "log(+0) pole")
add("log", 0x80000000, None, 1, "none", "unchanged", "log(-0) domain")
for value in [1000, Decimal("0.01")]:
    bits, exact = quantize(Decimal(value))
    add("log10", bits, f32_bits(exact.log10()), 0, "f32_ulp4", "n/a", f"log10({exact})")
for value in [1, -88, -200, 1000]:
    bits, exact = quantize(Decimal(value))
    expected, status = (None, 2) if value == 1000 else (f32_bits(exact.exp()), 0)
    add("exp", bits, expected, status, "none" if status else "f32_ulp4", "unchanged" if status else "n/a", f"exp({exact})")
add("exp", 0x7F800000, None, 4, "none", "unchanged", "exp(+infinity) invalid")

add("constant", 0x00000000, 0x40490FDB, 0, "exact_bits", "n/a", "MathPi")
add("constant_e", 0x00000000, 0x402DF854, 0, "exact_bits", "n/a", "MathE")

print("# DO024/DO025 mathematical reference fixtures")
print("# generated by tests/research/do025_math_reference.py with Python decimal precision=80")
print("# rounding=ROUND_HALF_EVEN, direct binary32 conversion after exact-input decoding")
print("# development oracle only; not a demonstrated MPFR equivalence")
print("# op\tinput_bits\tinput2_bits\texpected_bits\tstatus\tcomparison\tpreserve\tnote")
for op, a, second, b, status, comparison, preserve, note in rows:
    print(
        f"{op}\t{hex_or_dash(a)}\t{hex_or_dash(second)}\t{hex_or_dash(b)}\t"
        f"{'-' if status is None else status}\t{comparison}\t{preserve}\t{note}"
    )
