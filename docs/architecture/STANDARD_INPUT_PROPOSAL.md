# Standard Input Architecture

**Status:** Proposal only. DO020 does not implement standard input.

## Scope

Future operations must cover complete lines, bounded text, numeric input, EOF,
empty input, invalid UTF-8, conversion failure, interactive versus redirected
input, allocation failure, maximum length and console encoding differences.

## Vocabulary

`lire`/`read` are reserved for path-based file reading and must not be reused for
console input without owner approval. Proposed separate vocabulary remains
unapproved (for example a console/stream resource with explicit bounded read
operations). No name is frozen.

## Contract questions

- Is input returned into a caller-provided bounded buffer, an owned string, or a
  borrowed view?
- How are EOF and an empty line distinguished?
- Is invalid UTF-8 rejected or preserved as bytes?
- How are numeric conversions and overflow reported?
- What is the maximum line/input size?
- Does the API block on interactive terminals, and how are redirected CI inputs
  handled?
- How do Windows console code pages and POSIX terminal encodings interact with
  UTF-8?
- Does input share an error-status vocabulary with file operations, or use a
  separate console-input status?

## Recommendation

Defer implementation until the hybrid string ownership model in
`STRING_OWNERSHIP_MODEL.md` has an approved bounded caller-buffer subset.
Console input must remain separate from file reading and must not reuse the file
resource type implicitly. No public input syntax is introduced by DO020.
