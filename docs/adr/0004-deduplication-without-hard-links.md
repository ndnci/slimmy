# 0004 — Deduplication without hard links

**Status:** accepted

## Context

Projects contain many identical files (the same package in several `node_modules`, the same
crate in several worktrees). Hard links save the space but make the files one: writing
through one name changes the file under every other name, and permissions, owners and
timestamps become shared. That silently corrupts other projects.

## Decision

* Inside a Slimmy store, identical **blocks** are stored once (content addressing).
* Across ordinary files, Slimmy asks the kernel to **share extents** (`FIDEDUPERANGE`): the
  kernel compares the bytes again and shares them atomically; the files remain independent
  (copy-on-write) with their own metadata.
* Hard links are **never** created. Names that already share an inode (pnpm links packages
  from its store) are one file, not duplicates, and are left as they are.
* Candidates are found by size, then a partial hash, then a full BLAKE3.

## Consequences

* Cross-file deduplication needs a filesystem with extent sharing (Btrfs, XFS with reflink);
  elsewhere it is unavailable and reported as such.
* Writing to a shared file costs a copy of the written extents, like any copy-on-write data.
