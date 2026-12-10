# Security Policy

## Supported versions

E Language is pre-alpha. No release is supported for production use yet.
Security fixes are applied to the `main` branch only.

## Reporting a vulnerability

Please **do not** open a public issue for a security vulnerability.

1. Report privately through GitHub's *Report a vulnerability* feature (Security
   advisories) on the official repository.
2. Include: affected commit or version, operating system, a minimal reproducer,
   and the impact you believe it has.
3. You will receive an acknowledgement, a triage decision, and a fix timeline.

The project owner coordinates disclosure.

## Scope notes for a compiler project

Areas we explicitly care about:

- **Command injection** — the compiler will invoke C toolchains (GCC/Clang).
  External tools must be launched with argument arrays (`std::process::Command`),
  never through shell string interpolation.
- **Generated C** — generated sources must not interpolate untrusted source text
  into C in ways that break out of literals, identifiers or comments.
- **Path handling** — include paths, package paths and output paths will be
  validated before file operations.
- **Dependency policy** — the compiler currently uses only the Rust standard
  library. New dependencies require an ADR, licence review and a security
  review before merging.
- **Repository hygiene** — no credentials, tokens or local secrets in commits,
  test fixtures, documentation or CI logs.

## Security expectations for contributors

- Never commit secrets or machine-specific configuration.
- Fuzz targets and regression tests must be deterministic and must not require
  network access.
- Report suspected memory-safety issues in generated C as security-relevant,
  even though E targets native execution.
