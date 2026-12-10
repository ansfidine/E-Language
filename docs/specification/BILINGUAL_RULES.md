# Bilingual Rules — v0.1 (draft)

**Status:** Approved architecture (ADR-003, Master Specification §5).
**Implementation status:** lexer parity implemented and enforced by tests;
parser/semantic/codegen stages do not exist yet.

## 1. The parity contract

French and English are equal, first-class language modes.

A feature is **complete** only when:

1. It exists in both modes.
2. French and English produce **identical token kinds** after the language
   directive.
3. (Once built) both produce the same AST and semantically equivalent C.
4. Positive and negative tests exist in both modes.
5. Documentation lists both spellings (`KEYWORDS.md`).

No feature may exist only in French or only in English.

## 2. Architecture

```text
French source ──► FR keyword dictionary ─┐
                                         ├──► shared lexer ──► common tokens
English source ─► EN keyword dictionary ─┘
                                                             │
                                                     one parser → one AST
                                                             │
                                              one semantic analyzer + types
                                                             │
                                                        one C backend
                                                             │
                                                       GCC / Clang
                                                             │
                                                   native executable
```

Rules:

- **One** lexer implementation; the only mode-specific data is the keyword
  spelling table.
- **One** parser, AST, semantic analyzer, type system and backend.
- Generated C must be semantically equivalent for equivalent programs.
- No forked code paths per language mode beyond wording (future bilingual
  diagnostics) and spelling.

## 3. Keyword registry invariants

The registry lives in `compiler/lexer/src/keywords.rs`.

| Invariant | Enforced by |
|---|---|
| Every entry has a French and English spelling | `every_keyword_has_both_spellings_with_identical_kind` |
| Both spellings map to the same `TokenKind` | same test |
| No duplicate French spelling | `french_spellings_are_unique` |
| No duplicate English spelling | `english_spellings_are_unique` |
| Lookup is mode-specific (cross-mode words are identifiers) | `lookup_is_mode_specific` |
| Pending/deferred vocabulary is not registered | `pending_and_deferred_vocabulary_is_not_registered` |
| Spelling ↔ kind round-trips in both modes | `spelling_round_trips` |

## 4. Mode selection

- Every file begins with `@lang fr;` or `@lang en;`.
- The directive is mandatory and must be the first token.
- Missing/malformed directives are errors; recovery falls back to English but
  never accepts the program.
- Keywords from the inactive mode are ordinary identifiers.

## 5. Test matrix

For every language feature, both modes need:

| Test type | French | English |
|---|---|---|
| Positive (accepted, expected output/C) | required | required |
| Negative (rejected, expected diagnostic code) | required | required |
| Token/AST parity | compared against the other mode | compared against the other mode |

Shared fixtures live in `tests/lexer/fixtures/{fr,en}/`; the parity test
(`compiler/lexer/tests/bilingual_parity.rs`) asserts identical token kinds after
the directive.

## 6. Vocabulary guidance

- Prefer complete words over abbreviations: `integer`, `character`, `boolean`
  (Master Specification §8).
- French names use real French computing vocabulary and the approved spelling
  (accent-free keywords, e.g. `caractere`, `enumeration`, `defaut`).
- Preserve approved exact spellings, e.g. `returner`.
- Capitalisation is significant for pointer vocabulary: `Pointeur`,
  `PointeurAdresse`, `PointeurValeur`.

## 7. Diagnostics language

Current diagnostics are English-only. Bilingual diagnostics are required by the
bilingual principle but are scheduled with developer tooling; the decision is
tracked as `OQ-20`. Until then:

- Diagnostic **codes** are language-neutral (`E-L0001`, …).
- Messages must avoid mode-specific vocabulary where possible.

## 8. Translation tooling (future)

Planned `ec translate` commands (Master Specification §15) must rely on the
single token universe: translation is spelling mapping over one AST, never
textual rewriting.

## 9. Change process

Any new keyword or feature must update, in one change:

1. `docs/specification/KEYWORDS.md` (or the relevant spec doc),
2. `compiler/lexer/src/keywords.rs`,
3. French and English tests,
4. parity fixtures when the feature is lexically visible.

Owner approval is required for language changes (see `CONTRIBUTING.md`).
