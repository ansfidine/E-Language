# Development Order 007 — repository integration plan

**Status:** Prepared, not executed. No merge, tag or force-push was performed.
**Date:** 2026-12-12

## Current branches (observed)

| Ref | Head | Purpose |
|---|---|---|
| `main` / `develop` | `a72e5c5` | Stable integration base |
| `feature/compiler-lexer` | `5462215` | M02/M03 lexer foundation (PR #1) |
| `feature/compiler-parser` | `0caa798` | M03/M03.1 parser (PR #2) |
| `feature/compiler-semantic` | `be3c276` | M04/M05 + DO006 corrections + DO007 hardening (PR #3) |
| `feature/m06-control-flow` | `ae544ef` | M06 structured control flow, based on the hardened semantic line (PR #4) |

## Pull requests

- PR #1: https://github.com/ansfidine/E-Language/pull/1 — lexer → develop
- PR #2: https://github.com/ansfidine/E-Language/pull/2 — parser → lexer
- PR #3: https://github.com/ansfidine/E-Language/pull/3 — semantic/M05/hardening → parser
- PR #4: https://github.com/ansfidine/E-Language/pull/4 — M06 → semantic/hardening line.

Final code-head CI evidence: hardening `be3c276` run 48604628402 (success);
M06 `ae544ef` run 48605742373 (success) on Ubuntu, macOS and Windows.

All existing PRs report `OPEN` / `MERGEABLE`. The stack is intentional: the
semantic branch contains the parser/lexer history, and M06 contains the
hardened semantic baseline.

## Recommended integration sequence (owner authorization required)

1. Merge PR #1 into `develop`; verify `develop` CI.
2. Retarget PR #2 to `develop`; review the reduced diff, resolve any conflicts,
   run full CI, then merge.
3. Retarget PR #3 to `develop`; review the M04/M05/DO006/DO007-hardening diff,
   run full CI (including native Windows), then merge.
4. Retarget PR #4 from `feature/m06-control-flow` to `develop`; review M06
   only, run full CI, then merge.
5. Tag `v0.1.0-alpha.1` only from the reviewed, green baseline after explicit
   owner authorization.

## Conflict and history policy

- Preserve architectural history; use merge commits or rebase only on branches
  that have not been published, never force-push published refs.
- No merge into `main` without separate authorization.
- Keep M06 commits separate from the DO007 hardening commits (`f7bf4a3`,
  `973369c`, `7660563`, `be3c276`).
- If a retargeted PR shows conflicts, resolve them on the feature branch and
  re-run CI; do not squash away reviewed commits.
- Working tree was clean before this plan; no persistent worktrees are retained.

## Remaining filesystem limitations

Transactional publication and source protection are documented in ADR-023.
They are defensive checks, not a security boundary against concurrent hostile
filesystem mutation. Windows hard-link identity and crash-consistency are not
claimed.
