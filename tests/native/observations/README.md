# Non-portable runtime observations

Files here are **not** part of mandatory portable language guarantees and are
not run by the sanitizer or native test suites.

`nonportable_double_free_after_release.e` documents a platform/runtime
observation: after `MemoryFree(pointer)`, evaluating the expired pointer again
is invalid under C17. Some builds may still report `E-R0013` through the
best-effort registry, but DO015 deliberately removed this from mandatory
guarantees. Do not use this program as evidence of temporal memory safety.
