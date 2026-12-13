# ADR-111: Windows redirected input uses native byte handles

- **Status:** Accepted — DO023 Gate A/B, owner-approved architecture D05
- **Date:** 2026-12-14
- **Related:** ADR-107, STANDARD_INPUT.md

## Decision

Redirected Windows standard input is read with `ReadFile` on the native standard
input handle, not CRT `_read`. Interactive consoles continue to use
`ReadConsoleW`. POSIX continues to use `read` with EINTR handling.

## Consequences

Bytes such as `0x1A`, NUL, LF, CR and UTF-8 multibyte sequences are preserved
without text-mode translation. No process-wide CRT mode change is introduced.
CI exercises redirected byte fixtures; interactive console behavior remains
separately reviewed.
