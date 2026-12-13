# DO022 Standard-Input Contract

**Status:** APPROVED by the project owner at the mandatory Gate D checkpoint.
The exact `saisir`/`input` signature, beginner-only scope, replacement/empty/EOF
semantics, delimiter and NUL policy, UTF-8/limit recovery, buffering, 1 MiB
limit and Windows interactive/redirected behavior are frozen for DO022
implementation.

## Module

| Item | Value |
|---|---|
| canonical | `elib.input` |
| French header | `saisie.eh` |
| English header | `input.eh` |
| vocabulary | `saisir` / `input` |
| runtime capability | `input`, shared string/memory internals |

Console input remains independent of `elib.file`. Importing input headers must not
expose public file operations; internal UTF-8/owned-string helpers may be shared.

## Candidate exact signature

```text
input(Pointer<DynamicString>) -> boolean
saisir(Pointeur<TexteDynamique>) -> booleen
```

Recommended DO022 scope: beginner line input only. No advanced typed-status input
interface is implemented in DO022; it remains research.

## Decision points requiring approval

| # | Decision | Recommended candidate |
|---:|---|---|
| 1 | Exact signature | `input(Pointer<DynamicString>) -> boolean` |
| 2 | Advanced interface | Defer to future research; beginner only in DO022 |
| 3 | Destination semantics | Successful line replaces destination; failures preserve |
| 4 | Empty line | Success with empty destination |
| 5 | EOF | No input available -> false; destination unchanged |
| 6 | Unterminated final line | Deliver once, then EOF on next call |
| 7 | LF | Strip delimiter |
| 8 | CRLF | Strip both delimiter bytes |
| 9 | Standalone CR | Preserve as content, not a delimiter |
| 10 | Embedded NUL | Preserve as content (redirected input; strings support NUL) |
| 11 | Invalid UTF-8 | False, destination preserved, line consumed/drained, stream remains usable |
| 12 | Windows interactive console | Wide Unicode console read + UTF-16-to-UTF-8 validation |
| 13 | Redirected input | UTF-8 byte stream on POSIX and Windows |
| 14 | Maximum line | 1 MiB logical bytes |
| 15 | Over-limit | Return false, drain remainder through delimiter, destination preserved, subsequent lines usable |
| 16 | Allocation failure | False, destination preserved, consumed input not rewound; subsequent stream state documented |
| 17 | Native input error | False, destination preserved; no fatal exit for expected I/O |
| 18 | Persistent buffering | Fixed read-ahead buffer; surplus lines kept across calls; EOF state persistent |
| 19 | Status vocabulary | None; beginner boolean only in DO022 |
| 20 | Repeated calls | After EOF returns false; after recoverable error may retry once stream state is clear |

## Line semantics

`input` reads one logical line into caller-owned text:

- delimiter removed (LF or CRLF);
- content bytes must be valid UTF-8;
- empty line is success with length 0;
- EOF before any byte returns false; final unterminated nonempty line is
  delivered successfully once;
- a final empty unterminated line at EOF is indistinguishable from EOF in the
  boolean-only contract and is documented;
- no implicit newline is retained; display still adds its normal newline;
- embedded NUL and standalone CR are content.

## Buffering and failure

Persistent internal state contains a fixed read-ahead buffer, buffered bytes,
EOF flag and line/limit state. Multiple lines in one native read are preserved.
Over-limit input drains through the delimiter and leaves subsequent lines
available. Invalid UTF-8 is consumed/drained rather than silently replaced.
Allocation failure preserves the destination; console input is not generally
rewindable, so retry may not reproduce the consumed bytes.

## Windows

Interactive console input uses wide-character console APIs, validates UTF-16
surrogate pairs and converts to UTF-8. Redirected standard input is treated as a
UTF-8 byte stream. No global code-page mutation or undocumented ANSI conversion
is used. POSIX uses the process standard-input stream with UTF-8 bytes, partial
reads and EINTR handling.

## Limits

Maximum line: 1 MiB logical UTF-8 bytes. No unbounded allocation. Input is not
password/raw-keyboard/terminal-control functionality.

## Deferred alternatives

Advanced typed-status input, returned-text `input()`, owned line resources,
password input, raw keyboard input, terminal UI, automatic numeric conversion,
and borrowed input views remain deferred.

## Approval record

- [x] Owner approves exact input/saisir signature and beginner-only scope.
- [x] Owner approves replacement/empty/EOF/final-line semantics.
- [x] Owner approves LF/CRLF/standalone-CR/NUL policy.
- [x] Owner approves invalid-UTF-8 and over-limit recovery.
- [x] Owner approves 1 MiB limit, buffering and allocation-failure behavior.
- [x] Owner approves Windows interactive/redirected behavior.

Approval basis: DO022 Gate D owner answer. Later contract changes require a new
explicit checkpoint.
