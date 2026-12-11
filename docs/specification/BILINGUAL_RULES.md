# Bilingual Rules — v0.1 (draft)

**Status:** Approved architecture (ADR-003, Master Specification §5).
**Implementation status:** lexer token parity, parser/AST parity, M04.1
symbol-resolution parity, M04.2 type/acceptance parity and DO009 case-sensitive
registry/iteration parity and DO012 null-pointer parity are implemented and
test-enforced for the supported subset.

## 1. The parity contract

French and English are equal, first-class language modes.

A feature is **complete** only when:

1. It exists in both modes.
2. French and English produce **identical token kinds** after the language
   directive.
3. Both produce the same **canonical AST** (spans, language mode and keyword
   spellings excluded; parity fixtures use identical identifiers).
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

- **One** lexer implementation; the only mode-specific data is the centralized
  keyword/vocabulary registry (ADR-034). Matching is exact and case-sensitive.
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
| Lookup is mode-specific and case-sensitive (cross-mode/case variants are identifiers) | `lookup_is_mode_specific_and_case_sensitive` |
| Pending/deferred vocabulary is not tokenized | `pending_and_deferred_vocabulary_is_not_tokenized` |
| Every entry has classification, scope, status, milestone and conflict notes | `every_registry_entry_has_complete_metadata` |
| Spelling ↔ kind round-trips in both modes | `spelling_round_trips` |

## 4. Mode selection

- Every file begins with `@lang fr;` or `@lang en;`.
- The directive is mandatory and must be the first token.
- Missing/malformed directives are errors; recovery falls back to English but
  never accepts the program.
- Keywords from the inactive mode are ordinary identifiers.
- Case is significant in both modes: only the exact specified spelling is a
  keyword; identifiers and keyword-like capitalizations are preserved.

## 5. Test matrix

For every language feature, both modes need:

| Test type | French | English |
|---|---|---|
| Positive (accepted, expected output/C) | required | required |
| Negative (rejected, expected diagnostic code) | required | required |
| Type/acceptance parity | compared against the other mode | compared against the other mode |
| Null parity | `nul` → one canonical null node | `null` → the same canonical null node; `Null`/`NUL` remain identifiers |

Shared fixtures live in `tests/lexer/fixtures/{fr,en}/` (token parity),
`tests/parser/fixtures/{fr,en}/` (canonical AST parity) and semantic unit tests
that assert identical codes, severities, acceptance/rejection behavior and
localized messages for both modes.

## 6. Vocabulary guidance

- Prefer complete words over abbreviations: `integer`, `character`, `boolean`
  (Master Specification §8).
- French names use real French computing vocabulary and the approved spelling
  (accent-free keywords, e.g. `caractere`, `enumeration`, `defaut`).
- Preserve approved exact spellings, e.g. `returner`.
- Capitalisation is significant for pointer vocabulary: `Pointeur`,
  `PointeurAdresse`, `PointeurValeur`.

## 7. Diagnostics language — implemented architecture

One diagnostic engine produces all diagnostics. Only message text and notes are
localized; the following are language-independent and identical in both modes:

- diagnostic **codes** (`E-L0001`, `E-P0001`, …),
- severities,
- source spans and line/column positions,
- exit codes.

Localization rules:

1. A valid `@lang fr;` directive selects **French** messages; `@lang en;`
   selects **English** messages.
2. When the directive is missing or invalid, the diagnostic language is chosen
   **explicitly**: `ec check <file> --diag-lang fr|en` (default: English for
   recovery).
3. Lexical diagnostics are implemented in both languages with positive and
   negative tests (`compiler/lexer/src/messages.rs`). Parser and semantic
   diagnostics follow the same architecture as those stages are built.
4. Suggestions and notes are localized too (for example the supported escape
   list, or the expected directive form).

Tracked as `OQ-20`; the lexical stage of that question is resolved and the
remaining stages are scheduled with their milestones.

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
