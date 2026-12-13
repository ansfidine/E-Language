# ADR-100: Beginner and advanced ELib interface principle

- **Status:** Accepted architecture direction (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-094, BEGINNER_ADVANCED_LIBRARY_MODEL.md

## Decision

ELib may offer beginner-friendly and advanced explicit-control interfaces over
one shared runtime, with consistent UTF-8/allocation/error/resource semantics.
There are no separate language modes. Beginner APIs must not require pointers or
native handles, must not hide expected allocation failure and must not introduce
automatic ownership.

DO021 implements only the approved advanced dynamic-string API and preserves the
existing beginner file-writing interface. Future beginner text operations remain
proposals.
