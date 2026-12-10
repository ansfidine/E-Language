# ADR-008: Licensing and repository governance

- **Status:** Accepted
- **Date:** 2026-12-10
- **Authority:** Master Development Specification v1.0 §2, §3, §18, §19
- **Supersedes:** —

## Context

A language ecosystem needs clear ownership, contribution rules and a copyleft
licence that keeps the project and its derivatives open for education.

## Decision

- **Licence:** GNU General Public License v3.0. The repository ships the GPL-3.0
  text; Cargo metadata declares `GPL-3.0-only`. Whether "or later" should apply
  is tracked as `OQ-25`.
- **Single official repository:** one project directory, branches instead of
  duplicated folders.
- **Roles:** owner (Ansfidine Youssouf) holds final approval; architect
  (ChatGPT) owns specification and review; implementation engineer (DeepSeek)
  implements, tests, documents and manages the repository. The implementer must
  not independently change approved syntax or architecture.
- **Branches:** `main` (reviewed), `develop` (integration), `feature/<scope>`.
- **Commit convention:** conventional commits with scopes.
- **Definition of done:** implementation evidence, automated tests,
  documentation and technical review. No milestone completes without them.
- **Security:** `SECURITY.md` defines private disclosure and secrets policy.

## Consequences

- Contributions are accepted under GPL-3.0-compatible terms.
- Architecture changes follow ADRs; language changes require owner approval.
- Force-push/history rewrite on shared branches requires approval.
- Release artifacts and licence compliance are reviewed at M26.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| MIT/Apache-2.0 | Permissive relicensing could close the educational ecosystem |
| AGPL | Stronger network copyleft than needed for a compiler/IDE toolchain |
| No formal governance | Unacceptable for a multi-agent, long-running project |
