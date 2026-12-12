# Dynamic Arrays and Extended Memory — DO017

**Status:** Restricted subset with stable DO018 contracts. Nonzero capacity
creation, pointer-valued elements, nested arrays, stable element addresses and
deep-copy semantics remain pending owner decisions.

## 1. Collection module

Dynamic arrays require an explicit standard import:

```c
#inclure<collection.eh>
```

```c
#include<collection.eh>
```

Canonical module identity: `elib.collection`. The collection names and
descriptor type spellings are generated from `elib/collection/module.toml` and
remain library API names, never lexer keywords.

| French | English |
|---|---|
| `TableauDynamique<T>` | `DynamicArray<T>` |
| `TableauCreer<T>` | `ArrayCreate<T>` |
| `TableauAjouter` | `ArrayAppend` |
| `TableauTaille` | `ArrayLength` |
| `TableauCapacite` | `ArrayCapacity` |
| `TableauRedimensionner` | `ArrayResize` |
| `TableauLiberer` | `ArrayFree` |

## 2. Descriptor

A descriptor contains a typed data pointer, logical length and allocated
capacity. Required invariant: `0 <= length <= capacity`. Capacity zero means
length zero and no backing allocation. Elements below logical length are
initialized by append or resize. Descriptor fields are not source-accessible.

`DynamicArray<T>` is a restricted nominal family interned per canonical element
type. It is not a general user-defined generic.

## 3. Creation and growth

- `ArrayCreate<T>(0)` creates an empty descriptor without allocation.
- Nonzero initial capacity is rejected pending an approved failure contract.
- Append and resize grow capacity geometrically (doubling internally).
- Capacity and byte-size arithmetic are checked.
- Failure preserves descriptor data pointer, length, capacity and contents.
- Length increases only after successful storage or initialization.
- Release requires explicit mutable access and resets the descriptor.

## 4. Stable query, resize and release rules

`ArrayLength(numbers)` and `ArrayCapacity(numbers)` are non-copying queries
returning signed 64-bit `long`. They accept a descriptor variable or a
dereferenced typed descriptor pointer; arbitrary by-value descriptor expressions
are rejected.

`ArrayResize(PointerAddress(numbers), length, fill)` returns boolean. The fill
expression is evaluated exactly once whether the operation grows, shrinks or
needs no capacity change. Growing initializes every newly exposed element with
the fill value; shrinking retains capacity and does not release element
resources. Failure preserves the descriptor.

`ArrayFree(PointerAddress(numbers))` returns void and resets data to null,
length to zero and capacity to zero. Releasing the valid empty/released
descriptor again is a no-op, and the descriptor may be reused through append or
resize. This does not make stale descriptor pointers valid.

## 5. Mutable access and copying restrictions

```c
TableauAjouter(PointeurAdresse(nombres), 10);
```

```c
ArrayAppend(PointerAddress(numbers), 10);
```

A typed pointer to a descriptor is the restricted mutable-reference mechanism:

```c
fonction booleen ajouter(Pointeur<TableauDynamique<entier>> valeurs, entier valeur);
```

```c
function boolean appendValue(Pointer<DynamicArray<integer>> values, integer value);
```

Descriptors cannot be copied, passed or returned by value, stored in fields or
fixed arrays, produced by memory copy/fill, or addressed as persistent element
storage. Pointer-valued elements and pointer-containing structures are rejected
initially. Release does not recursively release elements.

## 6. Bounds and evaluation order

Indexing checks the logical length in debug and release. The index is evaluated
exactly once. Writing beyond logical length does not implicitly append.
Growth or release during evaluation is covered by the conservative effect
analysis. Persistent element addresses are not promised.

## 7. Example

French:

```c
@lang fr;
#inclure<collection.eh>

fonction principal() {
    definir TableauDynamique<entier> nombres = TableauCreer<entier>(0);
    definir entier i = 0;
    tantque (i < 3) {
        si (non TableauAjouter(PointeurAdresse(nombres), i * 10)) {
            TableauLiberer(PointeurAdresse(nombres));
            returner 1;
        }
        i = i + 1;
    }
    definir long position = 0;
    tantque (position < TableauTaille(nombres)) {
        afficher nombres[position];
        position = position + 1;
    }
    TableauLiberer(PointeurAdresse(nombres));
    returner 0;
}
```

English:

```c
@lang en;
#include<collection.eh>

function main() {
    define DynamicArray<integer> numbers = ArrayCreate<integer>(0);
    define integer i = 0;
    while (i < 3) {
        if (not ArrayAppend(PointerAddress(numbers), i * 10)) {
            ArrayFree(PointerAddress(numbers));
            return 1;
        }
        i = i + 1;
    }
    define long position = 0;
    while (position < ArrayLength(numbers)) {
        display numbers[position];
        position = position + 1;
    }
    ArrayFree(PointerAddress(numbers));
    return 0;
}
```

Traditional C17 equivalent (pedagogical, not generated code):

```c
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int32_t *data;
    size_t length;
    size_t capacity;
} DynamicArray;

static bool array_append(DynamicArray *array, int32_t value) {
    if (array->length == array->capacity) {
        size_t capacity = array->capacity == 0 ? 1 : array->capacity * 2;
        int32_t *data = realloc(array->data, capacity * sizeof(int32_t));
        if (data == NULL) return false;
        array->data = data;
        array->capacity = capacity;
    }
    array->data[array->length++] = value;
    return true;
}

int main(void) {
    DynamicArray numbers = {0};
    for (int32_t i = 0; i < 3; i++) {
        if (!array_append(&numbers, i * 10)) {
            free(numbers.data);
            return 1;
        }
    }
    for (size_t i = 0; i < numbers.length; i++) {
        printf("%d\n", numbers.data[i]);
    }
    free(numbers.data);
    return 0;
}
```

Expected output:

```text
0
10
20
```

## 8. Extended memory operations

`elib.memory` also provides:

```c
MemoireTaille(pointeur);                       // long, registered bytes
MemoireCopier(destination, dOffset, source, sOffset, count);
MemoireDeplacer(destination, dOffset, source, sOffset, count);
MemoireRemplir(destination, offset, count, valeur);
```

```c
MemorySize(pointer);
MemoryCopy(destination, destinationOffset, source, sourceOffset, count);
MemoryMove(destination, destinationOffset, source, sourceOffset, count);
MemoryFill(destination, offset, count, value);
```

Copy/move use typed element counts and exact registered bases. Copy rejects
overlap; move permits it. Fill assigns a typed value; it is not byte-pattern
filling. Negative/out-of-range offsets and counts, type/layout mismatches,
overlap violations, null size queries and unrepresentable sizes produce
controlled runtime diagnostics. Zero-count operations validate their ranges and
perform no modification. Pointer-containing aggregate copy/fill elements and
dynamic-array descriptors are rejected initially.

Initialization is still the programmer's responsibility for direct heap element
reads: allocation produces uninitialized storage. `MemoryFill`, `MemoryCopy` and
`MemoryMove` do not add a general initialization tracker.

## 9. Deferred

General user generics, nested dynamic arrays, pointer-valued elements, stable
element addresses, descriptor fields in aggregates, deep copy/move semantics,
nonzero-capacity creation contract, exact public signatures, zero-count/null
contracts and initialization guarantees remain pending.
