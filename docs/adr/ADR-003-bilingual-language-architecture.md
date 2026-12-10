# ADR-003: Bilingual language architecture

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §5; owner directive
  "when we add something on fr we add on eng as well"
- **Supersedes:** —

## Context

French and English are equal first-class modes. A naive implementation could
fork the lexer/parser per language, which would drift and break semantics over
time.

## Decision

- **One** lexer implementation with **two keyword dictionaries**.
- Common internal token kinds (mode-independent).
- **One** parser, **one** AST, **one** semantic analyzer, **one** type system,
  **one** C backend.
- Keywords of the inactive mode are ordinary identifiers.
- Every feature must have French and English positive/negative tests; parity of
  token kinds (and later AST and generated C) is asserted by tests.
- Parity is mandatory: `docs/specification/BILINGUAL_RULES.md`.

## Consequences

- Adding a keyword requires a French spelling, an English spelling and one
  shared token kind in the same change.
- No language-mode branching is allowed outside the lexer's dictionary lookup
  (later: diagnostic message selection and translation tooling).
- Cross-mode programs are rejected naturally (wrong-mode keywords become
  identifiers and fail semantically).
- Test fixtures must be maintained in pairs under
  `tests/lexer/fixtures/{fr,en}/`.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Separate lexers/parsers per language | Guaranteed semantic drift |
| Source-to-source translation before compilation | Extra stage, hides parity bugs; translation is better as a tool over one AST |
| Keyword aliases accepted in both modes | Blurs mode identity and lets French files depend on English keywords |
