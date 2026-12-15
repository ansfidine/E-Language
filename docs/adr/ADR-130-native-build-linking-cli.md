# ADR-130: Native build/link CLI and security

- **Status:** Proposed — pending Gate C owner approval (DO024)
- **Date:** 2026-12-15
- **Related:** NATIVE_BUILD_AND_LINKING.md

## Proposal

Add repeatable `--c-source`, `--native-header`, `--native-include`,
`--native-library` and `--native-library-path` options for build/run; translate
accepts native headers. Paths must exist; library names are restricted; all
arguments are structured arrays with no shell construction. Static linking and
ordinary shared-library link inputs are supported; runtime dynamic loading and
arbitrary flag passthrough are deferred.
