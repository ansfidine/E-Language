#!/usr/bin/env python3
"""Generate independently computed binary32 mathematical reference fixtures.

Development-only tool. Uses Python decimal at 80 digits and direct
half-even binary32 rounding; it does not use the compiler or native float
functions under test.
"""

from decimal import Decimal, getcontext, ROUND_HALF_EVEN
import struct

getcontext().prec = 80
PI = Decimal("3.14159265358979323846264338327950288419716939937510582097494459230781640628620899")
LN2 = Decimal(2).ln()

def f32_bits(value: Decimal) -> int:
    sign = 0
    if value < 0:
        sign = 1
        value = -value
    if value == 0:
        return sign << 31
    # Decimal to exact binary32 with direct half-even rounding.
    # Find floor(log2(value)) using Decimal ln; adjust afterwards.
    e2 = int((value.ln() / LN2).to_integral_value(rounding=ROUND_HALF_EVEN))
    while Decimal(2) ** e2 > value:
        e2 -= 1
    while Decimal(2) ** (e2 + 1) <= value:
        e2 += 1
    if e2 < -126:
        # Subnormal: value = m * 2^-149.
        m = int((value / (Decimal(2) ** -149)).to_integral_value(rounding=ROUND_HALF_EVEN))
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

def bits_f32(bits: int) -> Decimal:
    return Decimal(struct.unpack('<f', struct.pack('<I', bits))[0])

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
        if abs(term) < Decimal('1e-70'):
            break
        total += term
    return total

def cos_dec(x: Decimal) -> Decimal:
    return sin_dec(x + PI / 2)

def tan_dec(x: Decimal) -> Decimal:
    return sin_dec(x) / cos_dec(x)

def pow_dec(base: Decimal, exponent: Decimal) -> Decimal:
    if base == 0:
        if exponent == 0:
            return Decimal(1)
        if exponent < 0:
            return Decimal('Infinity')
        return Decimal(0)
    if base > 0:
        return (exponent * base.ln()).exp()
    # Negative base: only integral exponents are valid in this generator.
    if exponent != exponent.to_integral_value():
        return Decimal('NaN')
    integral = int(exponent)
    return (Decimal(abs(base)).ln() * integral).exp() * (Decimal(-1) if integral % 2 else Decimal(1))

rows = []
def add(op, input_bits, expected_bits, status=0, note="", second=None):
    rows.append((op, input_bits, second, expected_bits, status, note))

# Exact integer/decimal helpers.
add("abs_i32", 0x80000000, 0x80000000, 2, "signed-min overflow")
add("abs_i32", 0xFFFFFFE7, 0x00000019, 0, "-25")
add("min_i32", 0x0000000A, 0x0000000A, 0, "10 vs 20")
add("max_i32", 0x0000000A, 0x00000014, 0, "10 vs 20")
add("round", 0x40200000, 0x40400000, 0, "2.5 -> 3")
add("round", 0xC0200000, 0xC0400000, 0, "-2.5 -> -3")
add("floor", 0xC02CCCCD, 0xC0400000, 0, "-2.7 -> -3")
add("ceil", 0xC02CCCCD, 0xC0000000, 0, "-2.7 -> -2")

# Square root.
for value, note in [(2, "sqrt(2)"), (Decimal("0.5"), "sqrt(0.5)"), (81, "sqrt(81)")]:
    add("sqrt", f32_bits(Decimal(value)), f32_bits(Decimal(value).sqrt()), 0, note)
add("sqrt", 0x80000000, 0x80000000, 0, "sqrt(-0) preserves sign")
add("sqrt", 0xC0800000, 0x00000000, 1, "sqrt(-4) domain")

# Power.
add("pow", f32_bits(Decimal(2)), f32_bits(Decimal(1024)), 0, "2^10", second=f32_bits(Decimal(10)))
add("pow", f32_bits(Decimal("0.5")), f32_bits(Decimal("0.125")), 0, "0.5^3", second=f32_bits(Decimal(3)))
add("pow", f32_bits(Decimal(2)), 0x00000000, 0, "2^-200 underflow", second=f32_bits(Decimal(-200)))
add("pow", 0x80000000, 0x00000000, 0, "(-0)^3 -> +0 in current DO023 contract", second=f32_bits(Decimal(3)))
add("pow", 0x00000000, 0x00000000, 3, "0^-1 pole", second=f32_bits(Decimal(-1)))
add("pow", 0xC0000000, 0x00000000, 1, "(-2)^0.5 domain", second=f32_bits(Decimal("0.5")))

# Trigonometry.
angle = bits_f32(0x3F490FDB)  # binary32 pi/4
add("sin", 0x3F490FDB, f32_bits(sin_dec(angle)), 0, "sin(binary32 pi/4)")
add("cos", 0x3F490FDB, f32_bits(cos_dec(angle)), 0, "cos(binary32 pi/4)")
add("tan", 0x3F490FDB, f32_bits(tan_dec(angle)), 0, "tan(binary32 pi/4)")
add("tan", 0x3FC90FDB, None, None, "near-pole value classified by runtime, not fixture")

# Logarithms and exponential.
for value, note in [(2, "log(2)"), (Decimal("0.5"), "log(0.5)"), (Decimal("1e-40"), "log(subnormal)")]:
    add("log", f32_bits(Decimal(value)), f32_bits(Decimal(value).ln()), 0, note)
add("log", 0x00000000, 0x00000000, 3, "log(+0) pole")
add("log", 0x80000000, 0x00000000, 1, "log(-0) domain")
add("log10", f32_bits(Decimal(1000)), f32_bits(Decimal(3)), 0, "log10(1000)")
add("log10", f32_bits(Decimal("0.01")), f32_bits(Decimal(-2)), 0, "log10(0.01)")
add("exp", f32_bits(Decimal(1)), f32_bits(Decimal(1).exp()), 0, "exp(1)")
add("exp", 0xC2B00000, f32_bits(Decimal(-88).exp()), 0, "exp(-88) subnormal")
add("exp", 0xC3480000, 0x00000000, 0, "exp(-200) rounded to zero")
add("exp", f32_bits(Decimal(1000)), 0x00000000, 2, "exp(1000) overflow")
add("exp", 0x7F800000, 0x00000000, 4, "exp(+infinity) invalid")

# Constants are emitted as fixed binary32 literals; record expected bits.
add("constant", 0x00000000, 0x40490FDB, 0, "MathPi")
add("constant_e", 0x00000000, 0x402DF854, 0, "MathE")

print("# DO024 mathematical reference fixtures")
print("# generated by tests/research/do024_math_reference.py with Python decimal precision=80")
print("# rounding=ROUND_HALF_EVEN, direct binary32 conversion, MPFR-equivalent development reference")
print("# op\tinput_bits\tinput2_bits\texpected_bits\tstatus\tnote")
for op, a, second, b, status, note in rows:
    a_s = "-" if a is None else f"0x{a:08X}"
    second_s = "-" if second is None else f"0x{second:08X}"
    b_s = "-" if b is None else f"0x{b:08X}"
    s_s = "-" if status is None else str(status)
    print(f"{op}\t{a_s}\t{second_s}\t{b_s}\t{s_s}\t{note}")
