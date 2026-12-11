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

## A managed folder says "permission denied"

When a managed folder is not being served, its path holds a sealed placeholder that refuses
access, so that no program mistakes it for an empty folder and starts filling it. This happens
after a reboot when the daemon is not set to start with your session, or if the helper serving
the folder was killed. Serve it again with:

```sh
slimmy repair              # or: slimmy daemon start
```

To have it happen at every login, run `slimmy daemon install`.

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
