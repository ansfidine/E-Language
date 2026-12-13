# Executable Documentation Verification

**Status:** Implemented in DO018. Every complete official example is either
executed by `compiler/cli/tests/documentation_examples.rs` through
`tests/documentation/examples.tsv`, compiled as a strict C17 reference, or
explicitly classified as a fragment/proposal below.

## Classifications

| Class | Meaning | Verification |
|---|---|---|
| Complete runnable | One source file, expected output | Manifest, debug/release where recorded |
| Complete compile-only | Complete source checked without execution | `ec check` |
| Multi-file project | Root `.e` resolves tested project files | Manifest |
| Intentional diagnostic | Expected diagnostic code | Manifest / unit test |
| Illustrative fragment | Incomplete syntax/API fragment | Not executed; labeled |
| Proposed future syntax | Not implemented | Not executed; labeled |

## Verified examples

| Identifier | Documentation | Class | Files | Expected |
|---|---|---|---|---|
| calc-fr | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/fr/calcul/` | 25/27 |
| calc-en | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/en/calculation/` | 25/27 |
| dyn-fr | DYNAMIC_ARRAYS.md | runnable | `examples/fr/collection_stabilisee.e` | 5/10/20/35/40/50/100/100/100/455/0 |
| dyn-en | DYNAMIC_ARRAYS.md | runnable | `examples/en/stabilized_collection.e` | same numeric output |
| mem-fr | MEMORY_SAFETY.md | runnable | `examples/fr/memoire_stabilisee.e` | 20/99/10/10/50/10 |
| mem-en | MEMORY_SAFETY.md | runnable | `examples/en/stabilized_memory.e` | same numeric output |
| mod-fr | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/fr/collection_stabilisee/` | 100 |
| mod-en | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/en/stabilized_collection/` | 100 |
| mod-mixed | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/mixed/stabilized_collection/` | 100 |
| mod-reverse | MODULAR_PROGRAMMING.md | multi-file | `examples/modular/mixed/stabilized_collection_reverse/` | 100 |

C17 relationships are recorded in the manifest and compiled/executed by
`compiler/cli/tests/c17_references.rs`.

## Manifest columns

`id`, documentation path, classification, mode, root source, complete project
files, exact stdout, diagnostic code, C17 reference, C17 reason, execution
profiles. Empty/absent C17 requires an explicit reason. Runnable/multi-file
entries require debug/release profiles.

## Contributor procedure

1. Add or reuse a canonical tested source file under `examples/`.
2. Add its C17 equivalent where applicable.
3. Add one manifest row with complete file lists and exact output.
4. Add `<!-- verified-example: id -->` to the documentation page.
5. Run `cargo test -p ec-cli --test documentation_examples`.
6. Do not paste a second independently maintained complete program into the
   documentation.

## Explicitly non-executable material

- API signature tables and grammar fragments are illustrative.
- Header/prototype fragments require a complete implementation project.
- Diagnostic examples are fragments unless a test states an expected code.
- C interoperability examples remain proposed future syntax. DO019 file-library
  examples are executable and manifest-owned; advanced file-resource examples
  remain proposed.
- README snippets are summaries; complete tested sources are the files above.

## Policy

Prefer repository source files over duplicated documentation code. If a code
block is embedded directly, it must match a tested file or be explicitly labeled
as a fragment/proposal. Output comparisons normalize Windows CRLF only, never
meaningful content.

## Calculation walkthrough link integrity

The calculation guide links directly to all three canonical French source files,
all three English source files, and the three handwritten traditional C17 files.
These links are checked against the executable manifest, not merely checked for
existence. Replacing a source link with an unrelated existing file causes CI to
fail. The actual C17 calculation reference is compiled and run by
`compiler/cli/tests/c17_references.rs`.

Do not duplicate the complete calculation programs in the guide. If another
complete walkthrough is added, give it an authoritative source association and
an integrity test before claiming it is verified.
