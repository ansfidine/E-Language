# Modular Programming Guide (DO016)

## 1. Create a header

`calculation.eh`:

```c
@lang en;

function integer square(integer value);
function integer cube(integer value);
```

French:

```c
@lang fr;

fonction entier carre(entier valeur);
fonction entier cube(entier valeur);
```

Headers contain typed function declarations, public nominal structures and
imports. Function bodies are rejected. Header dependencies must be declared by
the header itself; implementation-only imports do not satisfy public contracts.

## 2. Implement the functions

`calculation.e`:

```c
@lang en;
#include "calculation.eh"

function integer square(integer value) {
    return value * value;
}

function integer cube(integer value) {
    return value * value * value;
}
```

The compiler associates `calculation.eh` with `calculation.e` by stem and loads
the implementation automatically.

## 3. Use the module

`main.e`:

```c
@lang en;
#include "calculation.eh"

function main() {
    display square(5);
    display cube(3);
    return 0;
}
```

Build and run from the project directory:

```bash
ec check main.e
ec build main.e
ec run main.e
```

Expected output:

```text
25
27
```

## 4. Mix French and English modules

`calcul.eh`:

```c
@lang fr;
fonction entier carre(entier nombre);
```

`main.e`:

```c
@lang en;
#include "calcul.eh"

function main() {
    display carre(5);
    return 0;
}
```

User identifiers are not translated. The English source calls the original
French name `carre`.

## 5. Use ELib memory across modules

`storage.eh`:

```c
@lang en;
function Pointer<integer> create(integer size);
```

`storage.e`:

```c
@lang en;
#include "storage.eh"
#include<memory.eh>

function Pointer<integer> create(integer size) {
    return MemoryAllocate<integer>(size);
}
```

`main.e` can import both `storage.eh` and `memory.eh`, index the returned
allocation and release it. All modules share one live-allocation registry.

## 6. Resolution rules

- Angle imports: standard ELib headers (`#include<memory.eh>`).
- Quoted imports: project-local `.eh` files, resolved relative to the importing
  file.
- Canonical paths deduplicate equivalent imports.
- Quoted paths must remain inside the root source's directory tree.
- Absolute paths and `../` escapes are rejected.
- Unsupported dependency cycles report `E-M0010` with a chain.
- Duplicate imports are idempotent.
- Module processing is dependency-first and deterministic.

## 7. Common diagnostics

| Code | Meaning |
|---|---|
| `E-M0001` | Duplicate module identity |
| `E-M0002` | Missing dependency module |
| `E-M0003` | Conflicting function declarations |
| `E-M0004` | Duplicate function definition |
| `E-M0005` | Missing implementation |
| `E-M0006` | Ambiguous imported name |
| `E-M0007` | Multiple entry points |
| `E-M0008` | Public structure in header deferred |
| `E-M0009` | Function body in header |
| `E-M0010` | Dependency cycle |
| `E-M0011` | Quoted import is not `.eh` |
| `E-M0012` | Absolute/escaping local import |
| `E-M0013` | Missing local header |
| `E-M0014` | Duplicate module identity for different files |

## 8. Current limits

- 256 project source/header files.
- 64 MiB total project source bytes.
- 16 MiB per source file.
- Import depth 64.
- Function-only public header surface.
- One implementation file per header.
- One generated C17 translation unit per executable.

These are conservative internal defaults; broader package, visibility and
manifest policies require owner approval.

## 9. Verified examples

- `examples/modular/en/calculation/`
- `examples/modular/fr/calcul/`
- `examples/modular/mixed/french_library/`
- `examples/modular/mixed/english_library/`
- `examples/modular/en/storage/`
- `examples/modular/fr/stockage/`
- `examples/modular/en/project/` (three modules, shared dependencies, private
  helper, duplicate imports)
- `examples/reference/c17/modular/`


## Public structures

```c
@lang fr;
structure Point { entier x; entier y; }
fonction Point creerPoint(entier x, entier y);
```

```c
@lang en;
struct Point { integer x; integer y; }
function Point createPoint(integer x, integer y);
```

The defining module owns the nominal identity. Importers share the same
canonical type; same-name structures in different modules remain distinct.
Implementation structures stay private.

## Collection descriptors across modules

A descriptor cannot be passed by value. Use the approved mutable-reference form:

```c
function boolean appendValue(Pointer<DynamicArray<integer>> values, integer value) {
    return ArrayAppend(values, value);
}
```

```c
fonction booleen ajouterValeur(Pointeur<TableauDynamique<entier>> valeurs, entier valeur) {
    returner TableauAjouter(valeurs, valeur);
}
```

`PointerAddress(descriptor)` may be passed to such a parameter. Descriptor
copying, by-value signatures, fields and fixed arrays remain rejected.


## DO018 executable modular references

- `examples/modular/fr/collection_stabilisee/`
- `examples/modular/en/stabilized_collection/`
- `examples/modular/mixed/stabilized_collection/` (English consumer of French module)
- `examples/modular/mixed/stabilized_collection_reverse/` (French consumer of English module)
- `examples/reference/c17/modular/stabilized_collection/`

All variants output `100` and use the same canonical collection element type.

<!-- verified-example: mod-fr -->

<!-- verified-example: mod-en -->

<!-- verified-example: mod-mixed -->

<!-- verified-example: mod-reverse -->


## DO019 file-writing modular references

- `examples/modular/fr/rapport_etudiant/`
- `examples/modular/en/student_report/`
- `examples/modular/mixed/student_report/`
- `examples/modular/mixed/student_report_reverse/`
- `examples/reference/c17/modular/student_report/`

<!-- verified-example: report-fr -->
<!-- verified-example: report-en -->
<!-- verified-example: report-mixed -->
<!-- verified-example: report-reverse -->
