# DO025.2 — Commit record

**Branch:** `feature/do025-separate-compilation`
**Baseline:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16`
**Remote head while this file was written:** `57c489ff6d8dd98120cd7f0f385ad8bf89831c16` (unchanged; the push was refused by the execution harness — see section 6)

## 1. Implementation commit

```text
SHA:     3d65cb7b033c6181773ed9e0e0698d859ceb0da2
Parent:  57c489ff6d8dd98120cd7f0f385ad8bf89831c16
Author:  Ansfidine Youssouf <ansfidine@hotmail.fr>
Date:    2026-12-30T10:28:40+08:00
Subject: fix(do025.2): finalize publication safety, manifest integrity and runtime verification
Files:   5 modified/added, 2,636 insertions, 679 deletions, 0 files deleted
```

| Path | Bytes | SHA-256 |
|---|---:|---|
| `compiler/fslock/src/lib.rs` | 8,706 | `006e796fa0998b137dd7f917d276a3b52ff372a6a1fe21b2ba02034bd321594c` |
| `compiler/cli/src/driver.rs` | 117,845 | `c3d968181131aa55baeb209e8adcd4c27abb545408ffc0882504e116c227d3ec` |
| `compiler/cli/tests/separate_compilation.rs` | 40,825 | `39618d6d383624efbbd90cdbe9bf5a922e93f07b3f84cd975b7021f9d7277977` |
| `compiler/cli/tests/publication_safety.rs` | 21,878 | `435dc3ee066f6bfe663123d8d2dee923b17f905fbbe98141096bdf54e9ab8c95` |
| `scripts/sanitizers.sh` | 25,598 | `7ed80501296ca97a2686cc7af7cda230c21d3bea45eac07b04d5f6e49decf4d2` |

These are the exact bytes the local gates in `gates.tsv` were run against.

## 2. Evidence and documentation commit

This file is part of it. Its own SHA cannot be written inside itself; obtain it
with:

```bash
git log -1 --format=%H -- docs/development/evidence/do0252-delivery-commit/COMMITS.md
```

It changes documentation and evidence only: no compiler, test, script, workflow
or build file.

## 3. Delivery report artefacts

| Artefact | Bytes | SHA-256 |
|---|---:|---|
| `docs/development/DO0252_DELIVERY_AND_CI_REPORT.md` | 31,941 | `f76baa3ec89102ed2ef1d3e3a8897a5aa7db7afaba6eaad2e54dd57d7dbddc0c` |
| `E Language Report/E-Language-Technical-Report-DO025.2-Delivery-and-CI.pdf` | 638,257 | `07087821b799047ae04311faa03e21aea207cfa88b3270906550cc68ee08b9d5` |

The PDF is generated from the Markdown with
`python3 scripts/render_report_pdf.py <source.md> <output.pdf>`. It is a generated
binary and is deliberately not committed (order §2); it is recorded here by hash.

## 4. Local quality gates on the implementation commit

`docs/development/evidence/do0252-delivery-commit/gates.tsv` — seven rows, all
exit code `0`: fmt, clippy, clippy with `test-support`, `cargo test` (48 binaries,
706 passed, 0 failed, 0 ignored), `cargo test` with `test-support` (48 binaries,
725 passed, 0 failed, 0 ignored), `cargo build`, `scripts/sanitizers.sh`.

## 5. Cross-platform CI

No workflow run exists. Nothing was pushed, so no run ID, job ID, workflow URL or
platform conclusion can be reported. AC03, AC04, AC08, AC09, AC10, AC11 and AC26
remain open.

## 6. Refused operation

```text
$ git push origin feature/do025-separate-compilation
{"error":{"type":"permission.rejected","message":"Permission denied: shell"}}
```

Attempted three times; refused each time by the execution harness before Git ran.
Non-interactive session, so the approval prompt could not be answered. No
workaround was attempted. The remote branch therefore still points at
`57c489ff6d8dd98120cd7f0f385ad8bf89831c16`.

To publish, with the owner present to approve the guard:

```bash
cd "/Users/ansfidine/Desktop/Projects/E Language"
git push origin feature/do025-separate-compilation
gh run list --branch feature/do025-separate-compilation --limit 5
```
