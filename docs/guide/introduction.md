# What is Slimmy?

Slimmy is a storage optimizer for developers' machines. It looks for the things that grow
without anyone noticing — `node_modules`, `target/`, virtual environments, Gradle and Maven
caches, Docker images and build cache — and gives the space back **without changing how you
work**.

<script setup>
import { withBase } from 'vitepress'
</script>

<img class="sl-hero-shot" :src="withBase('/screenshots/presentation.png')" alt="The Slimmy desktop application, its dashboard in the light and the dark theme">

The [desktop application](./desktop.md#screens) has a screenshot of every screen, and the
[benchmark results](../benchmarks/results.md) show what Slimmy measured on real projects.

## The problem

A few dozen projects are enough to fill a laptop. Each JavaScript project carries its own
`node_modules`; each Rust project its own `target/`; each worktree duplicates them again. The
usual fix is to delete them and rebuild, which costs time, network and the build you were
about to run.

## What Slimmy does

1. **Scan** — it finds your projects and their dependencies, build output and caches, and
   estimates what can be saved. A scan only reads.
2. **Plan** — it shows, for each folder, what it would do, why, how much it should save, and
   whether it can be undone.
3. **Optimize** — after you approve, it compresses folders *in place* and shares identical
   files, measuring the result on disk.
4. **Keep going** — a small background service does the same in the folders you approved,
   when the machine is idle, plugged in and not busy.

After optimization, `node_modules` is still `node_modules`. Every tool reads the same files at
the same paths. They simply take less space.

## What Slimmy does not do

* It never deletes anything on its own. Deleting a rebuildable folder is always an explicit
  choice you make for that folder.
* It never touches a folder you protected, or anything outside the places you let it scan.
* It never changes Docker's private files, and never removes a Docker volume during a cleanup.
* It never sends anything about you: no telemetry, no account. The only network request is
  the update check, when you ask for it.

## How it works, in one paragraph

![How Slimmy fits in: your tools use the same paths, Slimmy compresses and deduplicates the folders into checked stores](/diagrams/architecture-light.svg){.sl-light-only}
![How Slimmy fits in: your tools use the same paths, Slimmy compresses and deduplicates the folders into checked stores](/diagrams/architecture-dark.svg){.sl-dark-only}

On Linux, an optimized folder becomes a **Slimmy store**: compressed, content-addressed blocks
plus a log of the file tree, served at the original path by a small FUSE process. Identical
blocks are stored once, across all the folders of a store. On filesystems that compress
natively (Btrfs), Slimmy can use the filesystem's own compression instead. The details are in
[Storage backends](./backends.md) and [Architecture](../architecture.md).

## Where to go next

* [Getting started](./getting-started.md) — install and run a first scan.
* [Platform support](./platforms.md) — what works where, honestly.
* [Recovery](./recovery.md) — how your files stay reachable even if Slimmy is broken.
