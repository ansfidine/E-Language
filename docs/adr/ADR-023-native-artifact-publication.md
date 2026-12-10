# ADR-023: Transactional native artifact publication and source protection

- **Status:** **Approved and implemented** — Development Order 007 §4–§5
- **Date:** 2026-12-11
- **Related:** ADR-021

## Context

M05 compiled directly to the requested executable path and considered success
when the compiler exited zero and the path existed. An existing executable could
therefore satisfy the check without a new artifact, and a failing compiler could
damage an existing destination. `ec translate -o` and `ec build -o` could also
name the input source itself.

## Decision

### Staging and publication

1. Validate the requested destination and its parent directory.
2. Create a private staging directory (mode `0700` on Unix) in the destination
   parent, using exclusive directory creation with a process/time/attempt name.
3. Emit C and compile to a fresh executable inside staging.
4. Require native compiler success.
5. Verify that the staged artifact exists, is a regular non-empty file, and
   carries an executable bit on Unix.
6. Publish the generated C (when `--keep-c`) and then the executable.
7. Report success only after publication.
8. Remove staging in all normal exits.

Publication renames an existing destination to a staging backup before moving
the new artifact. If the move fails, the backup is restored. If C publication
succeeds but executable publication fails, the C publication is rolled back.

On Unix, `rename` within the same directory is atomic. On Windows, replacement
uses rename-with-backup; this is best-effort and not a formal atomic transaction.
The compiler does not claim crash-consistency against simultaneous external
processes or hostile filesystem mutation (TOCTOU).

### Source protection

Before any write, the driver rejects an output path that:

- resolves to the input source through canonicalization (relative/absolute
  aliases and symbolic links);
- is a hard link to the source where the platform exposes inode identity
  (Unix `dev`/`ino`; Windows hard-link identity is documented as a limitation);
- names a directory;
- is the same file as the generated C destination when `--keep-c` is used.

`ec translate -o` stages the C file in the destination directory and publishes
it transactionally. Source bytes are never modified before validation.

## Consequences

- A failed replacement build leaves an existing executable intact.
- A compiler that reports success without producing an executable is rejected.
- `ec run` executes only the freshly staged executable, never a stale
  destination.
- Staging directories are private and cleaned up; crash recovery is not claimed.
- Path checks are defensive but not a security boundary against concurrent
  adversarial filesystem changes.
