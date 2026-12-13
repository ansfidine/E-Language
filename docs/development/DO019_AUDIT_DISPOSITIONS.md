# DO019 Audit Dispositions — Phase A

**Status:** All six DO018 audit findings investigated; confirmed defects corrected
or explicitly dispositioned before file implementation.

## Finding 1 — Duplicate metadata fields

**Confirmed defect; corrected.**

The parser only detected a repeated `operation` by checking a nonempty value;
all other export fields were overwritten. Field presence is now tracked
independently in a set, and every repeated export key is rejected before any
contract is published. Repeated singleton sections are rejected, while repeated
`[[exports]]` sections remain valid.

Regression tests cover every export field, identical values, zero/empty values,
whitespace differences, module/header/type duplicates, repeated singleton
sections and CRLF input. The error is deterministic and names the duplicate key.

## Finding 2 — Documentation drift prevention

**Confirmed limitation; corrected mechanism.**

Published complete programs are no longer duplicated independently. Canonical
files are listed in `tests/documentation/examples.tsv`, documentation files use
`<!-- verified-example: id -->` markers, and the test validates unique IDs,
paths, source directives, modes, project files, profiles, C17 relationships and
expected output. Malformed manifests and output mismatches have regression
tests. Contributor policy is in `EXECUTABLE_DOCUMENTATION.md`.

## Finding 3 — Authoritative metadata contracts

**Confirmed defect; corrected.**

The schema is now version 2. All mandatory module/export fields must be present
explicitly; missing fields cannot rely on zero/empty defaults. Argument contracts
are typed expressions validated by a restricted grammar, with count agreement.
Canonical identities are validated by exact component boundaries and character
sets, not string-prefix coincidence. The build validates metadata against known
semantic operation contracts for memory and collection and fails on mismatch.

Previous schema v1 lacked typed argument contracts and did not require all
fields explicitly. Both module TOMLs were migrated to v2; unknown versions are
rejected.

## Finding 4 — Collection mutation effect coverage

**Investigation completed; no additional runtime defect reproduced.**

The effect traversal is exhaustive over HIR expression variants; adding a new
variant forces a compile-time review. `E-T0075` covers direct, user-defined,
recursive and cross-module append/resize/free effects, aliases, nested member
lvalues, nested index expressions, initializers and short-circuit/compound
expressions. Safe target-index mutation and earlier-argument value evaluation
remain accepted. French/English diagnostics are tested.

Remaining limitation: the analysis is conservative and not a complete temporal
safety proof.

## Finding 5 — Heap initialization research verification

**No production policy authorized; research claims corrected.**

Raw allocation remains uninitialized. The prototype includes allocation/cleanup,
uses observable sink accumulation and dense/sparse workloads. The 1k-element
timings are below reliable resolution and are not used for model selection;
range tracking is capped and does not model unbounded interval growth. No
prototype result is a production guarantee.

## Finding 6 — Performance comparison

**Reported differences were not causal; controlled comparison performed.**

DO017 and DO018 compilers were built from exact commits in temporary build
artifacts (no extra worktree/project directory). Check/translate medians differ
by roughly 1.7–1.9%, within noise; the reported translation slowdown was not
reproduced. Generated C grew 146 bytes. Native build variance is dominated by
the native compiler. See `DO019_PERFORMANCE_COMPARISON.md`.
