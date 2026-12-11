# Projects and folders

Slimmy works on *targets*: folders that an [ecosystem adapter](./ecosystems.md) recognizes,
such as `node_modules`, `target` or `~/.cache/pip`. It finds them by scanning, and you decide
what may happen to each.

## Scanning

```sh
slimmy scan                    # the configured roots (your home folder by default)
slimmy scan ~/work ~/oss       # only these folders
slimmy scan --full             # every mounted local volume
```

A scan is strictly read-only. It needs no privileges, never follows symbolic links, counts
each file once even when it has several names, and stays off network shares, removable media,
virtual filesystems and other users' files. It reports for each target:

* its **apparent** size and the space it **really** occupies on disk;
* the part **shared** with other places (hard links, already compressed or deduplicated data),
  which is never counted as a saving again;
* an **estimate** of what compression would save, made by compressing real samples of the
  content with the settings a store would use;
* its **tier**: *hot* (in use, or modified in the last two hours), *warm*, or *cold* (not
  modified for 30 days);
* whether the content is **regenerable** (tools can rebuild it) or not (a toolchain, a
  vendored dependency).

The last scan is kept, so `slimmy plan`, `slimmy projects list` and the desktop application
can use it without scanning again.

## Approving folders

Automatic work only happens below folders you approved:

```sh
slimmy projects add ~/work
```

This adds the folder to `automation.approved_paths`. Approving a folder does not turn the
daemon's work on by itself: `automation.enabled` must be true too (see
[Automatic optimization](./automatic-optimization.md)).

## Protecting and excluding

```sh
slimmy projects exclude ~/work/client-prod
```

A protected folder (`scan.protected`) is still scanned and shown, but nothing below it is ever
changed, by hand or automatically. To hide paths from scans altogether, add glob patterns to
`scan.exclude`:

```toml
[scan]
exclude = ["~/VirtualBox VMs/**", "**/fixtures/**"]
```

Slimmy also refuses, whatever the configuration says, to manage:

* a Git repository or anything inside `.git`;
* a folder that is or contains a mount point;
* your home folder or a folder above it, or Slimmy's own files;
* a folder that belongs to another user;
* a folder on a read-only, network or removable volume.

## Managed folders

A folder moved into a [compressed store](./compression.md) is *managed*: it stays at the same
path and reads the same, but its content lives in a store.

```sh
slimmy projects list           # projects of the last scan and managed folders
slimmy status                  # managed folders, savings, daemon state
slimmy verify ~/work/app/node_modules   # read every block back and check it
```

A managed folder is in one of these states: `mounted` (normal), `not-mounted`, `stale` (its
helper process died; the daemon restarts it), `obstructed` (something else sits at the path),
`migrating` (an operation was interrupted; `slimmy repair` finishes or undoes it) or `native`
(compressed in place by the filesystem).

## Restoring

Any managed folder can be turned back into an ordinary one at any time:

```sh
slimmy projects restore ~/work/app/node_modules
slimmy projects restore --all
```

Restoring checks that there is enough free space first, writes the files out in the store's
folder on the same volume, verifies them, and only then switches. On any failure the store keeps serving the
folder and nothing is lost. `--all` restores the smallest folders first and stops at the first
one that would not fit, rather than filling the disk.

Like adopting, restoring needs the folder to be idle: no process may have a file open, a file
mapped or its working directory inside. Where the system cannot tell (see
[Platforms](./platforms.md)), add `--assume-idle` to vouch for it yourself.

## Deleting rebuildable content

Deleting is never automatic and never selected for you. Ask for it explicitly:

```sh
slimmy optimize --cleanup
slimmy plan --cleanup && slimmy apply --only 4,7
```

Only folders that are regenerable, cold, idle, not a toolchain and not a source of links from
elsewhere are offered. Right before deleting, Slimmy checks again that the folder is still
recognized by its adapter, still idle, still yours and still unprotected. Dependencies are
marked medium risk: getting them back needs the network and a lock file.

A folder still in use is not offered whole, but the tool caches inside it are, each on its own
line, from 16 MiB: Cargo's incremental state (`target/debug/incremental`),
`.next/cache` and `node_modules/.cache`. The tool starts them again by
itself; the next build is a little slower, nothing else changes. A cache inside a folder
Slimmy serves from a store is not deleted on its own.

In a Git worktree nothing will build again, everything regenerable is offered however recently
it was used, whatever the ecosystem (`target`, `node_modules`, `.venv`, `build`...): a worktree
whose branch was deleted, which is what usually happens once it is merged, or one that its
repository no longer knows (`git worktree prune`). Slimmy only reads files to tell: a locked
worktree, a detached head, a branch with no commit yet or a repository it cannot read are left
alone. The worktree's own files are never offered, only what tools rebuild.
Cargo keeps every build of a package it ever made in `target/<profile>/build/<package>/<hash>`:
one per set of features, profile, toolchain or version, and never removes one. A build that
nothing used for a week, while a newer build of the same package was used since, is offered,
all of them together on one line ("Delete old builds"). Several builds of one package are often
in use at once (the build, the tests and Clippy each have theirs): those stay. Which builds go
is decided again from the disk when you confirm, and a build used in between is kept. Use is
read from access times: Slimmy's own reads leave them alone, and on a filesystem mounted with
`noatime` a build counts as used when it was last built.

Shared caches can also be pruned by their own tool, which keeps what is still used and drops
the rest: `npm cache verify`, `pnpm store prune`, `uv cache prune` and
`composer clear-cache --gc`. Each is offered on its own line when the tool is installed and
the cache holds at least 16 MiB. How much it frees is not estimated in advance; it is measured
afterwards.

## Settings at the source

Some tools can be told not to use the space at all. Where the last scan found their projects,
the dashboard offers these settings, each with **Apply** and, once applied, **Undo**
(`slimmy tune list`, `slimmy tune apply <ID>`, `slimmy tune undo <ID>` in a terminal):

* **Smaller Rust debug builds** (`rust.dev-line-tables-only`): `profile.dev.debug =
  "line-tables-only"` in Cargo's `config.toml`. Backtraces keep their line numbers; debuggers
  see fewer variables. It applies to every project, ahead of its own `Cargo.toml`.
* **One Yarn cache for every project** (`javascript.yarn-global-cache`):
  `enableGlobalCache: true` in `~/.yarnrc.yml`, so that Yarn 2 and 3 stop copying every
  package into each project's `.yarn/cache`. Yarn 4 already does this.

npm, pnpm, Bun, uv, pip, Composer, Go and Gradle already share or bound their caches by
default; what they still duplicate between projects is what deduplication and stores are for.
