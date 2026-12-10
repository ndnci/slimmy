# Platform support

Slimmy is developed and tested on **Linux**, its reference platform. This page says exactly
what works where. "Experimental" means implemented but not yet covered by end-to-end tests on
real workloads: it is off unless you turn on `compression.experimental_backends`.

## Feature matrix

| Feature | Linux | macOS | Windows |
|---|---|---|---|
| Scan and savings estimates | <Status kind="ok">Tested</Status> | <Status kind="unverified">Implemented, not yet verified</Status> | <Status kind="unverified">Implemented, not yet verified</Status> |
| Transparent compression (Slimmy store over FUSE) | <Status kind="ok">Validated end to end</Status> | <Status kind="no">Not available</Status> | <Status kind="no">Not available</Status> |
| Native compression, Btrfs | <Status kind="experimental">Experimental</Status> | — | — |
| Native compression, NTFS | — | — | <Status kind="experimental">Experimental</Status> |
| ZFS compression | <Status kind="info">Reported, never changed</Status> | <Status kind="info">Reported</Status> | — |
| Deduplication inside a store | <Status kind="ok">Validated</Status> | <Status kind="no" /> | <Status kind="no" /> |
| Deduplication across files (extent sharing) | <Status kind="experimental">Experimental (Btrfs, XFS)</Status> | <Status kind="no" /> | <Status kind="no" /> |
| Deleting rebuildable content (on request) | <Status kind="ok">Tested</Status> | <Status kind="unverified">Not yet verified</Status> | <Status kind="unverified">Not yet verified</Status> |
| Daemon and automatic optimization | <Status kind="ok">systemd user unit</Status> | <Status kind="unverified">launchd agent, not yet verified</Status> | <Status kind="no">Its local protocol (named pipes) is not implemented</Status> |
| Docker analysis and cleanup | <Status kind="ok">Local Unix socket</Status> | <Status kind="unverified">Local socket, not yet verified</Status> | <Status kind="no">Named-pipe transport not implemented</Status> |
| Desktop application | <Status kind="ok">X11 and Wayland</Status> | <Status kind="unverified">Builds in CI, not yet verified</Status> | <Status kind="unverified">Builds in CI, not yet verified</Status> |
| Tray icon | <Status kind="ok">StatusNotifierItem (KDE, GNOME with the AppIndicator extension, others)</Status> | <Status kind="no">Not yet</Status> | <Status kind="no">Not yet</Status> |
| Rescue tool (`slimmy-rescue`) | <Status kind="ok">Tested</Status> | <Status kind="unverified">Not yet verified</Status> | <Status kind="unverified">Not yet verified</Status> |

On macOS and Windows the CLI and the desktop work without the daemon: scans, plans and
cleanups run directly in the program you use.

## Known limitations

These are true today and are tracked for future versions.

**Transparent compression (FUSE)**

* **Only your user can open a managed folder.** Slimmy mounts without `allow_other`, so
  root and other users — including the Docker daemon — cannot read it. A container that
  bind-mounts a managed folder (`docker run -v ~/app/node_modules:…`) sees an error.
  Restore that folder (`slimmy projects restore <path>`) or protect it.
* **Metadata-heavy work is slower.** Creating and deleting thousands of small files goes
  through FUSE; measure it on your workload with the [benchmarks](../benchmarks/) before
  approving folders you rebuild constantly.
* **POSIX ACLs are not enforced** inside a managed folder: permissions are the classic
  owner/group/other mode bits, checked by the kernel.
* **Adopting a folder needs it idle** for a moment (copy, verify, swap). Folders in use are
  skipped and retried later. `slimmy verify` and store compaction also take the folder offline
  briefly.
* **Cold folders are not recompressed** at a higher level later; the level is chosen when the
  folder is adopted.

**Docker**

* Only **local daemons over a Unix socket** are supported. Remote contexts (`ssh://`,
  `tcp://`) and API proxies are listed but not analyzed.
* The cache of **non-default Buildx builders** is reported, not pruned.
* `slimmy docker cache gc` edits `/etc/docker/daemon.json` style files only; it does not edit
  **Docker Desktop**'s settings.

**Desktop**

* Accessibility goes through GPUI's AccessKit integration and is limited by it.
* There is no tray icon on macOS and Windows yet; on GNOME without the AppIndicator
  extension there is none either, and closing the window quits the application (the daemon
  keeps running).

**Measurements**

* No benchmark results are published yet; see [Benchmarks](../benchmarks/) for how they are
  produced and why.
