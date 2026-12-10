# Platform support

Slimmy is developed and tested on **Linux**, its reference platform. This page says exactly
what works where. "Experimental" means implemented but not yet covered by end-to-end tests on
real workloads: it is off unless you turn on `compression.experimental_backends`.

## Feature matrix

| Feature | Linux | macOS | Windows |
|---|---|---|---|
| Scan and savings estimates | ✅ Tested | ⚠️ Implemented, not yet verified | ⚠️ Implemented, not yet verified |
| Transparent compression (Slimmy store over FUSE) | ✅ Validated end to end | ❌ Not available | ❌ Not available |
| Native compression, Btrfs | 🧪 Experimental | — | — |
| Native compression, NTFS | — | — | 🧪 Experimental |
| ZFS compression | ℹ️ Reported, never changed | ℹ️ Reported | — |
| Deduplication inside a store | ✅ Validated | ❌ | ❌ |
| Deduplication across files (extent sharing) | 🧪 Experimental (Btrfs, XFS) | ❌ | ❌ |
| Deleting rebuildable content (on request) | ✅ Tested | ⚠️ Not yet verified | ⚠️ Not yet verified |
| Daemon and automatic optimization | ✅ systemd user unit | ⚠️ launchd agent, not yet verified | ❌ Its local protocol (named pipes) is not implemented |
| Docker analysis and cleanup | ✅ Local Unix socket | ⚠️ Local socket, not yet verified | ❌ Named-pipe transport not implemented |
| Desktop application | ✅ X11 and Wayland | ⚠️ Builds in CI, not yet verified | ⚠️ Builds in CI, not yet verified |
| Tray icon | ✅ StatusNotifierItem (KDE, GNOME with the AppIndicator extension, others) | ❌ Not yet | ❌ Not yet |
| Rescue tool (`slimmy-rescue`) | ✅ Tested | ⚠️ Not yet verified | ⚠️ Not yet verified |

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
