# FAQ

### Will my tools still work?

Yes. A compressed folder stays at the same path and behaves like an ordinary folder for your
user: `npm`, `cargo`, `gradle`, editors and debuggers read and write it as before. Two
exceptions are documented in [Platforms](./platforms.md#known-limitations): other users,
root and containers cannot open a managed folder, and creating or deleting very many small
files is slower.

### Does Slimmy delete anything?

Only when you ask, item by item. Automatic work compresses and shares files, and never
deletes. A deletion is offered only for content your tools can rebuild, that has not been
touched for a long time and is not in use, and is checked again right before it happens.
`--yes` never selects a deletion for you.

### How much will I save?

It depends entirely on your files. Before changing anything, Slimmy estimates the saving for
each folder by compressing real samples of it, and labels those figures as estimates. After a
change, the history shows what was measured on disk. Source code, `node_modules` and build
output usually compress well; images, videos, archives and already-compressed packages do not.
No benchmark results are published yet; see [Benchmarks](../benchmarks/).

### Is it slower?

Reading through a store costs some CPU to decompress, with a cache for recently read data.
Writing costs compression time. Creating and deleting many files costs more than on the bare
filesystem, because every operation goes through FUSE. Slimmy does not move a folder that is
in active use, and you can restore any folder at any time. Measure your own workload with
`slimmy benchmark` before approving folders you rebuild all day.

### What if Slimmy crashes, or I uninstall it?

Nothing is lost. Each operation is journaled and finished or undone at the next start.
Managed folders are served by separate processes that keep running when the daemon stops.
Uninstalling asks you to restore the folders first, or to keep `slimmy-rescue`, which reads a
store without anything else. See [Recovery](./recovery.md).

### Why not just use `docker system prune` or delete `node_modules`?

You can, and Slimmy offers both, with protections. But deleting is a trade: you pay it back in
downloads and rebuild time. Compression keeps everything in place and usable, so you only
delete what you really do not need.

### Why FUSE and not filesystem compression?

Where the filesystem compresses (Btrfs, NTFS), Slimmy uses it. Most Linux machines run ext4,
which cannot compress, and enabling compression for a whole filesystem needs root and affects
everything on it. A store served through FUSE works as your user, on the folders you choose.

### Does it work on macOS and Windows?

Partly. Scans, estimates, Docker analysis and deletions on request are implemented but not yet
verified there, and transparent compression is not available (no FUSE backend outside Linux).
See [Platforms](./platforms.md).

### Does Slimmy send data anywhere?

No. There is no telemetry. The only network request is the [update check](./updating.md#what-the-check-sends),
which runs when you ask for it, or once a day if you turn it on (the desktop's first-run guide
offers it), and carries no identifier.
The configuration rejects `privacy.telemetry = true`. Read the [threat model](../security/threat-model.md).

### Does it need root?

No. Everything runs as your user. A few optional steps need an administrator. Slimmy only shows
installing the `fuse3` package, writing `/etc/docker/daemon.json`, and enabling lingering for a
server user. Two things it can start when you ask, and the system then asks for the password itself:
giving back a folder that belongs to another user, and [TRIM](./disks.md#trim).
