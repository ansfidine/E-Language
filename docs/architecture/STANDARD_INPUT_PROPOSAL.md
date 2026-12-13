# Standard Input Proposal

**Status:** Proposal only. DO019 does not implement standard input.

## Scope

Future operations: read a complete line, bounded text, numeric input, EOF,
empty input, invalid UTF-8, numeric conversion failure, interactive vs redirected
input, allocation failure, maximum length and console encoding differences.

## Vocabulary

Do not reuse `lire`/`read` for console input without owner approval; those names
are intended for path-based file reading. Proposed separate vocabulary is
pending, for example `LireConsole`/`ConsoleRead` or a stream resource. No name is
authorized.

## Contract questions

- Where is the returned text stored if dynamic strings are unavailable?
- Is a caller-provided buffer/limit required?
- How are EOF and empty line distinguished?
- Is input UTF-8 validated or rejected?
- How are numeric conversions reported?
- What is the maximum line/input size?
- Does input interact with file/console encoding on Windows?
- Is interactive input allowed under redirected CI?

## Recommendation

Defer implementation until string ownership/caller-buffer contracts are
approved. A bounded caller-provided buffer API is the least risky initial
subset, but requires source-level buffer representation and length semantics.
