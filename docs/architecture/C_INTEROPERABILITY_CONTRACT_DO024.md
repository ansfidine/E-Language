# DO024 Native C Interoperability Contract

**Status:** APPROVED by the project owner at the mandatory Gate C checkpoint.
The scalar `extern "C"` / `externe "C"` syntax, ABI mapping, header/alias policy,
CLI linking options, trust/ownership boundary, external-call semantics and IEEE
signed-zero correction are frozen for DO024 implementation.

## 1. Objective and trust boundary

Allow E source to call explicitly declared native C functions through a typed,
verifiable scalar ABI boundary. EC continues to translate E to one C17
translation unit and uses the existing native toolchain. Native C executes with
full process privileges; it can corrupt memory, terminate the process or perform
arbitrary OS operations. This is not a sandbox and is not claimed memory-safe.

## 2. Exact proposed syntax

English:

```c
extern "C" {
    function integer doubler(integer value);
    function long addLong(long left, long right);
    function decimal half(decimal value);
    function boolean isPositive(integer value) symbol "native_is_positive";
    function void notify(integer value);
}
```

French:

```c
externe "C" {
    fonction entier doubler(entier valeur);
    fonction long ajouterLong(long gauche, long droite);
    fonction decimal moitie(decimal valeur);
    fonction booleen estPositif(entier valeur) symbole "native_is_positive";
    fonction vide notifier(entier valeur);
}
```

External blocks are top-level only, non-empty and declaration-only. No function
body, local external block or nested declaration is accepted. The ABI string
must be exactly `"C"`.

## 3. ABI type mapping

| E type | C17 type | Notes |
|---|---|---|
| `entier` / `integer` | `int32_t` | fixed width |
| `long` | `int64_t` | E long; not native C `long` |
| `decimal` | `float` | IEEE binary32 |
| `boolean` / `booleen` | `bool` | C17 `_Bool`; strict true/false |
| `vide` / `void` | `void` | return only |

`double`, `byte`, `short`, `character`, `string`, owned text, file/resource
descriptors, arrays, structures, pointers, generics and unions are rejected in
the initial ABI. Integer-based boolean conventions are deferred; only C
`bool`/`_Bool` is accepted.

## 4. Pointer, string and ownership disposition

DO024 initial ABI supports **scalar values only**. Native pointer parameters and
returns, native strings, callbacks/function pointers, variadic arguments,
struct-by-value parameters/returns, unions, bitfields and vectors are deferred.
No E-owned file, string, collection or registry descriptor is exposed.

No implicit allocation, deallocation, ownership transfer, copy, GC or resource
destruction crosses the boundary. Native allocations are not releasable through
E memory operations. A future pointer ABI requires a separate approved lifetime,
mutability and trust contract.

## 5. Symbol aliases

Optional suffix:

```c
symbol "native_name"      // English
symbole "nom_natif"       // French
```

The default native symbol is the E function name unchanged (case-sensitive, not
translated). The alias must match `[A-Za-z_][A-Za-z0-9_]*`. Generated identifiers
are prefixed to avoid collisions with E/runtime names.

## 6. Header verification

`--native-header PATH` (repeatable) emits `#include "PATH"` before generated
external declarations. The C compiler checks conflicting declarations. EC does
not parse C headers or preprocess arbitrary C. Successful linking alone does not
prove signature compatibility; trusted headers or native source/ABI evidence are
required for that claim.

## 7. CLI contract

Proposed build/run options:

```text
--c-source PATH            native C source file, repeatable
--native-header PATH       generated-C include for signature checking, repeatable
--native-include DIR       native header search directory, repeatable
--native-library NAME      link NAME; Unix -lNAME, MSVC NAME.lib, repeatable
--native-library-path DIR  library search directory, repeatable
```

`ec check` validates E declarations only and rejects native build options.
`ec translate` accepts `--native-header` and emits includes/declarations but does
not compile native sources. `build`/`run` compile native sources, add include and
library paths, and link static/shared inputs.

