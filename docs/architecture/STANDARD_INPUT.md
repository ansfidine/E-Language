# ELib Standard Input — `elib.input`

**Status:** Implemented in DO022 after explicit owner approval of the focused
Gate D contract. The beginner `saisir`/`input` line operation is available
through `saisie.eh`/`input.eh`; advanced status input remains deferred.

## Module

| Item | Value |
|---|---|
| canonical | `elib.input` |
| French header | `saisie.eh` |
| English header | `input.eh` |
| operation | `saisir` / `input` |
| runtime capability | `input`, shared string/memory internals |

Importing input headers does not expose public file operations. Importing
`texte.eh`/`string.eh` remains required for the owned destination type.

## Approved API

```text
input(Pointer<DynamicString>) -> boolean
saisir(Pointeur<TexteDynamique>) -> booleen
```

A successful call reads one logical line and replaces the destination. Any
failure leaves the destination unchanged. Input is not a file resource and does
not reuse `lire`/`read`.

## Line semantics

- LF is stripped; CRLF strips both delimiter bytes.
- A standalone CR is preserved as content.
- Empty line succeeds with length zero.
- EOF before any byte returns false; the final unterminated nonempty line is
  delivered once.
- Embedded NUL is content.
- Invalid UTF-8 returns false after the line is consumed/drained; later lines
  remain available.
- A line over 1 MiB returns false after draining through the delimiter; later
  lines remain available.
- Allocation failure returns false, preserves the destination and consumes the
  line; input is not rewound.

## Buffering and platforms

A fixed read-ahead buffer preserves surplus lines between calls, and EOF state
persists. On POSIX and redirected Windows streams, input is a UTF-8 byte stream
with EINTR handling. On an interactive Windows console, input uses wide console
APIs, validates UTF-16 surrogate pairs and converts to UTF-8 without changing
the global code page. No password, raw-keyboard, terminal-control, numeric
conversion or advanced typed-status interface is included.

## References

- Contract: `STANDARD_INPUT_CONTRACT_DO022.md`
- ADR: `ADR-106`, `ADR-107`
- Examples and tests: `compiler/cli/tests/standard_input.rs`,
  `compiler/cli/tests/input_runtime_faults.rs`,
  `tests/native/sanitizer_input.e`


## Executable examples

- `examples/en/standard_input.e` — English `input` with EOF fallback.
- `examples/fr/saisie_standard.e` — French `saisir` with EOF fallback.

<!-- verified-example: input-en -->
<!-- verified-example: input-fr -->
