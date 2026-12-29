# Correction Record — DO025 Report Claims Superseded by DO025.1

The historical DO025 technical report (`DO025_TECHNICAL_REPORT.md`, commit
`ae3da81`) is preserved unchanged. This record corrects claims that the
independent review found unsupported.

| Historical implication | Correction |
|---|---|
| Differential tests proved the separate backend in `ec run` | `ec run` did not consult the selector; both sides exercised the single-unit backend. DO025.1 fixes routing and adds trace assertions. |
| Shared runtime evidence was complete | The old runtime reconstruction split text at fragile markers and could drop/duplicate private state. DO025.1 uses explicit type/implementation boundaries and tests one runtime unit. |
| Stable approved symbol identity was implemented | Functions still used `ec_fn_<name>_<symbol-index>` and all prototypes were shared. DO025.1 implements `ec_m_<hash>_<name>_<f|p>`, public-only interfaces and private module prototypes. |
| Manifest integrity was validated | Source hashes covered names; object validation only counted rows. DO025.1 uses content hashes, object size/digest checks and exact module/object/link correspondence. |
| Separate sanitizer/fault/concurrency evidence existed | It did not. DO025.1 adds actual separate multi-unit ASan/UBSan, selected-backend traces, fault hooks and destination locks. |
| Reported separate build measurements were repeated evidence | The original table was ad hoc. DO025.1 records five-run medians, dispersion, artifacts and validation. |
| “688 tests” reconciled the result | 688 was the correct count at that time, but not all separate tests were genuine. DO025.1 has 701 tests with selected-backend assertions. |

No historical report was rewritten to conceal the discrepancy. The authoritative
corrective evidence is in:

- `DO0251_AUDIT_DISPOSITIONS.md`
- `DO0251_CONTRACT_TRACEABILITY.md`
- `DO0251_BENCHMARKS.md`
- `DO0251_GATE_H_VERIFICATION.md`
- `DO0251_TECHNICAL_REPORT.md`