Paths must be existing files/directories; library names are restricted to
`[A-Za-z0-9_.+-]+` with no leading `-`; NUL/control/shell metacharacters and
ambiguous values are rejected. Arguments are passed as structured arrays, never
shell strings. No dependency download, runtime dynamic loading or arbitrary
native flag passthrough.

## 8. Platform and calling convention

Linux GCC, Linux Clang, macOS Clang and Windows MSVC. Platform-default C calling
convention only; other conventions are unsupported. Library naming/object format
differences are handled by the toolchain policy, not assumed identical.

## 9. External call semantics

Arguments evaluate left-to-right exactly once. External calls are impure and
side-effecting: no constant folding, dead-call elimination or reordering across
observable effects. Return representation must match the approved mapping; no
implicit truncation/widening or pointer reinterpretation. Source locations remain
mapped. External calls may appear in expressions, loops and conditions under the
existing statement rules.

## 10. Diagnostics

Proposed semantic codes:

- `E-T0106` unsupported ABI type;
- `E-T0107` duplicate/conflicting external declaration;
- `E-T0108` invalid native symbol alias;
- `E-T0109` invalid external placement/body;
- `E-T0110` unsupported ABI string/calling convention;
- `E-T0111` unsupported pointer/string/aggregate/variadic ABI;
- `E-T0112` conflicting external signature across modules.

Proposed build codes: `E-C0011` native include/source failure, `E-C0012`
native library/name/path failure, `E-C0013` native compiler failure, `E-C0014`
native linker failure. Native compiler context is preserved where useful.

## 11. Signed-zero correction (A3)

The owner must also approve the corrected `MathPow` contract: IEEE-compatible
signed zero for a zero base with positive exponent:

- `(+0)^positive = +0`;
- `(-0)^odd positive integral = -0`;
- `(-0)^even positive integral = +0`;
- zero exponent -> `1`;
- zero base with negative exponent -> pole.

This changes the DO023 `+0` wording and requires updating implementation, tests
and fixtures after approval.

## 12. Examples

English E source:

```c
@lang en;
extern "C" {
    function integer doubler(integer value);
}
function main() {
    display doubler(21);
    return 0;
}
```

French E source:

```c
@lang fr;
externe "C" {
    fonction entier doubler(entier valeur);
}
fonction principal() {
    afficher doubler(21);
    returner 0;
}
```

Native C:

```c
#include <stdint.h>
int32_t doubler(int32_t value) {
    return value * 2;
}
```

C17 reference:

```c
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
extern int32_t doubler(int32_t value);
int main(void) {
    int32_t result = doubler(21);
    printf("%" PRId32 "\n", result);
    return 0;
}
```

Expected output: `42`.

## 13. Deferred features

C++ interop, general C header parsing, binding generation, callbacks, function
pointers, variadics, unrestricted/typed native pointers, native strings,
struct-by-value, embedded C, runtime dynamic loading, general FFI, packages,
OOP, automatic memory management and numeric text conversion remain deferred.

## 14. Approval record

- [x] Approve exact `extern "C"` / `externe "C"` block syntax and placement.
- [x] Approve type mapping and boolean policy.
- [x] Approve scalar-only/no-pointer/no-string/no-ownership ABI.
- [x] Approve symbol alias syntax.
- [x] Approve header verification strategy and limitations.
- [x] Approve CLI option names, repeatability and check/translate/build/run behavior.
- [x] Approve path/library validation and build security.
- [x] Approve default calling convention and platform matrix.
- [x] Approve external call evaluation/side-effect/optimization rules.
- [x] Approve diagnostic behavior and proposed codes.
- [x] Approve trust and ownership boundary.
- [x] Approve IEEE signed-zero correction for `MathPow`.
- [x] Approve compatibility consequences and deferred features.

Approval basis: DO024 Gate C owner answer. Later changes require a new
explicit checkpoint.
