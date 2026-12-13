# ADR-107: Windows Unicode standard input

- **Status:** Proposed — pending Gate D approval (DO022)
- **Date:** 2026-12-13
- **Related:** ADR-106

## Proposal

Detect interactive versus redirected Windows standard input. Interactive input
uses wide console APIs with surrogate validation and UTF-8 conversion; redirected
input is a UTF-8 byte stream. No global code-page mutation is performed. Native
read/conversion failures return recoverable false under the approved contract.
