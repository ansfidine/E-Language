# String Ownership and Text Processing Proposal

**Status:** Proposal only. DO019 does not implement dynamic strings, string
builders, formatting or ownership transfer.

## Existing model

`texte`/`string` is immutable UTF-8 data with explicit byte length. Literals
have static lifetime. There is no mutable string storage, concatenation,
numeric formatting or owned dynamic string type.

## Future alternatives

| Model | Description | Tradeoff |
|---|---|---|
| Owned string | runtime allocation + explicit release | natural read/format results; new ownership rules |
| String view | pointer+length borrowed slice | cheap; lifetime/alias complexity |
| Caller buffer | caller provides bounded storage | predictable; verbose, partial writes |
| Hybrid | owned results + views for borrowing | expressive; needs strict lifetime rules |

## Required decisions

- Allocation/release syntax and failure behavior.
- Copy/move/reference rules; no automatic GC.
- Literal vs owned vs borrowed distinction.
- UTF-8 validation and embedded NUL policy.
- Read-result ownership and maximum file/input size.
- Numeric-to-text formatting and locale.
- Interaction with file-read and standard-input contracts.
- Whether views can escape function scope.

No automatic garbage collection, reference counting or general ownership
transfer is authorized. DO020 may propose a focused subset.
