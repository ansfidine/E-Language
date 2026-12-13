# ADR-093: DO020 API ratification and checkpoint governance

- **Status:** Accepted (DO021)
- **Date:** 2026-12-13
- **Related:** ADR-083–090, `FILE_API_CONTRACT_DO020.md`

## Decision

The project owner ratifies all ten DO020 advanced file contracts: the six
English and six French signatures, opaque `File`/`Fichier`, restricted
`FileMode`/`ModeFichier` and `FileStatus`/`StatutFichier`, the ten status
constants, status `==`/`!=`, typed output addresses and verified non-owning
pointer parameters. Integer conversion, implicit truthiness and arbitrary
resource construction remain prohibited.

DO020 implemented the contract before explicit focused ratification. This is
recorded as a historical governance defect rather than rewritten as prior
approval.

Future owner approval checkpoints are binding execution boundaries. A proposed
signature, recommended candidate or architectural direction is not authorization
to implement a permanent public contract. Work must pause at the checkpoint
until explicit approval is recorded.

## Consequences

The DO020 public contract is stable. DO021 may build on it. The original DO020
report and audit history retain their pre-ratification status; the ratification
is appended.
