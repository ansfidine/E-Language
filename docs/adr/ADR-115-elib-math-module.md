# ADR-115: elib.math module architecture

- **Status:** Accepted — Gate C approved (DO023)
- **Date:** 2026-12-14
- **Related:** ADR-018, ADR-070, MATH_API_CONTRACT_DO023.md

## Proposal

Add one authoritative `elib.math` standard module with headers `maths.eh` and
`math.eh`, shared beginner/advanced operations and a shared native core. The
module uses schema-v2 metadata and the existing single-translation-unit C17
backend. No separate math compiler, runtime or user-defined overload system is
introduced.
