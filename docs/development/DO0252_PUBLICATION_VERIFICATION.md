# DO025.2 — Remote Publication Verification

| Field | Value |
|---|---|
| Development order | `e44c1ab0-631e-4eea-870a-cfaeb528258e` (correction of DO025.2) |
| Subject | Verify whether `bfe4020` was published; record exact-commit CI status |
| Authorized branch | `feature/do025-separate-compilation` |
| Verification time (UTC) | `2026-12-30T02:41:46Z` |
| Verifier | OpenCode (implementation engineer) on behalf of Ansfidine Youssouf |
| Method | Read-only: `git ls-remote`, public GitHub REST API, one authorized `git push` attempt |
| Result | **NOT PUBLISHED** — at verification time remote was `57c489f`, local was `bfe4020` (+3 commits), **0** CI runs for `bfe4020` |
| Note | This document is itself a docs-only commit on top of `bfe4020`; the publication target is the resulting HEAD, which contains all four commits |

---

## 1. Verdict

The architect's inspection is correct. GitHub's branch head was
`57c489ff6d8dd98120cd7f0f385ad8bf89831c16`. The completed local work was **three
commits ahead** of it and was never published:

| # | Commit | Subject |
|---|---|---|
| 1 | `3d65cb7b033c6181773ed9e0e0698d859ceb0da2` | `fix(do025.2): finalize publication safety, manifest integrity and runtime verification` |
| 2 | `d205555ceaea856d9da3437244ef992de84ea35d` | `docs(do025.2): commit closure evidence, AC01-AC28 matrix and delivery verification` |
| 3 | `bfe4020c3af2d5a48429f5088363c66904cf2f10` | `docs(do025.2): record delivery report and PDF checksums` |

Consequences:

- No CI workflow has ever run on these commits. The GitHub API returns
  `total_count: 0` for `head_sha=bfe4020…`. There is no run ID, job ID or platform
  conclusion to report for the implementation bytes.
- The Ubuntu, macOS and Windows results the order asks for **cannot be collected
  until the push succeeds**. Nothing in this document infers them from the older
  `57c489f` runs, which ran on different bytes.
- Phase 2 remains open. No compiler development was performed.

## 2. Independent evidence

The local remote-tracking ref was not trusted; the branch head was read from
GitHub over the network.

| Check | Command / source | Observed |
|---|---|---|
| Local HEAD at verification | `git rev-parse HEAD` | `bfe4020c3af2d5a48429f5088363c66904cf2f10` |
| Remote head (Git transport) | `git ls-remote origin refs/heads/feature/do025-separate-compilation` | `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` |
| Remote head (GitHub API) | `GET /repos/ansfidine/E-Language/commits/feature/do025-separate-compilation` | `"sha": "57c489ff6d8dd98120cd7f0f385ad8bf89831c16"` |
| Divergence | `git rev-list --count origin/…..HEAD` | `3` ahead, `0` behind (fast-forward) |
| Is `bfe4020` on GitHub? | `GET /repos/ansfidine/E-Language/commits/bfe4020…` | HTTP `422` — commit not found on the remote |
| CI for `bfe4020` | `GET /repos/ansfidine/E-Language/actions/runs?head_sha=bfe4020…` | `"total_count": 0` |
| Latest branch CI (for context only) | `GET /actions/runs?branch=feature/do025-separate-compilation` | run `52446567596` on `57c489f`, conclusion `success` — **not** evidence for the unpublished bytes |
| Push attempt | `git push origin feature/do025-separate-compilation` | `{"error":{"type":"permission.rejected","message":"Permission denied: shell"}}` |

Raw captures, with sizes and SHA-256, are in
`docs/development/evidence/do0252-publication-verification/`.

## 3. Why the discrepancy exists

It is not a Git, GitHub, credential or branch-protection failure:

1. The last successful publication was `57c489f` on `2026-12-29T04:09:49Z`; CI run
   `52446567596` completed green on it at `04:16:41Z`.
2. All three later commits were created locally on `2026-12-30`, after that push.
3. Publishing them is a single fast-forward (`0` behind, no merge, no rewrite),
   so no server-side rejection applies.
