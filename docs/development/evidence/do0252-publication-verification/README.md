# DO025.2 publication verification — evidence bundle

Read-only verification that `bfe4020` was not published and that no CI exists for
it. Narrative and conclusions: `docs/development/DO0252_PUBLICATION_VERIFICATION.md`.

| File | What it proves |
|---|---|
| `00-environment.log` | Time, OS, Git version, branch under test |
| `01-local-head.log` | Local HEAD is `bfe4020` with the three unpublished commits |
| `02-remote-head-git.log` | `git ls-remote` reads the remote head as `57c489f` |
| `03-divergence.log` | 0 behind / 3 ahead, i.e. a clean fast-forward |
| `04-github-api-branch-head.json` | GitHub itself reports the branch head as `57c489f` |
| `05-github-api-commit-bfe4020.txt` | `bfe4020` returns HTTP 422 — absent from the remote |
| `06-github-api-runs-bfe4020.json` | Zero workflow runs for `head_sha=bfe4020` |
| `07-github-api-runs-branch.md` | Latest branch runs, all on older SHAs, for context only |
| `08-push-attempt.log` | The authorized push was refused by the harness guard |
| `09-implementation-hashes.log` | The five implementation files still match the recorded hashes |

Integrity:

```bash
shasum -a 256 -c docs/development/evidence/do0252-publication-verification/SHA256SUMS
```

`verify.sh` re-checks the bundle and the commit chain, and exits non-zero if any
recorded fact no longer holds locally. `02-remote-head-git.log` is expected to
change after publication; `verify.sh` treats the remote head as informational
and fails only on local-integrity regressions.
