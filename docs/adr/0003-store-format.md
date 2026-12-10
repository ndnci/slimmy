# 0003 — Store format

**Status:** accepted

## Context

Users must be able to get their files back even if Slimmy, its database or its daemon is
broken or uninstalled. A database is convenient for lookups but is a single point of failure
and is hard to read without its library.

## Decision

A store is three things:

* `log/`: checksummed JSON lines describing every change to the file tree. **Source of truth.**
* `seg/`: append-only segments of self-describing, compressed, content-addressed blocks, each
  with its BLAKE3 hash. **Source of truth.**
* `index.db`: a SQLite index for fast lookups, **derived** from the two above and rebuildable.

The format is specified in [store-format](../reference/store-format.md) and implemented
without the index in `slimmy-storage::{format, segment, log, tree}`, which is all the rescue
tool uses.

## Consequences

* A damaged or missing index is repaired by replaying the log.
* A torn write is detected (checksums) and cut off; everything before it stays valid.
* The format is versioned (`FORMAT`); a reader refuses a version it does not know.
* Writes are a little more expensive than with a database alone: each change is logged.
