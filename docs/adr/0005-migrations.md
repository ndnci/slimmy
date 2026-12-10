# 0005 — Migrations: copy, verify, swap

**Status:** accepted

## Context

Adopting a directory into a store, or restoring it, moves real user data. A crash, a full disk
or a process writing into the directory at the wrong moment must never lose or mix data.

## Decision

1. At every instant a complete, verified copy exists. The original is removed only after the
   store has been compared with it byte for byte and serves the path.
2. The path never shows an empty directory in place of the data: between the two renames it
   either does not exist or is a sealed placeholder that answers "permission denied".
3. A directory in use (open files, mapped files, a working directory inside) is refused; a
   tree that changed during the copy is put back exactly as it was.
4. Every step is written to a journal before it is taken; an interrupted migration is finished
   or undone at the next start (`slimmy repair`).

## Consequences

* A migration temporarily needs the directory's size in free space.
* Busy directories are skipped and retried later; the daemon never forces.
