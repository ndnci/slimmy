# Recovery

Slimmy is built so that a crash, a power cut, a full disk or a removed program never costs you
a file. This page explains what happens in each case and how to get your files back by hand
if you ever need to.

## After a crash or a power cut

Every operation that moves files writes a journal before each step
([ADR 0005](../adr/0005-migrations.md)). When the daemon starts — or when you run
`slimmy repair` — each interrupted operation is finished if it had committed, or undone if it
had not:

```sh
slimmy repair
```

`repair` then makes sure every managed folder is served again. It prints one line per folder:
`rolled-back`, `completed`, `mounted`, `not-mounted`, `stale` or `failed`.

Name folders to repair only those, or the managed folders under them; nothing is done to any
other:

```sh
slimmy repair ~/work/shop/node_modules
slimmy repair ~/work
```

A folder that holds no managed folder is only searched for
[moved mount points](#a-managed-folder-was-moved-replaced-or-deleted), and `repair` says so.

## A managed folder says "permission denied"

When a managed folder is not being served, its path holds a sealed placeholder that refuses
access, so that no program mistakes it for an empty folder and starts filling it. This happens
after a reboot when the daemon is not set to start with your session, or if the helper serving
the folder was killed. Serve it again with:

```sh
slimmy repair              # or: slimmy daemon start
```

To have it happen at every login, run `slimmy daemon install`.

## A managed folder was moved, replaced or deleted

In an interactive terminal, `slimmy repair` offers to look for moved mount points and
review blocked folders. You can confirm a preview of the suggested relocations together,
choose another destination for an individual store, export a copy, or confirm the
permanent deletion of an eligible missing store one at a time.

On the desktop, **Repair** opens **Storage**. Use the actions on each detached store
or review all unambiguous suggestions together. For bulk deletion, select each store
to discard and confirm the list. The export action copies files to a separate destination
using `slimmy-rescue`.

`slimmy projects detached` lists the last known path, the backing store and the disk space
attributed to each unmounted folder. Supply a directory to search there for a moved mount
point. With no arguments it searches approved folders.

```sh
slimmy projects detached ~/work
slimmy projects relocate /old/project/node_modules /new/project/node_modules
```

New stores record the sealed mount point's filesystem identity when available. Renaming
that directory on the same filesystem can preserve its identity. For older stores, Slimmy
can suggest paths based on a matching suffix. Check that the selected destination belongs
to the right project. Relocation requires confirmation, keeps the store, and serves it at
the new path. Pick the moved mount point or a path that does not exist in an existing
directory. A regular directory already at the destination is refused.

On Linux, Slimmy can look for the old path in the desktop trash metadata. Folders found
there stay detached. A path can also be unavailable because a volume was disconnected.
Slimmy keeps the store in either case. To recover stored files separately from an occupied
destination, use `slimmy-rescue extract` into a fresh directory. For a shared store, pass
`--only` with the member ID shown by `projects detached`.

If you removed a folder permanently and no longer want its stored files, run
`slimmy projects discard /old/project/node_modules`. The command asks in a terminal for
that one directory. With a shared store, it discards only the selected member. Other members
keep their files and shared blocks may keep occupying space. When it refuses, it says why and
which command to use: a folder that is only unmounted needs `slimmy repair`, one that was moved
needs `slimmy projects relocate`, one in the trash has to be put back or deleted there first.

### The folder was made again

Some tools delete and recreate a folder that Slimmy manages (`npm`, `pnpm`). The new folder is an
ordinary one, and what Slimmy keeps is an old copy that takes space for nothing.
`slimmy projects detached` says so, with its size. You can:

```sh
slimmy projects discard ~/.npm/_cacache                       # delete the old copy
slimmy projects restore ~/.npm/_cacache --to ~/old-npm-cache  # or bring its files back elsewhere
```

Neither touches the new folder. `slimmy repair ~/.npm/_cacache` offers a third choice: rename the
new folder and serve the old copy in its place again.

### Taking a folder in was interrupted

`slimmy repair` finishes the move. It cannot when the folder was made again or its project is gone.
The two commands above work then too: `restore --to` puts back together what reached the store and
what is left of the original, and `discard` deletes both.

### Something is in the way

A program can write in the closed mount point of a folder that is not mounted, and Slimmy never
mounts over files. In a terminal, `slimmy repair <folder>` offers to rename what is there: it stays
next to the folder with `.set-aside` added to its name, and the folder is served again. Nothing is
deleted.

Deleting individual files through a live mount updates the store. A later mount or
relocation shows the updated contents.

## The disk is full

Adopting and restoring check free space first and keep a reserve on the volume (1 % of it,
between 64 MiB and 2 GiB). If the disk fills anyway, the operation stops, the original stays
in place, and `slimmy repair` cleans up the partial copy. A managed folder whose store cannot
grow answers "no space left on device" to writes, like any full disk; reads keep working.

## Damage on disk

Every block read from a store is checked against its BLAKE3 hash: damaged data is reported as
an I/O error, never returned. Check a folder or all of them with:

```sh
slimmy verify --all
```

`verify` lists the damaged files, if any. Undamaged files can be restored normally; a damaged
file must be recreated by its tool (reinstall, rebuild) or taken from a backup.

## Without Slimmy: slimmy-rescue

`slimmy-rescue` is a small standalone program shipped with every edition. It reads a store
with nothing else: no daemon, no database, no configuration. It only reads the store's log
and segments, as described in the [store format](../reference/store-format.md), and never
writes inside a store.

```sh
slimmy-rescue find                                   # the stores of this user
slimmy-rescue info  <store>                          # what it holds, whether it is readable
slimmy-rescue list  <store>                          # its files
slimmy-rescue verify <store>                         # check every block, write nothing
slimmy-rescue extract <store> ~/rescued/app          # copy everything into a new folder
slimmy-rescue extract <store> ~/rescued/app --only src/index.js
```

* A store's folder is `<data>/stores/<id>/store` for folders on the same volume as Slimmy's
  data folder (`~/.local/share/slimmy` on Linux), and `<mount point>/.slimmy-<uid>/stores/<id>/store`
  for folders on other volumes. `find` looks in both places.
* A store shared by the worktrees of one repository holds one top-level folder per worktree,
  named by an id. `find` and `info` show which path each id belongs to (from
  `members/<id>/ORIGIN.json` next to the store); `extract` writes them all, `--only <id>` one
  of them.
* `extract` writes into a folder that must not exist yet or be empty. It never overwrites.
* Every block is checked before it is written out. A block that is missing or damaged leaves
  zeros in its place and the file is reported as damaged; the extraction continues.
* A store that a running `slimmy-fs` has open is refused unless you add `--allow-in-use`.

If Slimmy has been uninstalled with managed folders left in place, `slimmy-rescue` is the tool
to use. Keep it until no managed folder remains.

## The state database is lost

`state.db` only holds the history and caches. What Slimmy manages is recorded in plain files
next to each store (`ORIGIN.json`, and `JOURNAL.json` during an operation), and each store's
index can be rebuilt from its log and segments. Deleting `state.db` loses the history, not
your files.