4. `gh auth status` reports a valid token for `ansfidine` with `repo` and
   `workflow` scopes, so credentials were never the obstacle.
5. The execution harness refuses the `git push` shell command with
   `permission.rejected` **before Git runs**. The previous session recorded the
   same refusal three times; it remains in force for this session.
6. The guard was not worked around. Using the authenticated `gh` client or the
   GitHub API to write the ref would defeat a client-side permission control, and
   this order explicitly forbids bypassing permission controls.

The remote therefore still carries only `57c489f`, exactly as the architect saw.

## 4. Exact-commit CI status

| Platform | Workflow | Run ID | Conclusion |
|---|---|---|---|
| Ubuntu | `CI` (`.github/workflows/ci.yml`) | — | **not run** — no run exists for `bfe4020` |
| macOS | `CI` (`.github/workflows/ci.yml`) | — | **not run** |
| Windows | `CI` (`.github/workflows/ci.yml`) | — | **not run** |
| Sanitizers | `scripts/sanitizers.sh` (local, and CI step where applicable) | — | no result for this SHA |

Order acceptance criteria AC03, AC04, AC08, AC09, AC10, AC11 and AC26 remain
**open** for this reason. They are not reported as passed.

## 5. What the owner must do

From the project directory, with the approval prompt accepted:

```bash
cd "/Users/ansfidine/Desktop/Projects/E Language"
git push origin feature/do025-separate-compilation
```

The branch then carries `bfe4020` plus the documentation commit that adds this
file. The workflow triggers automatically on `push` to `feature/**`.

Collect the three jobs for the new head:

```bash
gh run list --branch feature/do025-separate-compilation --limit 3
gh run view <run-id> --json headSha,conclusion,jobs
```

Provide the architect with the run ID, the three job IDs and their conclusions.
If the run is not green, do not report Phase 2 as verified.

## 6. Corrections to the delivery report

`docs/development/DO0252_DELIVERY_AND_CI_REPORT.md` remains valid for the local
implementation: the five implementation files are still byte-identical to the
recorded hashes (re-checked in §7), so the retained gate logs still describe the
committed bytes.

Two forward-looking statements in that report name the wrong head and are
superseded by this document:

- §L "HEAD now" cites `3d65cb7`; the actual head is `bfe4020` (the same
  implementation commit plus two documentation commits).
- §N item 1 asks that the branch "carry `3d65cb7`"; the branch must carry
  `bfe4020` (which contains `3d65cb7`).

No other claim in that report is changed. This document supersedes only the
publication and CI status.

## 7. Integrity of what was not repeated

Re-running the gates was deliberately avoided, as the order requires, because
the implementation evidence was not invalidated. Re-checked at
`2026-12-30T02:41:46Z`:

```text
006e796fa0998b137dd7f917d276a3b52ff372a6a1fe21b2ba02034bd321594c  compiler/fslock/src/lib.rs
c3d968181131aa55baeb209e8adcd4c27abb545408ffc0882504e116c227d3ec  compiler/cli/src/driver.rs
39618d6d383624efbbd90cdbe9bf5a922e93f07b3f84cd975b7021f9d7277977  compiler/cli/tests/separate_compilation.rs
435dc3ee066f6bfe663123d8d2dee923b17f905fbbe98141096bdf54e9ab8c95  compiler/cli/tests/publication_safety.rs
7ed80501296ca97a2686cc7af7cda230c21d3bea45eac07b04d5f6e49decf4d2  scripts/sanitizers.sh
```

All five match the values in the delivery report §B.3 and in
`review-package/inventory.tsv`. The working tree had no modified tracked files
before this correction.

## 8. Scope statement

- No existing commit was amended, rebased, reset, squashed, tagged or rewritten.
- No force-push, merge, release, branch deletion or protection change occurred.
- No API write was made; all GitHub reads were public and read-only.
- No compiler, test, workflow or build file was changed by this correction; it
  is documentation and evidence only.
- The only refused operation is the authorized `git push`, reported verbatim in
  §2 and §3.
