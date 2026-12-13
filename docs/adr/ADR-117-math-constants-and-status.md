# ADR-117: Mathematical constants and status model

- **Status:** Proposed — pending Gate C owner approval (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-115, MATH_API_CONTRACT_DO023.md

## Proposal

`MathPi` and `MathE` are immutable decimal constants with binary32 bits
`0x40490FDB` and `0x402DF854`. `MathStatus` has five restricted values:
success, domain error, overflow, pole error and invalid value. Underflow is a
successful IEEE-compatible result, not a status. Beginner math failures are
controlled diagnostics `E-R0034`–`E-R0038`; advanced operations return status and
preserve output.
