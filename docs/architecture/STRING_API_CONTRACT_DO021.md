# DO021 Focused Dynamic-String API Contract

**Status:** APPROVED by the project owner in Development Order 021. The exact
signatures, query expression forms, owned-vs-owned comparison domain, display
form and edge-case decisions below are frozen for DO021 implementation.

## Module

| Item | Value |
|---|---|
| canonical module | `elib.string` |
| French header | `texte.eh` |
| English header | `string.eh` |
| owned type | `TexteDynamique` / `DynamicString` |
| canonical type identity proposal | `elib.string.dynamic-string` |
| runtime capability | `string`, shared text runtime |

Importing `string.eh`/`texte.eh` must not expose public `elib.memory` operations.
The text runtime may depend internally on allocation/registry helpers.

## Candidate exact signatures

English:

```text
StringCreate() -> DynamicString

StringAppend(
    Pointer<DynamicString>,
    string
) -> boolean

StringLength(
    DynamicString
) -> long

StringCapacity(
    DynamicString
) -> long

StringReserve(
    Pointer<DynamicString>,
    long
) -> boolean

StringClear(
    Pointer<DynamicString>
) -> void

StringFree(
    Pointer<DynamicString>
) -> void

StringCompare(
    DynamicString,
    DynamicString
) -> integer
```

French:

```text
TexteCreer() -> TexteDynamique

TexteAjouter(
    Pointeur<TexteDynamique>,
    texte
) -> booleen

TexteLongueur(
    TexteDynamique
) -> long

TexteCapacite(
    TexteDynamique
) -> long

TexteReserver(
    Pointeur<TexteDynamique>,
    long
) -> booleen

TexteVider(
    Pointeur<TexteDynamique>
) -> vide

TexteLiberer(
    Pointeur<TexteDynamique>
) -> vide

TexteComparer(
    TexteDynamique,
    TexteDynamique
) -> entier
```

`DynamicString`/`TexteDynamique` is opaque and non-copyable. The apparent
by-value length/capacity/comparison parameters are compiler-assisted,
non-owning reads of the existing descriptor, never ownership transfer.

## Decision points requiring approval

| # | Decision | Recommended candidate |
|---:|---|---|
| 1 | Creation | `StringCreate() -> DynamicString`; valid empty, zero capacity, no heap text allocation |
| 2 | Append | `StringAppend(Pointer<DynamicString>, string) -> boolean`; empty append succeeds; exact bytes; embedded NUL preserved |
| 3 | Length/capacity | `StringLength(DynamicString) -> long`, `StringCapacity(DynamicString) -> long`; non-owning query expression must be a `DynamicString` variable/identifier (optionally parenthesized), not a temporary/copy |
| 4 | Reserve | `StringReserve(Pointer<DynamicString>, long) -> boolean`; never shrinks; satisfied reserve succeeds; negative/unsupported returns false without mutation |
| 5 | Clear/free | `StringClear(Pointer<DynamicString>) -> void` keeps capacity; `StringFree(Pointer<DynamicString>) -> void` resets to valid empty; repeated valid free is a no-op |
| 6 | Compare | `StringCompare(DynamicString, DynamicString) -> integer`; unsigned-byte lexicographic order; result exactly -1/0/1; embedded NUL significant |
| 7 | Comparison operands | Owned-vs-owned only in DO021. Mixed owned/immutable and immutable/immutable comparisons are deferred to avoid unapproved overloads. |
| 8 | Query forms | Only an identifier referring to an existing `DynamicString` variable (parenthesized forms equivalent). Temporaries, owned copies and aggregate-held strings are rejected. |
| 9 | Initialization | Declarations require `StringCreate()`; no default, copy initialization, assignment-based ownership duplication or returned owned resources. |
| 10 | Mutable pointers | `Pointer<DynamicString>` parameters and local pointer aliases to a `DynamicString` variable are allowed; nested pointers, aggregate storage and pointer returns are rejected. |
| 11 | Negative reserve | Recoverable `false`, no mutation. Zero reserve is success. |
| 12 | Maximum capacity | Public counts are signed 64-bit; growth must fit `long`, `size_t` and allocator limits. Unsupported maximum/overflow returns `false`. Exact maximum is an internal checked limit, not a promise of physical availability. |
| 13 | Invalid UTF-8 append | Recoverable `false`; existing content/length/capacity/allocation identity unchanged. Valid E literals are already UTF-8. |
| 14 | Fatal vs recoverable | Allocation/UTF-8/negative/oversized reserve are recoverable; corrupted/stale/impossible descriptors are controlled fatal diagnostics. |
| 15 | Display | `display message` / `afficher message` accepts a `DynamicString` identifier query, writes exact bytes with the existing one-newline console rule, allocates nothing and does not release/transfer ownership. Temporaries/copies are rejected. |
| 16 | Empty/NUL | Empty text displays just the newline; embedded NUL is written as a byte and counts in length/comparison. |
| 17 | Aliasing | No public view exists. Immutable inputs cannot alias owned storage; query operands are evaluated before mutation; left-to-right/evaluate-once rules apply. |

