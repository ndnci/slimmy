# Changelog

All notable changes to Slimmy are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Until 1.0.0, minor versions may
contain breaking changes; they are always called out.

## [Unreleased]

## [0.8.0] - 2026-12-23

### Added

- **Automatic compaction.** The service gives back the space of deleted and rewritten files on
  its own, without unmounting folders (`automation.compact`, on by default). See ADR 0017.
- **Disk health.** `slimmy disk`, and "Disk health" in the desktop application, show how the disks
  wear, what is written to them each day and the part of it that comes from the folders Slimmy
  serves. `slimmy disk trim` runs the system's TRIM, which asks for the administrator password. A
  warning when a disk wears out too fast (`notifications.on_disk_wear`). Linux only.
- **Folders that do not belong in a store.** Slimmy points out folders that are rewritten too
  much, and `automation.skip` lists folders that automatic work leaves alone.
- **Old copies.** `projects discard` also accepts a folder that was made again since, and an
  adoption that cannot finish. `projects restore <path> --to <new>` brings an old copy back in
  another folder, and `repair` can rename what is in the way of a folder.
- A Compact button in the desktop application.
- `slimmy-bench idle`, `churn` and `threads`.

### Changed

- `slimmy compact` no longer unmounts folders, and works on folders in use. It is much faster on
  large stores, shows its progress, can be interrupted, and also shrinks the index and the
  metadata log. New option `--min-waste`.
- `slimmy status` and the dashboard show what the stores save now, even when it is a loss, and the
  space a compaction would give back.
- `projects detached` is much faster and shows its progress.

### Fixed

- **Data loss:** an index rebuilt after `slimmy compact` lost the changes recorded after the first
  removed block. Until this version is installed, do not delete the `index.db` of a store that was
  compacted.
- **Data loss:** a store became unreadable in part after the disk was full in the middle of a
  write.
- Mounted folders no longer write to the disk while nothing changes. Folders that are already
  mounted keep the old behavior until they are mounted again: restart the computer after the
  update.
- A folder that cannot be mounted is no longer tried every 30 seconds for ever, `mount.log` no
  longer grows without limit, and the same repair failure is no longer noted again and again.
- `slimmy repair <folder>` repairs only that folder.
- A command could report a busy machine at the moment the service finished checking its mounts.
- Restoring a worktree that shares its store, or mounting it again, could fail with "is mounted" right
  after it was unmounted.

## [0.7.0] - 2026-12-17

### Added

- Guide recovery from `slimmy repair` and the desktop Storage screen. Review suggested relocation
  paths in batches, export individual stores, and explicitly select each store for bulk deletion.

- Inspect detached stores, relocate them to a confirmed mount point, and explicitly discard an
  eligible missing store after an interactive confirmation. Stores can suggest mount points
  found under approved or selected roots and report matches in the desktop trash.

## [0.6.1] - 2026-12-16

### Fixed

- `slimmy repair` reports successful remounts for standalone and shared stores, shows the
  mount helper's reason for a refusal, and avoids a duplicate message when recovery already
  reported the failure.

## [0.6.0] - 2026-12-12

### Added

- **Old Cargo builds.** With `--cleanup`, the builds in `target/<profile>/build/<package>/<hash>`
  that a newer build of the same package replaced, and that nothing used for a week, are offered
  for deletion on one line, without touching the rest of `target`. Rules can declare such
  folders with the new `variants` key. Slimmy's own reads no longer change access times.
- **Worktrees share a store.** The same folder in the worktrees of one Git repository (the
  `target` of each branch or of each coding agent working in parallel, the `node_modules` of
  each checkout) is kept in one shared store, so what they have in common is stored once.
  Measured on two worktrees of ripgrep: a quarter less space than one store each. One
  `slimmy-fs` process serves every worktree of the group; a worktree moves in or out, and the
  store is verified or compacted, while the others stay mounted. Turn it off with
  `compression.share_worktrees = false`. See ADR 0015.
- **Abandoned worktrees.** With `--cleanup`, what tools regenerate in a Git worktree whose branch
  was deleted (usually once merged), or that its repository no longer knows, is offered for
  deletion however recently it was used, for every ecosystem. Never selected, never automatic.
