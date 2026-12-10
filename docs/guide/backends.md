# Storage backends

A *backend* is a way to save space on a given filesystem. Slimmy detects what each volume can
do and only offers what was detected. Each backend has one of three statuses:

* **Validated** — covered by end-to-end tests that ran on that kind of filesystem. Used by
  default.
* **Experimental** — implemented and tested, but not yet proven on real workloads. Used only
  when `compression.experimental_backends = true`.
* **Unavailable** — not implemented or not possible on that volume, with the reason.

| Backend | Where | Status | What it does |
|---|---|---|---|
| `slimstore-fuse` | Linux, local writable volume, FUSE available, no native compression | <Status kind="ok">Validated</Status> | Moves a folder into a compressed Slimmy store served at the same path ([details](./compression.md)) |
| `btrfs-compression` | Btrfs, writable | <Status kind="experimental">Experimental</Status> | Sets the folder's `btrfs.compression` property to zstd and recompresses existing files in place |
| `ntfs-compression` | NTFS on Windows, writable | <Status kind="experimental">Experimental</Status> | Turns on NTFS compression for the folder and its files |
| `reflink-dedup` | Filesystems with reflinks and atomic extent sharing (Btrfs, XFS) | <Status kind="experimental">Experimental</Status> | Shares the storage of identical files ([details](./deduplication.md)) |
| `zfs-compression` | ZFS | <Status kind="info">Unavailable</Status> | Compression is a dataset-wide setting; Slimmy reports it and advises, but never changes it |

See what each of your volumes supports with:

```sh
slimmy compression status      # native compression and FUSE, per volume
slimmy dedup status            # reflink support, per volume
```

## Choosing

For each folder, Slimmy uses the first usable compression backend of: Btrfs, NTFS (when
experimental backends are allowed), then a Slimmy store. A store is never stacked on a
filesystem that already compresses: on Btrfs without experimental backends, Slimmy reports and
estimates but does not compress.

Native compression needs no downtime: new files are compressed as they are written. A Slimmy
store needs the folder to be idle while it is adopted.

## Why not change mount options or dataset properties?

Turning compression on for a whole filesystem or ZFS dataset affects every file and every user
of it, and usually needs root. Slimmy stays at the level of the folders you choose, as your
user ([ADR 0002](../adr/0002-transparent-compression-backends.md)).

## Undoing

* **Store**: `slimmy projects restore <path>` writes the files back as an ordinary folder.
* **Btrfs / NTFS**: restoring removes the compression mark; files already compressed stay
  compressed until they are rewritten, which is harmless.
* **Extent sharing**: nothing to undo; the files are independent copies.
