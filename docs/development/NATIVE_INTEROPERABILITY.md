# Native C Interoperability — DO024

**Status:** Implemented for the approved scalar ABI. External C code is trusted
native code with full process privileges; it is not sandboxed or memory-safe.

## Syntax

English:

```c
extern "C" {
    function integer doubler(integer value);
    function long addLong(long left, long right) symbol "add_long";
    function decimal half(decimal value);
    function boolean isPositive(integer value) symbol "is_positive";
    function void notify(integer value);
}
```

French:

```c
externe "C" {
    fonction entier doubler(entier valeur);
    fonction long ajouterLong(long gauche, long droite) symbole "add_long";
    fonction decimal moitie(decimal valeur) symbole "half";
    fonction booleen estPositif(entier valeur) symbole "is_positive";
    fonction vide notifier(entier valeur) symbole "notify";
}
```

Blocks are top-level, non-empty and declaration-only. The only ABI string is
`"C"`. The optional `symbol`/`symbole` alias selects the native C symbol; the
default is the E name unchanged and case-sensitive.

## ABI

| E type | C17 type |
|---|---|
| integer | `int32_t` |
| long | `int64_t` |
| decimal | `float` |
| boolean | `bool` (`_Bool`) |
| void | `void` |

Pointers, strings, arrays, structures, unions, bitfields, callbacks, function
pointers, variadics and ownership transfer are unsupported in the initial ABI.
Native C `long`/`int` are not assumed to match E types.

## CLI

```text
ec build main.e \
  --c-source native.c \
  --native-header native.h \
  --native-include include \
  --native-library doubler \
  --native-library-path lib \
  -o program
```

`--native-header` is also accepted by `ec translate`; `ec check` validates E
declarations without native files. Arguments are structured arrays, never shell
strings. Missing files/directories, invalid library names and conflicting
headers produce controlled failures. Static libraries are supported; ordinary
shared-library link inputs are supported; runtime dynamic loading is deferred.

## Canonical references

- `examples/en/native_scalar.e`
- `examples/fr/natif_scalaire.e`
- `examples/native/scalar.h`
- `examples/native/scalar.c`
- `examples/modular/mixed/native_interop/` (French module, English consumer)
- `examples/modular/mixed/native_interop_reverse/` (English module, French consumer)
- `examples/reference/c17/native_scalar.c`

Verification: `compiler/cli/tests/native_interop.rs` and
`compiler/cli/tests/native_references.rs`.

## Semantics and trust

Arguments evaluate left-to-right exactly once; external calls are impure and
are not folded, eliminated or reordered across observable effects. The native
compiler checks generated declarations against trusted `--native-header` files.
Successful linking alone does not prove signature compatibility. External code
may corrupt memory or perform arbitrary OS operations; no ownership or memory
safety guarantee crosses the boundary.

## Negative behavior

Missing headers/sources/directories, invalid library names, conflicting headers,
missing symbols, unsupported ABI types and unapproved pointer declarations fail
predictably. See `DO024_AUDIT_DISPOSITIONS.md` and the native interoperability
tests for exact coverage.