## Recoverable versus fatal

Recoverable:

- allocation/reallocation/registry expansion failure;
- invalid UTF-8 append input (candidate);
- negative or unsupported reservation;
- valid closed/reset resource misuse;
- repeated valid free.

Controlled fatal (candidate codes reserved for implementation):

| Code | Meaning |
|---|---|
| `E-R0030` | corrupted dynamic-string descriptor |
| `E-R0031` | stale dynamic-string allocation identity |
| `E-R0032` | impossible dynamic-string registry invariant |
| `E-R0033` | invalid dynamic-string length/capacity state |

Null resource addresses use the existing null-dereference diagnostic. Invalid
output/mutable addresses are rejected by the compiler.

## Representation proposal

Opaque internal candidate:

```c
typedef struct {
    uint32_t magic;
    uint32_t state;
    uint64_t allocation_identity;
    int64_t length;
    int64_t capacity;
    char *storage; /* private; never exposed to E */
} ec_dynamic_string;
```

The exact layout is not approved as an external ABI. Storage ownership is
validated through an allocation identity/registry, not merely a non-null pointer.

## Semantics

- Creation is allocation-free: length 0, capacity 0, no storage.
- Empty and cleared strings share logical behavior; cleared strings retain
  capacity.
- Growth is checked geometric; all arithmetic is checked.
- Append validates input UTF-8, preserves embedded NULs, checks
  length+input and capacity+terminator, and commits only after successful
  allocation/registry preparation.
- On failure, original bytes, length, capacity, allocation identity and state
  remain unchanged.
- Reserve never reduces capacity; a satisfied reserve succeeds.
- Clear sets length 0 but keeps storage/capacity; it is not secure erasure.
- Free releases storage and resets to valid empty; repeated valid free is safe.
- Compare is unsigned-byte lexicographic, case-sensitive, locale-independent,
  no Unicode normalization; returns -1/0/1.
- Display uses explicit length, preserves embedded NULs and appends the normal
  console newline.

## Examples (candidate; not yet implemented)

English:

```c
@lang en;
#include<string.eh>

function main() {
    define DynamicString message = StringCreate();
    if (not StringAppend(PointerAddress(message), "Bonjour") or
        not StringAppend(PointerAddress(message), " Easy C")) {
        StringFree(PointerAddress(message));
        return 1;
    }
    display message;
    display StringLength(message);
    StringFree(PointerAddress(message));
    return 0;
}
```

French:

```c
@lang fr;
#inclure<texte.eh>

fonction principal() {
    definir TexteDynamique message = TexteCreer();
    si (non TexteAjouter(PointeurAdresse(message), "Bonjour") ou
        non TexteAjouter(PointeurAdresse(message), " Easy C")) {
        TexteLiberer(PointeurAdresse(message));
        returner 1;
    }
    afficher message;
    afficher TexteLongueur(message);
    TexteLiberer(PointeurAdresse(message));
    returner 0;
}
```

## Explicitly deferred

Borrowed public views, automatic conversion between immutable/owned text,
runtime concatenation syntax, Unicode indexing/graphemes/normalization,
locale collation and general formatting. DO022 adds separate approved file
reading, standard-input and non-owning writer-source operations; general FFI and
package/OOP features remain deferred.

## Approval record

- [x] Owner approves all candidate signatures and edge-case decisions above.
- [x] Owner approves the comparison operand restriction to owned-vs-owned.
- [x] Owner approves direct display of a `DynamicString` identifier.
- [x] Owner approves fatal codes `E-R0030`–`E-R0033`.

Approval basis: Development Order 021, owner answer to the focused Gate B
decision package. The implementation must follow this contract; later changes
require a new explicit checkpoint.
