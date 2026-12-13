# Numeric Text Conversion — Research Proposal

**Status:** Research only. DO023 does not implement public numeric text parsing
or formatting, and does not add automatic numeric input.

## Scope

Future work may cover integer/long/decimal to text and text to integer/long/
decimal. No names, signatures, ownership model or error vocabulary are frozen.

## Questions

- Immutable result versus caller-owned `DynamicString` destination.
- Allocation failure behavior and whether conversion is transactional.
- Complete-input validation versus partial parsing; leading/trailing whitespace.
- Locale independence, decimal separator and scientific notation.
- Integer/long overflow, decimal overflow/underflow, subnormals and non-finite
  input.
- Embedded NUL and length-aware parsing.
- Rounding and binary32 formatting policy.
- Beginner direct-value versus advanced recoverable status interface.
- Interaction with existing numeric input research such as `inputInteger`.

## Constraints

No locale-dependent native behavior may be exposed without an explicit contract.
No hidden ownership, exceptions or automatic allocation may be introduced.
Public conversion APIs require a separate owner-approved contract, tests,
references and a delivery report.
