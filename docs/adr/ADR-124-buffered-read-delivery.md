# ADR-124: Offset-based buffered read delivery

- **Status:** Accepted — DO024 Gate B
- **Date:** 2026-12-15
- **Related:** ADR-110, FILE_READ_RECOVERY_MODEL.md

## Decision

The per-resource recovery buffer advances a read offset instead of moving
retained bytes after every delivery. Compaction occurs only when needed. Beginner
reading requests up to the 64 KiB buffer size.

## Consequences

Controlled read throughput improves from 167.1 to 680.9 MiB/s while preserving
lossless recovery, transactional commit, UTF-8 boundaries, completed-byte
accuracy, EOF and allocation/native-failure behavior.
