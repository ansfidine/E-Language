# ADR-030: Publication rollback recovery and recovery artifacts

- **Status:** **Approved and implemented** — Development Order 008 §4
- **Date:** 2026-12-12
- **Related:** ADR-022, ADR-023

## Context

M05/M06 published artifacts with backup/rollback renames but ignored rollback
errors and always deleted staging. A failed restoration could therefore destroy
the only remaining old artifact.

## Decision

Publication distinguishes:

- **publication failure** — the new artifact could not be installed;
- **restoration failure** — the previous destination could not be restored;
- **cleanup failure** — the new artifact is installed but an old backup could
  not be removed.

Rules:

- Rollback removes the newly published file, then restores the backup. Any
  failure returns a structured recovery error containing the backup path.
- If restoration fails, the backup is never deleted and staging is preserved.
- If generated-C publication succeeds but executable publication fails, C is
  rolled back; a rollback failure is reported together with the publication
  failure.
- If backup cleanup after a successful publish fails, the build remains
  successful but a warning names the preserved recovery artifact.
- A preserved staging directory is not removed by `TempDirectory::drop`.
- Source protection, destination validation and private staging remain in
  force.

## Guarantees and limits

- A failing compile does not touch the destination.
- A failed executable publication attempts to restore the prior executable.
- A failed C publication attempts to restore the prior C file.
- Multiple independent renames are **not** claimed to be a crash-consistent
  transaction. A process or machine crash between renames can leave staging
  and backups for manual recovery; the warning/recovery path is the contract.
- Recovery artifacts are intentionally left in the staging directory rather
  than deleted.
