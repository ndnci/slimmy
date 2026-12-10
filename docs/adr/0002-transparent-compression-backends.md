# 0002 — Transparent compression backends

**Status:** accepted

## Context

Compression must be transparent: Cargo, npm, IDEs and watchers keep reading the same paths.
Filesystems differ. Btrfs and ZFS compress natively; NTFS has per-file compression; ext4 and
XFS, the most common Linux filesystems, have none. A user-space filesystem works everywhere
FUSE does, at a cost on small-file operations.

## Decision

* The reference backend is a **Slimmy store served through FUSE** (`slimstore-fuse`): it works
  on any local Linux filesystem and is the one validated end to end.
* Native compression (Btrfs, NTFS) is offered as **experimental** until it has the same end-to-
  end coverage. ZFS compression is a dataset-wide property and is reported, not changed.
* Each backend's availability is decided per volume from probed capabilities, never from the
  filesystem's name alone, and the reason is shown when one is unavailable.
* A store is never used on a volume that already compresses natively: there would be nothing
  to gain.

## Consequences

* Linux is the reference platform. On macOS and Windows the scanner and Docker features work,
  and transparent compression waits for a validated backend there.
* FUSE adds latency to metadata-heavy work; the benchmarks measure it against a passthrough
  baseline, and the documentation says so.
* Adopting a directory needs a short downtime (copy, verify, swap) and is refused while the
  directory is in use.
