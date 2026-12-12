# ADR-073: File operations remain a proposal for DO019

- **Status:** **Proposed — preparation only (DO018)**
- **Date:** 2026-12-12
- **Related:** ADR-016, ADR-018, ADR-070, ADR-072

## Decision

DO018 prepares but does not implement file operations. The proposal in
`docs/architecture/FILE_LIBRARY_PROPOSAL.md` investigates `elib.file`,
`fichier.eh`/`file.eh`, simple path helpers and explicit typed handles.

`ecrire`/`write` remain file-writing vocabulary, never console-output aliases.
No file operation is added to the lexer, parser, standard-module registry or
runtime in DO018.

## Consequences

DO019 requires owner approval of syntax, handle/error model, encoding, path
policy and platform behavior before implementation.
