# ELib String Library — `elib.string`

**Status:** Implemented in DO021 after explicit owner approval of the focused
contract. `StringCreate`, append, length, capacity, reserve, clear, free,
compare and direct display are available through `texte.eh`/`string.eh`.

## Module

| Item | Value |
|---|---|
| canonical | `elib.string` |
| French header | `texte.eh` |
| English header | `string.eh` |
| owned type | `TexteDynamique` / `DynamicString` |
| canonical type identity | `elib.string.dynamic-string` |
| runtime capability | `string`, one shared text runtime |

`ecrire`/`write` and `elib.file` remain separate. Importing `texte.eh`/
`string.eh` must not expose public memory operations; importing `memory.eh`
must not expose public text operations.

## Text layers

| Layer | Status |
|---|---|
| Immutable `texte`/`string` | Existing, preserved |
| Owned `TexteDynamique`/`DynamicString` | Candidate, pending signature approval |
| Borrowed views | Architecture research only |

Immutable strings remain the default for literals, parameters, display and
file paths. Owned strings add explicit capacity/mutation but do not replace
immutable strings.

## Candidate operations

| Français | English | Candidate contract |
|---|---|---|
| `TexteCreer` | `StringCreate` | `() -> DynamicString` |
| `TexteAjouter` | `StringAppend` | `(Pointer<DynamicString>, string) -> boolean` |
| `TexteLongueur` | `StringLength` | `(DynamicString) -> long` |
| `TexteCapacite` | `StringCapacity` | `(DynamicString) -> long` |
| `TexteReserver` | `StringReserve` | `(Pointer<DynamicString>, long) -> boolean` |
| `TexteVider` | `StringClear` | `(Pointer<DynamicString>) -> void` |
| `TexteLiberer` | `StringFree` | `(Pointer<DynamicString>) -> void` |
| `TexteComparer` | `StringCompare` | `(DynamicString, DynamicString) -> integer` |

The exact contract, query expression forms, comparison domain and edge cases
are frozen in `STRING_API_CONTRACT_DO021.md` and were approved at the mandatory
Gate B checkpoint.

## Representation and ownership

The descriptor is opaque and non-copyable. Candidate fields include magic,
state, allocation identity, length, capacity and private storage. Native storage
is never exposed as an unrestricted E pointer. Creation is allocation-free with
length/capacity zero. Growth is explicit and checked; release is explicit.
Aggregates, by-value transfers, nested pointers, copying and automatic
destruction are prohibited.

The runtime reuses the validated allocation/registry infrastructure where
possible rather than creating a second allocator. Registry records store base,
capacity, authoritative logical length and owner descriptor address. Read-only
and mutating operations require registry length and owner agreement with the
descriptor, so a corrupt in-range length or copied owning descriptor cannot
expose uninitialized capacity. A stale allocation identity or corrupted
length/capacity pair is a controlled fatal invariant; allocation failure is
recoverable and preserves the original content.

## UTF-8 and NUL

All logical content is valid UTF-8. Embedded NUL bytes are valid content and
participate in length, comparison and display. All operations use explicit byte
lengths, never `strlen` or NUL-terminated comparison as authority. The internal
terminator, if maintained, is outside logical length/capacity.

## Display

Direct display of a `DynamicString` identifier is approved at the architecture
level: non-owning, length-aware, no temporary immutable allocation, no ownership
transfer, no truncation at embedded NUL. Exact accepted expression forms remain
part of the focused checkpoint.

## Diagnostics

Candidate fatal codes: `E-R0030` corrupted descriptor, `E-R0031` stale allocation
identity, `E-R0032` registry invariant, `E-R0033` invalid length/capacity.
Allocation/UTF-8/reservation failures are recoverable. Debug leak reporting will
reuse the file/memory diagnostic style without reporting allocation-free empty
strings.

## Internal replacement helper

The file-reading beginner path uses an internal transactional helper that adopts
a fully staged owned string into the caller destination after successful read
and close. It does not expose storage, copy ownership or change public string
operations. On any failure the staged resource is freed and the destination
remains unchanged.

## Deferred

Borrowed views, automatic conversions, runtime concatenation, Unicode indexing/
grapheme segmentation, normalization, locale collation, formatting, FFI exposure
and a stable external ABI. DO022 provides separate file-reading and standard-
input operations that use owned text destinations, plus non-owning dynamic-text
sources for file writing.

<!-- verified-example: string-en -->
<!-- verified-example: string-fr -->
<!-- verified-example: reserve-en -->
<!-- verified-example: reserve-fr -->
<!-- verified-example: compare-en -->
<!-- verified-example: compare-fr -->
<!-- verified-example: utf8-en -->
<!-- verified-example: utf8-fr -->
<!-- verified-example: nul-en -->
<!-- verified-example: nul-fr -->
<!-- verified-example: reset-en -->
<!-- verified-example: reset-fr -->

<!-- verified-example: combined-en -->
<!-- verified-example: combined-fr -->
