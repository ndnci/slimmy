# Transparent compression

Transparent means the folder stays where it is and every program reads and writes it as
before. Only the space it takes on disk changes. Slimmy uses one of two methods, depending on
the filesystem ([backends](./backends.md)):

* **The filesystem's own compression** where it has one (Btrfs, NTFS). Slimmy marks the folder
  so that new files are compressed as they are written, and recompresses the files already
  there. Nothing is moved. These backends are experimental: they are used only when
  `compression.experimental_backends` is on.
* **A Slimmy store** everywhere else on Linux (ext4, XFS and others). The folder's files are
  moved into a compressed store, and the store is served back at the same path through FUSE.

## How a folder becomes a store

Moving a folder into a store — *adopting* it — is announced step by step in a journal on disk
before each step is taken. It works in one of two ways.

**Copy first** (`copy`) copies the whole folder, verifies it, then swaps
([ADR 0005](../adr/0005-migrations.md)):

1. **Check.** The folder must be yours, idle, not protected, not a Git repository, not a mount
   point, and on a local, writable volume with FUSE. There must be enough free space for the
   store, a fifth more for the estimate's error, and a reserve (1 % of the volume, between
   64 MiB and 2 GiB).
2. **Copy** every file, directory, symbolic link, permission, timestamp and extended attribute
   into a new store on the same volume. A file that changes while it is copied aborts the
   adoption. The folder stays usable meanwhile.
3. **Verify** the store against the original, byte for byte.
4. **Swap.** The original is renamed aside, into the store's own folder on the same volume
   (out of the project, so Git and editors never see it), and the store is mounted at the path. Between the
   two renames the path either does not exist or is a sealed placeholder that answers
   "permission denied": a program never sees an empty folder where its files should be.
5. **Commit.** The set-aside original is removed. The saving reported is the difference
   measured on disk.

**Space-saving** (`in-place`) needs only the reserve and 256 MiB free
([ADR 0013](../adr/0013-in-place-migration.md)):

