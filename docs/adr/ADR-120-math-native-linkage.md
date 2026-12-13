# ADR-120: Mathematical native linkage and emission

- **Status:** Proposed — pending Gate C owner approval (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-115, MATH_API_CONTRACT_DO023.md

## Proposal

Selectively emit the math runtime and link the C17 math library only when
decimal math operations require it. GCC/Clang use `-lm` where required; MSVC
uses its CRT math library without Unix flags. Unsafe fast-math and
finite-math-only options are prohibited; existing FP contraction policy remains.
Integer-only/constants-only math does not emit unrelated file/string/collection
runtimes.
