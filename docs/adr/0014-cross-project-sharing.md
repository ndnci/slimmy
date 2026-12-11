# 0014 — Sharing content across projects on volumes without extent sharing

**Status:** deferred between unrelated projects. Superseded for the worktrees of one Git
repository by [0015](./0015-shared-stores-for-worktrees.md).

## Context

Each managed folder has its own store ([ADR 0003](./0003-store-format.md)), served by its own
`slimmy-fs` process, which locks it. Identical blocks are stored once inside a store, but two
projects that hold the same package each keep a copy. On Btrfs and XFS, extent sharing
([ADR 0004](./0004-deduplication-without-hard-links.md)) already shares identical files
across projects; on ext4 and the other filesystems without it, nothing does.

Removing that duplication means one store per volume that several folders draw from. The
format can already express it: a store whose tree holds one top-level folder per managed
folder. The cost is in everything around it:

* One process must serve several mount points of the same store and add or remove them at run
  time, because a store opened by two processes would have two writers on one log.
* Adopting a folder must write through that running process instead of opening the store, and
  a crash in the middle must leave a subtree that recovery can find and remove.
* Restoring one folder must leave its blocks behind until a compaction that sees every other
  folder's tree, so compaction becomes a volume-wide operation.
* A damaged store loses every project on the volume instead of one.

## Measurement

Before deciding, the duplication was measured on one developer machine, read-only: every
regular file of at least 4 KiB in the regenerable folders of the projects under one directory,
grouped by size and then by content hash, inodes already shared counted once. Copies inside
one project are not counted, since a store already shares them.

| Folder | Size | Identical across projects |
|---|---|---|
| `target` (Rust) | 68.4 GiB | 0.05 GiB |
| `node_modules` | 15.8 GiB | 3.97 GiB |
| `.next` | 5.7 GiB | 0.03 GiB |
| `vendor` (Composer) | 0.8 GiB | 0.22 GiB |
| all, including `build`, `dist`, `.venv` | 91.2 GiB | 4.28 GiB |

This is one machine and file-level matching; it measures nothing about other machines. It does
show where the weight is. Build output is specific to each project (its own paths, features
and profiles end up in the files), so it barely repeats across projects; downloaded packages
do. And the package managers that hold most of those packages already share them through a
global store or cache when asked to: pnpm, Yarn 2+ (`enableGlobalCache`, offered by
`slimmy tune`), Bun, uv, Composer, Go modules and Gradle.

## Decision

Slimmy does not build a shared store per volume for now. Space taken by duplicates across
projects is addressed where it comes from:

* package managers' own sharing, offered as tool settings with apply and undo
  (`[[adapter.tuning]]`, `slimmy tune`);
* extent sharing where the filesystem supports it;
* compression of each project's folders, and the user's choice to delete rebuildable content.

Build output, where most of the space was measured, gains from compression, from the tool's
settings (Cargo debug information) and from removing what is rebuildable, not from sharing.

## When to revisit

* The same measurement on other machines shows duplicates across projects that the tools'
  own sharing cannot remove, in a share worth the volume-wide risk (several gigabytes and a
  significant part of the managed size, after compression).
* `slimmy-fs` gains the ability to serve several mount points from one process for other
  reasons, which would remove most of the cost above.

## Consequences

* On ext4, `node_modules` folders installed by npm keep one copy per project; the way to share
  them is a package manager that shares (pnpm, Yarn's global cache, Bun).
* The failure of one store still affects one folder only.
