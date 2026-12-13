# ADR-077: `elib.file` module architecture

- **Status:** **Approved and partially implemented (DO019)**
- **Date:** 2026-12-13
- **Related:** ADR-016, ADR-058, ADR-070, ADR-074

## Decision

The canonical file module is `elib.file` with `fichier.eh`/`file.eh`, one shared
native implementation and metadata in `elib/file/module.toml`. The implemented
public operation is `ecrire`/`write(path, content) -> boolean`.

The module participates in the validated ELib registry, standard header
resolution, runtime capability selection and documentation contracts. Programs
without file imports do not emit the file runtime. Console `afficher`/`display`
remain separate from file writing.

## Pending

Opaque resource operations, file modes, reads, exists/size/end, error contract
and native C file ABI are proposed only.
