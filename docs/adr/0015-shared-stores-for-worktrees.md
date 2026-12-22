# 0015 — One store for the worktrees of a repository

**Status:** accepted. Supersedes [0014](./0014-cross-project-sharing.md) for the worktrees of one
Git repository; 0014 still holds between unrelated projects.

## Context

[ADR 0014](./0014-cross-project-sharing.md) measured duplication between *different* projects
and found little in build output (0.05 GiB of 68.4 GiB of Rust `target`): each project's own
paths, features and profiles end up in its files. It did not measure the case that has become
common since: several worktrees of the *same* repository, one per branch or per coding agent
working in parallel, each with its own build directory. Their dependencies are compiled from
the same sources with the same settings, so much of their output is the same.

On ext4, the filesystem most developer machines use, nothing shares those copies: there is no
extent sharing ([ADR 0004](./0004-deduplication-without-hard-links.md)), and each managed
folder has a store of its own.

## Measurement

One machine (Linux, ext4 home, tmpfs for the experiment), Cargo and rustc 1.100.1. ripgrep
14.1.1 was cloned, a linked worktree added, and both built with `cargo build` (debug), one
after the other. Then the two `target` directories were compared the way stores keep data:
file-aligned blocks, deduplicated by hash, each compressed on its own with zstd level 3. The
scripts were run by hand; their numbers are below as measured.

| | Two stores | One shared store | Saved |
|---|---|---|---|
| Whole `target`, 128 KiB blocks | 190.3 MiB | 143.7 MiB | 46.6 MiB (24.5 %) |
| Whole `target`, 64 KiB blocks | 193.9 MiB | 143.3 MiB | 50.6 MiB (26.1 %) |
| `target/debug/build` only (no `incremental/`), 128 KiB | 111.3 MiB | 71.2 MiB | 40.1 MiB (36.0 %) |

Each `target` was 379 MiB on disk. 35.6 % of the second one's bytes were in files identical
to a file of the first, and 60.5 % in 4 KiB blocks found in the first. `incremental/` (115 MiB
each) is almost entirely different between the two.

This is one project at one moment, right after building the same commit twice. Worktrees on
diverging branches share less of their own crates' output, and the same of their
dependencies'. Every further worktree adds roughly what the second one did, so the saving
grows with the number of worktrees. Other ecosystems were not measured: `node_modules` installed
from the same lock file are expected to be close to identical, but that is an expectation, not
a measurement.

## Decision

The same directory in the checkouts of one Git repository shares one store:

* The **group** is chosen by the repository (its main working tree; a linked worktree points to
  it through its `.git` file) and the directory's path inside the checkout (`target`,
  `crates/core/target`, `node_modules`). Only the same directory is grouped: what `target` and
  `node_modules` hold has nothing in common.
* A **group container** holds `GROUP.json` (what the group is for), `store/` and `members/<id>/`,
  one per folder, with that folder's `ORIGIN.json`, journal and migration leftovers, as a
  container of its own would. In the store, each folder is a top-level directory named by its
  id. The [store format](../reference/store-format.md) does not change: the rescue tool extracts
  a shared store as one folder per member.
* **One `slimmy-fs serve` process** has the store open and serves every mounted member at its
  path, one FUSE session each; each mount shows its member's directory as its root and never
  the store's root or the other members. The process stays as long as a member is mounted or
  a request is in progress, then closes the store and exits.
* It takes requests on a **control socket** (abstract namespace, named after the store, only
  processes of the same user): mount a member, move a folder in (copy or in place), compare,
  move it out, remove a member, statistics, verification, compaction. The store is locked for
  one operation at a time, never for a whole transfer, so moving one folder in does not stall
  the builds running in the others. When no process serves the store, the engine opens it
  itself, the same requests carried out by the same code.
* Moving a folder in or out keeps every guarantee of [ADR 0005](./0005-migrations.md) and
  [ADR 0013](./0013-in-place-migration.md): the journal, the sealed placeholder, every file
  verified before its original goes, recovery that finishes or undoes. Only the member being
  moved is unavailable; the others stay mounted.
* Taking a member out removes its directory from the store and compacts the store, so that the
  blocks only it used come back. The group goes with its last member.
* On by default (`compression.share_worktrees`), on Linux, where the FUSE backend is.

## Alternatives

Cargo's own settings were read in its documentation (Cargo 1.100) before deciding; none is
offered as a [tuning](../reference/rules.md):

* **One `build.build-dir` per repository** (stable since 1.91, with `{workspace-path-hash}` and
  `{cargo-cache-home}` templates). Worktrees would share one build directory, so builds in two
  worktrees take turns: until Cargo's finer locking is stable, the whole directory is locked by
  one build at a time. With agents building in parallel, that trades disk space for waiting.
  The huacnlee/cargo fork makes the same choice by default; Slimmy recognizes its folders.
* **`cache.auto-clean-frequency`** (stable since 1.88) is already on by default, once a day,
  and only cleans Cargo's global caches, not targets.
* **`cargo clean gc`** is unstable.
* **`build.rustc-wrapper = "sccache"`** speeds up builds but adds a cache without making
  targets smaller.

Tools that replace Cargo or sit in front of it (Mr Boxington, the huacnlee/cargo fork) share
artifacts by hard links into each target; they are recognized and never moved, so that their
links keep sharing.

## Consequences

* A worktree's build directory costs what it does not have in common with the others. The
  savings each folder reports are measured as what its store grew by when it moved in.
* A damaged shared store affects every worktree of one repository instead of one folder: all
  of it is rebuildable, and it is limited to one repository, not the volume 0014 weighed.
* `slimmy compact` and `slimmy verify` on a member run while the members stay mounted. Compaction
  works in small steps (as for any mounted store), and the file operations that wait go in between; they wait for the
  whole verification.
* `slimmy status` splits the measured size of a shared store between its members in
  proportion to their size, so that totals count it once.
* Folders that already have a store of their own keep it; they join their group once restored
  and moved in again.
