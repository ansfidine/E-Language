# Contributing to E Language

Thank you for helping build E Language. This project is small, opinionated and
governed. Please read this document before opening a pull request.

## Governance

| Role | Person | Authority |
|---|---|---|
| Project owner | Ansfidine Youssouf | Final approval of architecture, language design and releases |
| Chief architect | ChatGPT | Language specification, compiler architecture, technical review |
| Implementation engineer | DeepSeek | Implementation, automated testing, documentation, repository management |

Rules:

- No milestone is complete without implementation evidence, automated tests,
  documentation and technical review.
- Do not change approved syntax, architecture or language semantics without
  owner approval.
- When a design decision is missing, document the question (see
  `docs/development/PROJECT_STATUS.md`) and propose a solution — do not invent a
  silent answer in code.

## Specification first

E Language is built spec-first:

1. A feature must be described in `docs/specification/` (approved vocabulary and
   grammar) before it is implemented.
2. Unapproved vocabulary must be marked as **proposed** in
   `docs/specification/KEYWORDS.md` and must not be presented as frozen.
3. Significant design decisions are recorded as ADRs in `docs/adr/`.

## Bilingual parity (mandatory)

French and English are equal first-class modes. A change is incomplete until:

- The keyword/feature exists in **both** modes.
- French and English produce the **same internal token kinds** and (once the
  parser exists) the same AST.
- Positive and negative tests exist in **both** modes.
- Documentation tables list both spellings.

The keyword registry (`compiler/lexer/src/keywords.rs`) is the single source of
truth; tests enforce that every entry has exactly one French and one English
spelling mapping to the same token kind.

## Branching model

| Branch | Purpose |
|---|---|
| `main` | Approved, reviewed history. Releases are tagged here. |
| `develop` | Integration branch for the next milestone. |
| `feature/<scope>` | One feature or milestone task (e.g. `feature/compiler-lexer`). |

Use one official project directory; do not duplicate the repository on disk.

## Commits

Use conventional commit messages with a scope:

```text
feat(lexer): implement bilingual keyword recognition
test(lexer): verify French and English token parity
fix(parser): reject invalid variable declarations
docs(spec): document pointer syntax
chore(repo): initialize CI workflow
```

Keep commits focused. Do not commit credentials, API keys, local secrets, build
caches or personal machine configuration. Do not force-push or rewrite shared
history without approval.

## Quality gates

Every change must pass, locally and in CI:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Additional expectations:

- No `unsafe` Rust (forbidden at workspace level).
- No new external crates without an ADR and owner approval.
- Every compiler feature has French/English positive and negative tests, plus
  expected diagnostics.
- Diagnostics must be actionable and must never be silently discarded.

## Code style

- Format with `rustfmt` defaults; lints are denied in CI.
- Prefer small, dependency-free modules with clear public APIs.
- Source code comments explain *why*, not *what*.
- Docs use English for now; bilingual documentation is an E Academy milestone
  deliverable.

## Security

Do not include secrets in issues, commits or test data. Report vulnerabilities
as described in [SECURITY.md](SECURITY.md).

## Pull request checklist

- [ ] Spec entry exists and is approved (or explicitly marked as proposed).
- [ ] French and English behavior implemented and tested.
- [ ] `cargo fmt`, `cargo clippy`, `cargo test`, `cargo build` all pass.
- [ ] Diagnostics have stable codes and helpful messages.
- [ ] Documentation updated (spec tables, changelog where relevant).
- [ ] No secrets, build artifacts or generated binaries committed.