- **Rust build caches.** The Mr Boxington (`mbx`) cache and the build folders of the
  huacnlee/cargo fork are recognized. Both hard-link into project targets, so Slimmy shows them
  and never moves or deletes them; the `mbx` cache can be pruned with `mbx gc` on request.

### Changed

- **Screenshots live on their own branch.** The README and documentation images are stored on
  the `screenshots` branch instead of the repository's history, and a pull request that changes
  the desktop application shows the screens it changes (before, after, pixel difference) in its
  description.

## [0.5.0] - 2026-12-11

### Changed

- **Desktop: the review is a window of steps.** The dashboard sums up the plan in one line;
  **Review and optimize** (or Ctrl/⌘ + O) opens what Slimmy may do, the folders, the deletions
  when there are any, then the confirmation. Each line of the plan fits on one line: why it is
  proposed and whether it can be undone are small icons that explain themselves on hover.
  Large groups start closed and every group opens and closes.
- **Desktop: messages at the bottom right.** The running operation shows there with its progress
  bar, pause and cancel; its result follows with what to do next ("Optimize them now", "Try
  again", "Open activity"). Information goes away by itself, errors stay until closed, and every
  message can be closed. The banner at the top of the window, which could not be closed, is gone.
- **Desktop: live.** The application follows the daemon's events: what the automatic work does
  shows at once, with its progress. An operation asked for while the daemon works waits for it
  and starts by itself, instead of failing with "busy". Quick actions (pause, a tool setting)
  show at once and their button turns while they run. The sidebar status is one line with icons.
  Settings sections have icons.
- **Moves save space by default**: the space-saving move is recommended and listed first;
  "Copy first" stays a choice. The disk no longer needs room for a whole copy.
- **Notifications are grouped**: on Linux, notices of the same kind replace each other with a
  count; elsewhere a kind is shown at most once every ten minutes. Several folders that cannot
  be opened make one notice. The application no longer notifies while its window is in use.

### Added

- **Give all back**: next to the activity filter, every folder that could not be moved because
  another user owns part of it is given back at once, with the administrator's password asked
  once at most. The result says how many needed it, and offers to optimize them.

### Fixed

- **Mounted folders no longer show as drives** in file managers (GNOME Files and other GIO
  clients). Folders mounted before the update keep showing until they are mounted again, for
  instance when the daemon restarts.
- **Faster start**: asking a mounted folder for its free space no longer reads the whole store's
  statistics (about 0.4 s per folder, several seconds for `slimmy status` with many folders).
  The desktop opens with the plan of the last scan and adds Docker's part afterwards.
- Giving files back no longer reports "Saved 0 B" nor discards the plan under review.

## [0.4.0] - 2026-12-11

### Fixed

- **Moves**: a folder holding files its user cannot delete (most often created by a Docker
  container running as root) is refused before anything moves; such a move used to stop
  halfway, leaving the folder sealed and its content set aside. A deletion no longer removes
  a store that is in the middle of a move, and the same folder is never both compressed and
  deleted in one run.
- **Recovery**: a folder left sealed by such a stopped move, with its original set aside but
  no journal, is put back by `slimmy repair` and by the daemon on start and before every
  automatic check; files lost in it are reported ("reinstall it with its tool").
- **Automatic checks** no longer retry, every few hours, what failed for a lasting reason and
  has not changed since. The failure notice names the folder, and the activity log keeps the
  error's message.
- Dates and times are shown in local time (they were UTC).
- **Desktop**: the first-run guide no longer asks a second time to confirm the deletions
  ticked in the plan. The content uses the width of a large window.

### Added

- **Give the files back**: a folder partly owned by another user is found by the scan and
  offered a fix, **Give the files back to you**, which asks the system for the administrator's
  password (polkit's dialog on Linux, the system's on macOS; Slimmy never sees it). Also from
  the activity log, next to the failure.
- **Cleanup**: build output in use (an active `target/`, `.next/`…) can be deleted on request,
  never ticked by default; the next build recreates it.
- **Desktop**: the plan is ready on the dashboard as soon as the app opens, with one
  **Optimize** button; **Optimize now** on a project; Docker in the first-run guide; "next
  check in 3 h 20 min"; pause until resumed; F11 for full screen; an optional notification
  when an automatic check starts (Settings › Notifications, off by default).

### Removed

- **Desktop**: the dashboard's **Preview** and **Review & optimize** buttons; the plan is
  always shown.

## [0.3.0] - 2026-12-10

### Changed

- **Releases**: 0.x versions are regular releases from this one on, shown as GitHub's latest
  release and tagged `latest` for the container image; only versions with a suffix
  (`1.0.0-rc.1`) are pre-releases. Minor versions may still contain breaking changes until
  1.0.0, and are called out when they do.

### Fixed

- **Moves**: the original folder set aside during a move (and the copy built during a
  restore) is kept in the store's own folder, on the same volume, instead of next to the
  folder as `.<name>.slimmy-original-<id>`, where Git and editors saw it for as long as a
  space-saving move lasted. A container is never deleted while it still holds an original.
- **Recovery**: a space-saving move whose set-aside original was deleted by hand halfway is
  dropped, store and sealed placeholder, for a folder its tools rebuild; it used to be served
  half complete.
- Store sizes reported for managed folders count the store only.
- A request made while the daemon was restarting a mount helper was refused as "another
  operation is running"; it now waits for that check to end.
- **Desktop**: without a tray icon, the application quit when the first-run guide ended: its
  window was closed before the application's had opened. The result of a run that deleted
  nothing no longer reads "freed 0 B", and a switch with a long description stays inside
  its card.

### Added

- **Settings at the source**: tool settings that keep space from being used are offered on
  the dashboard, with **Apply** and **Undo**, and by `slimmy tune list|apply|undo`: smaller
  Rust debug builds (`profile.dev.debug = "line-tables-only"`) and one Yarn cache for every
  project (`enableGlobalCache: true`). Each changes one key of the tool's own file and records
  what was there; rules declare them with `[[adapter.tuning]]`.
- **Cleanup**: shared caches are offered for pruning by their own tool, which drops only what
  nothing uses any more: `npm cache verify`, `pnpm store prune`, `uv cache prune`,
  `composer clear-cache --gc`. Rules declare the command with the new `prune` key; it is read
  from the rules when it runs, never from a plan, and what it freed is measured.
- **Cleanup**: in a folder still in use, the tool caches inside are offered for deletion on
  their own, never selected: Cargo's `*/incremental`, `.next/cache`, `node_modules/.cache`.
  Rules declare them with the new `caches` key; the scanner measures each one.
- **Automation**: on a volume short of space (`automation.disk_pressure_percent`), the daemon
  now runs at least every 30 minutes and moves folders left alone for 15 minutes, instead of
  waiting two hours. `automation.act_on_disk_pressure` (on by default) turns it off. Before,
  the setting only brought a run forward and notified, which the documentation overstated.
- **Desktop**: a new version is offered where it is seen: a bar on every screen with
  **Install** (or **How to update**) and **Later**, a dot on the tray icon with a menu item
  that installs it, and **Restart now** once installed. The first-run guide offers the daily
  check, ticked; the configuration's default stays off.
- **Desktop**: what an optimization gives back is shown for each disk as a ring, with its
  share of the disk in the middle and the use before and after: estimated on the plan,
  measured on the results.

## [0.2.0] - 2026-12-10

### Added

- **Space-saving moves** ([ADR 0013](https://ndnci.github.io/slimmy/adr/0013-in-place-migration)): a folder can move
  into its store in verified batches, deleting the originals of each batch once the store
  holds them. It needs about 256 MiB free plus the reserve, instead of room for the whole
  store. `compression.migration` picks `copy`, `in-place` or `auto` (the default: copy only
  when the volume has room to spare). The desktop shows the choice before optimizing,
  preselects it from the free space measured, and disables the copy when it cannot fit.
- **Desktop**: its own title bar and window buttons, and resizable edges, where the desktop
  leaves decorations to applications (GNOME on Wayland).
- **Desktop**: select-all boxes for the plan and for each category (deletions excluded),
  Shift-click ranges, and a scrollbar that can be dragged.
- **Desktop**: `appearance.keep_running` (on by default): closing the window keeps the
  application and its operation running. Off, closing asks before stopping an operation.
- **Desktop**: one application per user; starting it again shows the running one.
- **Desktop**: the first-run guide asks which folders to scan, and opens in a smaller,
  centred window.
- **Install script**: on a first install in a graphical session, the desktop application
  opens (`--no-launch` to skip), and its menu entry names the installed program by its full
  path, so it appears in GNOME's search even when `~/.local/bin` is not in its `PATH`.

### Fixed

- **Desktop**: the confirmation box of the plan showed its message identifier instead of its
  text; the last step of the first-run guide had two "Optimize now" buttons.
- **Desktop**: an operation interrupted while only the application ran is finished or undone
  when it starts again, and managed folders are mounted again.
- **Desktop**: descriptions starting with a lowercase identifier ("next check …") start with
  a capital; the background service card is a status dot that pulses while it works.

## [0.1.0] - 2026-12-10

First public pre-release. Linux is the reference platform. macOS and Windows builds pass the
test suite on CI runners but have not been validated on a real machine yet (see Platform
support in the documentation).

### Added

- **Updates**: `slimmy update` and the desktop's Settings, then Updates, look for a new
  version on GitHub and install it when Slimmy was installed with the install script, or give
  the package command or the download page otherwise. The automatic daily check is off by
  default; channels `auto`, `stable` and `pre-release`. New error code `network` (exit code 13).
- **Scanner**: finds volumes and their capabilities, projects of 15 ecosystems, their
  dependencies, build artifacts and caches, and the user's global caches. Strictly read-only,
  follows no symbolic link, counts each inode once, can be paused and cancelled.
- **Declarative ecosystem rules** in TOML, the same format for built-in and user rules.
- **Compressed store** (`slimstore` format 1): content-addressed, compressed blocks in
  append-only segments, a checksummed metadata log as the source of truth, and a rebuildable
  SQLite index. Zstandard and LZ4.
- **FUSE backend** (Linux) serving a store as an ordinary directory from its own process.
- **Native compression** detection for Btrfs, ZFS and NTFS (experimental or reported only).
- **Deduplication** through the kernel's extent sharing; never hard links.
- **Engine**: adopt, restore, plan, apply, verify, repair, with crash-safe migrations and a
  history of measured results.
- **Daemon** (`slimmyd`): automatic cycles in approved folders only, resource-aware, never
  deletes; local protocol over a Unix socket restricted to the user.
- **Docker**: analysis through the Engine API and the CLI, selective cleanup that never
  touches volumes and checks every resource again before removing it, BuildKit cache
  management, Coolify protection.
- **CLI** (`slimmy`) with JSON output, stable exit codes, shell completions and manual pages.
  `--yes` accepts the plan but never answers for a deletion, which is only ever offered to a
  person at a terminal. `slimmy compact` reclaims the space of blocks no file uses any more.
- **Installer and uninstaller** for Linux and macOS archives, recording every file installed
  so that removal takes exactly those away.
- **Documentation site** built with VitePress: user guide, reference, security model,
  architecture and contribution guides.
- **Rescue tool** (`slimmy-rescue`) that extracts files from a store with no daemon, no
  database and no FUSE.
- **Desktop application** built with GPUI: dashboard, projects, Docker, storage, activity and
  settings, a guided first run, light and dark themes, keyboard navigation, accessibility
  labels, system notifications and a Linux tray icon.
- **Ten languages**: English, French, German, Spanish, Italian, Portuguese, Turkish, Russian,
  Chinese (Simplified) and Japanese.
- **Benchmark runner** (`slimmy-bench`) recording the conditions of every measurement.

### Security

- SQLite is bundled at version 3.54 (rusqlite 0.41) to avoid RUSTSEC-2026-0459.

[Unreleased]: https://github.com/ndnci/slimmy/compare/v0.8.0...HEAD
[0.8.0]: https://github.com/ndnci/slimmy/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ndnci/slimmy/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/ndnci/slimmy/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/ndnci/slimmy/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ndnci/slimmy/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ndnci/slimmy/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ndnci/slimmy/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ndnci/slimmy/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ndnci/slimmy/releases/tag/v0.1.0
