# DO024 Integration Plan

| Gate | Scope | Owner checkpoint | Status |
|---|---|---|---|
| A | Eight DO023 audit findings | Compatibility check if material | Implemented; A3 signed-zero correction in Gate C package |
| B | Runtime safety/performance consolidation | None beyond approved direction | Implemented |
| C | Native C interoperability architecture | Mandatory approval | Prepared, awaiting owner approval |
| D | Lexer/parser/semantic/HIR | Gate C approval | Blocked |
| E | Native ABI and C17 codegen | Gate C approval | Blocked |
| F | Native build/linking | Gate C approval | Blocked |
| G | Bilingual references/documentation | Gate C approval | Blocked |
| H | Cross-platform verification/benchmarks | Approved contracts only | Blocked |
| I | Final report | Independent review | Blocked |

Stage A/B is implemented. Public `extern "C"` syntax, ABI mapping, native
headers, aliases, CLI linking options and pointer/ownership decisions remain
proposals until explicit Gate C approval.
