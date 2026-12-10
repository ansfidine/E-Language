# ADR-034: Case-sensitive vocabulary and centralized registry

- **Status:** **Approved and implemented** — Development Order 009 §30–§31
- **Date:** 2026-12-12
- **Related:** ADR-009, ADR-010, ADR-025, ADR-031, ADR-032

## Context

The lexer already matched keyword spellings exactly, but the project lacked a
single vocabulary audit covering keywords, contextual loop words, primitive
types, intrinsics, Prelude exports, reserved future features and proposed
vocabulary. Incorrect capitalization produced a generic parser error, and
stale documentation still described structures as pending.

## Decision

### Case sensitivity

All vocabulary is case-sensitive:

- keywords and primitive/type names;
- identifiers, function names, structure names and structure fields;
- compiler intrinsics, Prelude exports and future constructs.

`define`, `Define` and `DEFINE` are distinct spellings; only `define` is the
English keyword. Canonical pointer capitalization (`Pointeur`, `Pointer`,
`PointeurAdresse`, `PointerAddress`, `PointeurValeur`, `PointerValue`) is
preserved. Identifiers are never normalized.

### Intelligent diagnostics

When an identifier differs from a keyword only by capitalization **and the
parser is in a position that requires that keyword**, it reports `E-P0112` with
a localized suggestion (`Definir` → `definir`, `Define` → `define`). The parser
does not reject keyword-like identifiers in identifier positions; an identifier
followed by `=`, `[` or `.` at statement start is treated as an assignment
target. Unknown type names get `E-T0028` with a suggestion only when no
structure with the exact spelling is declared.

### One registry

`compiler/lexer/src/keywords.rs` contains one `REGISTRY` table with:

- French and English spellings, exact capitalization;
- token kind or semantic identity;
- classification (reserved, contextual, contextual identifier, primitive type,
  intrinsic, Prelude function, reserved future, proposed);
- scope (global, loop header, type, Prelude, future);
- implementation status and introduction milestone;
- identifier-conflict notes.

`lookup` and `spelling` consume this table. Contextual, Prelude, future and
proposed entries are never tokenized unless their status changes. There is no
secondary keyword table.

### Simplified-loop vocabulary

`boucle`/`loop` are the only new globally reserved loop keywords. `de`/`from`,
`a`/`to` and `pas`/`step` are contextual loop-header words and remain ordinary
identifiers elsewhere; `a` explicitly remains usable as a variable.
`compter`/`counter` is a contextual identifier. The detailed loop execution
contract is confirmed in ADR-035 and implemented in the separate Phase E
commit.

## Consequences

- Keyword capitalization is stable and tooling-friendly.
- Programs may use `Define`, `Display`, `a`, `from`, `step`, `counter`, etc. as
  ordinary identifiers in identifier positions.
- The registry is auditable in one place and can be tested for uniqueness,
  classification and capitalization.
- Reserved future vocabulary stays lexically reserved but unimplemented.
- Proposed vocabulary remains inert until an approved ADR.
