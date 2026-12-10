# 0013 — Moving a folder in place when the disk is nearly full

**Status:** accepted. Amends [0005](./0005-migrations.md).

## Context

[ADR 0005](./0005-migrations.md) moves a folder into a store by copying all of it, verifying,
then swapping. The copy needs as much free space as the compressed store, so the volumes that
most need Slimmy cannot use it. On a 457 GB disk 97 % full, a 116 GB `target/` directory
needs tens of gigabytes free before its first byte is reclaimed.

What Slimmy moves is mostly rebuildable: dependencies, build output, caches. Losing it costs a
rebuild, not the user's work. Rebuildable does not mean free to lose, though: a rebuild can be
long, and it can need a network that is not there.

## Decision

Adoption has two modes, chosen per plan (`Plan.migration`) or in the configuration
(`compression.migration`):

* **`copy`** is ADR 0005 unchanged. The folder stays usable until the switch.
* **`in-place`** moves the folder in batches:
  1. The folder is renamed aside, and the sealed placeholder takes its path, as in the copy
     mode's swap. The folder is unavailable from here until the store serves it. It is set
     aside in the store's container, which is on the same filesystem, not next to the folder:
     a move can last hours, and a hidden folder in the project shows in `git status`.
  2. Files are imported into the store in batches (256 MiB or 4,096 files). After each batch
     the store is made durable (`fsync`), each file is checked against its source (same
     inode, length and modification time, and the store's BLAKE3 hash equal to the file's),
     and only then are the originals in the batch deleted.
  3. When the folder is empty, the store is mounted at the path, and the adoption commits.

Every file is always complete in at least one of the two places, and each batch is verified
before anything is deleted: the guarantee of ADR 0005 holds file by file instead of for the
whole folder.

* The journal has a `draining` stage. An interrupted in-place move is **finished, not
  undone**, at the next start or by `slimmy repair`. Undoing it would need the free space this
  mode exists to avoid. The times of the directories being emptied are saved first, so a
  resumed move restores them exactly.
* Free space is checked before every batch, against the reserve plus one batch. If something
  else fills the disk, the move stops, and the folder stays behind the placeholder until there
  is room again.
* Cancelling takes effect once the current folder is done: stopping halfway would leave the
  folder split between the two places. Pausing works at any point.
* `auto` (the default) picks the mode from the free space measured on the volume when the
  plan runs. It picks `copy` only when the expected store, plus a fifth for the estimate's
  error, plus the reserve, plus 5 % of the volume, all fit. The desktop application shows
  both modes, preselects the one `auto` would pick, and disables `copy` when even the store,
  its fifth and the reserve do not fit.

## Consequences

* A folder can be adopted on a nearly full disk; it needs the reserve and one batch free.
* In `in-place` mode, the folder cannot be used while it moves. A program that opens it then
  gets "permission denied", never a partial view. Busy folders are refused up front as before.
* Restoring a folder still needs room for its full size; this record does not change that.