1. **Check**, as above, except for the free space.
2. **Set aside.** The folder is renamed into the store's own folder (out of the project) and
   the sealed placeholder takes its path. The folder is unavailable from here until step 4,
   which takes a while for a large folder: deleting it may be the better choice for build
   output, see [Deleting rebuildable content](./projects.md#deleting-rebuildable-content).
3. **Move in batches** of 256 MiB or 4,096 files. Each batch is written to the store, made
   durable and compared with the original files (BLAKE3) before those are deleted, so space is
   freed as the move goes. Every file is always complete in one of the two places.
4. **Serve and commit.** The store is mounted at the path.

`compression.migration` chooses: `auto` (the default) is the space-saving move, since the point
is to free space and a copy first takes as much again; both are equally safe. The desktop
application shows the choice before it starts, recommends space-saving, and disables the copy
when it would not fit.

A crash, a power cut or a kill at any step is handled when Slimmy next starts (or by
`slimmy repair`). A copy that had not committed is undone, and one that had is finished. A
space-saving move is always finished, since undoing it would need the space it avoids; if its
set-aside original was deleted by hand in the meantime, a folder its tools rebuild is dropped
instead (store and placeholder), since a half build cache is worse than none.
Cancelling a copy removes the partial store at once. Cancelling a space-saving move takes
effect when the folder in progress is done.

## The store

A store keeps each file as a list of fixed-size blocks (`compression.block_size_kib`, 128 KiB
by default). Each block is:

* **hashed** with BLAKE3; a block identical to one already in the store is stored only once;
* **compressed** with zstd (or lz4, or not at all: `compression.codec`); a block that does not
  shrink by at least `compression.min_gain_percent` (5 %) is stored raw;
* **checked** against its hash every time it is read. A damaged block is an error, never
  silently wrong data.

The level depends on how active the folder was when it was adopted: `level_hot` (1),
`level_warm` (3) or `level_cold` (9), on zstd's scale of 1 to 19. Higher levels cost more CPU
when writing; reading speed barely changes. The level is chosen once, at adoption; a store is
not recompressed later.

Each mounted store keeps a cache of decompressed blocks bounded by `compression.cache_mib`
(64 MiB). The [store format](../reference/store-format.md) is documented, and
[`slimmy-rescue`](./recovery.md) can read it without Slimmy.

## Worktrees share a store

The same folder in the worktrees of one Git repository, such as the `target` of each branch
checked out with `git worktree add`, or of each coding agent working in parallel, shares one
store. What the worktrees have in common, mostly compiled dependencies, is kept once. Measured
on two worktrees of ripgrep, one shared store took a quarter less space than two stores of
their own (36 % less without Cargo's `incremental/`); every further worktree saves about as
much again. See [ADR 0015](../adr/0015-shared-stores-for-worktrees.md) for the measurement and
its limits.

* One `slimmy-fs` process serves every worktree of the group. Moving a worktree's folder in or
  out, verifying or compacting the store leaves the other worktrees mounted and usable.
* Only the same folder is grouped: `target` with `target`, `node_modules` with `node_modules`.
* A restored worktree's folder leaves the store, and the blocks only it used come back.
* Turn it off with `compression.share_worktrees = false`. Folders already in a store keep it
  until they are restored.

## Living with a managed folder

* Tools keep working: `npm install`, `cargo build` and the like write into the store, which
  compresses new data as it arrives.
* **Only your user can open it.** Root, other users and the Docker daemon cannot (the mount
  does not use `allow_other`). Do not manage a folder a container bind-mounts.
* Creating and deleting many small files is slower than on the bare filesystem. Measure your
  own workload with [the benchmarks](../benchmarks/) before approving folders you rebuild all
  day.
* Space freed by deleted or rewritten files is given back
  [automatically](./automatic-optimization.md#giving-space-back) once there is enough of it, or
  right away by `slimmy compact`, which rewrites
  the parts of the store that are at least half waste, starting with the emptiest. When the
  disk is almost full the limit is 10 %; `--min-waste <percent>` sets another one. You can stop
  it at any time: what it gave back stays so, and the next run goes on from there.
  Folders stay mounted and usable while it runs. Only a folder still mounted by an
  older version is taken offline for a moment, and skipped when it is in use.
* `slimmy verify` reads every block back and checks it. It takes the folder offline for a moment
  and skips folders in use. Folders that share a store with other worktrees stay mounted, but
  their file operations wait until it is done.

```sh
slimmy compression status          # managed folders, methods, current savings
slimmy verify --all
slimmy compact --all
slimmy projects restore <path>     # back to an ordinary folder
```

## What it really saves

`slimmy status` and the dashboard compare what the managed folders hold **now** with what their
stores take **now**. The figure can be negative: a folder that is rewritten a lot can leave more
waste behind than compression saves. Slimmy then says so, says how much space a compaction gives
back, and names the stores that take more than their files.

The total added up over time is still there, as a history: each operation counts with what it saved
at the time, whatever became of the folder since. A folder that is not mounted, or that an older
version mounted, cannot be measured: it is left out and Slimmy says how many there are.

## Folders that do not suit a store

A folder that is rewritten all day gains little from a store: its content is replaced before
compression pays off, and each rewrite leaves waste behind. The daemon follows how much is written
to each managed folder. When that is more than the folder holds per day, on average over seven full
days (and at least 256 MiB a day), Slimmy suggests making it an ordinary folder again: in
`slimmy status`, in the desktop application, and with one notification a month at most.

It never does it on its own. If you follow the suggestion, the folder joins `automation.skip`, so
that automatic optimization does not take it in again.

## Estimates and measurements

Before anything is changed, savings are **estimated** by compressing real samples of each
folder with the settings a store would use. The interfaces always label these figures as
estimates. After a change, the history records the space **measured** on disk before and
after. Files already shared with other places (hard links, reflinks, existing compression)
are never counted as savings.
