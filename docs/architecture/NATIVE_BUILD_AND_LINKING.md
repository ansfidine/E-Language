# Native Build and Linking — DO024 Proposal

**Status:** Implemented under the approved Gate C contract (DO024).

## Pipeline

1. Validate external E declarations and ABI types.
2. Generate deterministic C17 declarations/calls and optional header includes.
3. Compile the generated translation unit and each `--c-source` input with the
   existing per-platform C17 flags.
4. Add `--native-include` and `--native-library-path` directories.
5. Link generated object, native objects and `--native-library` inputs using the
   existing toolchain, then run `build`/`run` publication behavior.

## Security

Arguments are structured arrays, never shell strings. Existing source/header
files and directories are validated; library names are restricted; NUL, control
characters, leading `-`, ambiguous values and argument injection are rejected.
No automatic download, runtime dynamic loading or arbitrary flag passthrough.

## Platform policy

Linux GCC/Clang, macOS Clang and Windows MSVC. Unix libraries use `-lNAME`;
MSVC uses `NAME.lib`. Library search paths use `-LDIR` or `/LIBPATH:DIR`.
Static-link fixtures are required; ordinary shared-library link inputs are
allowed if the platform toolchain accepts them. Missing files, symbols or
libraries fail predictably; no silent fallback.
