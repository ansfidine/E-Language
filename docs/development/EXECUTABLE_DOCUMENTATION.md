# Executable Documentation Verification

**Status:** Implemented and hardened through DO020. Every complete official
example is either executed through `tests/documentation/examples.tsv`, compiled
as a strict C17 reference, or explicitly classified as a fragment/proposal
below. The runner validates markers in both directions, canonical containment
and filesystem artifacts.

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
| file-fr | FILE_LIBRARY.md | runnable | `examples/fr/ecriture_fichier.e` | `Fichier enregistre.` |
| file-en | FILE_LIBRARY.md | runnable | `examples/en/file_writing.e` | `File saved.` |
| resources-fr/en | FILE_LIBRARY.md | runnable | `examples/fr/fichiers_ressources.e`, `examples/en/file_resources.e` | 14 |
| append-fr/en | FILE_LIBRARY.md | runnable | `examples/fr/ajout_fichier.e`, `examples/en/file_append.e` | 14 |
| queries-fr/en | FILE_LIBRARY.md | runnable | `examples/fr/interrogations_fichier.e`, `examples/en/file_queries.e` | 5 |
| report-fr/en/mixed/reverse | MODULAR_PROGRAMMING.md | multi-file | DO019 file-writing projects | success text |
| resources-mixed/reverse | MODULAR_PROGRAMMING.md | multi-file | DO020 file-resource projects | 14 |
| string-en/fr | STRING_LIBRARY.md | runnable | DO021 owned-text examples | `Bonjour Easy C` / 14 |
| reserve/compare/utf8/nul/reset pairs | STRING_LIBRARY.md | runnable | DO021 UTF-8/capacity examples | exact bytes |
| strings-mixed/reverse | MODULAR_PROGRAMMING.md | multi-file | DO021 mixed text projects | 14 |
| combined-en/fr | STRING_LIBRARY.md | runnable | DO021 combined ELib examples | 14/3/8 + artifact |
| read-en/fr, advanced-read-en/fr | FILE_LIBRARY.md | runnable | DO022 reading examples | `Bonjour Easy C` / 14 |
| read-mixed/reverse | MODULAR_PROGRAMMING.md | multi-file | DO022 reading modules | 14 |
| input-en/fr | STANDARD_INPUT.md | runnable | DO022 input EOF fallback examples | no-input text |
| dynamic-write-en/fr | FILE_LIBRARY.md | runnable | DO022 owned-text writing examples | 8 + exact artifacts |
| math-basic/geometry/trig/advanced-en/fr | MATH_LIBRARY.md | runnable | DO023 mathematical examples | exact stable values |
| math-mixed/reverse | MODULAR_PROGRAMMING.md | multi-file | DO023 bilingual math modules | 9 / 16 |
| math-contract-en/fr/advanced | MATH_API_CONTRACT_DO023.md | runnable | DO024 architecture-contract examples | 12/3/3/pi or 9 |

C17 relationships are recorded in the manifest and compiled/executed by
`compiler/cli/tests/c17_references.rs`. Mathematical references link the C17 math
library where required. Native interoperability references are executable
sources linked with their controlled native C fixtures and are verified by
`native_references.rs` and `native_interop.rs`; they are not duplicated as
unverified markdown programs.

## Manifest columns

`id`, documentation path, classification, mode, root source, complete project
files, exact stdout, diagnostic code, C17 reference, C17 reason, execution
profiles, artifact contracts and input fixtures. Complete architecture-contract
examples use canonical manifest sources rather than duplicated unexecuted code.
The current suite has 63 entries. Standard-input examples run
with an empty stream and verify the documented EOF behavior. Input fixtures use
`repository_source=working_target` mappings and are copied into the temporary
working directory before execution. Empty/absent C17 requires an explicit reason.
Runnable/multi-file entries require execution profiles.

Artifact contracts are semicolon-separated and support:

```text
path=bytes:HEX     exact bytes (no line-ending normalization)
path=empty         zero-byte regular file
path=absent        path must not exist
path=length:N      exact byte length
```

Artifacts are checked inside the temporary execution directory before cleanup.
A missing file, wrong bytes, extra newline, nonempty empty file, changed UTF-8
sequence, unexpected existing file or escaping/symlinked path fails the test.
Only process stdout may normalize Windows CRLF; artifact bytes never do.

## Marker and containment rules

The authoritative scan scope is `docs/**/*.md` plus `README.md`, explicitly
excluding `target`, `.git`, `node_modules` and `vendor`. Markers inside fenced
code blocks are illustrative and ignored.

A marker must be exactly `<!-- verified-example: id -->`. Unknown, orphaned,
duplicate, malformed, wrong-document and missing markers are rejected. Every
manifest entry must have one marker in its declared documentation file.

Manifest paths are repository-relative. Absolute paths, drive-qualified paths,
UNC paths, backslashes, `.`/`..` components, symlink escapes and wrong
file/directory kinds are rejected after canonicalization and component-aware
containment. This is documentation containment, not a runtime filesystem sandbox.

## Contributor procedure

1. Add or reuse a canonical tested source file under `examples/`.
2. Add its C17 equivalent where applicable.
3. Add one manifest row with complete file lists, exact output and artifact
   contracts for every generated file.
4. Add `<!-- verified-example: id -->` to the documentation page.
5. Run `cargo test -p ec-cli --test documentation_examples`.
6. Do not paste a second independently maintained complete program into the
   documentation.

## Explicitly non-executable material

- API signature tables and grammar fragments are illustrative.
- Header/prototype fragments require a complete implementation project.
- Diagnostic examples are fragments unless a test states an expected code.
- C interoperability examples remain proposed future syntax. File-library,
  file-reading, standard-input and dynamic-text-writing examples are executable
  and manifest-owned.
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
