<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg">
    <img src="assets/brand/logo-light.svg" alt="Slimmy" width="320">
  </picture>
</p>

<p align="center"><strong>Build more. Store less.</strong></p>

<p align="center">
  <a href="https://github.com/ndnci/slimmy/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/ndnci/slimmy/actions/workflows/ci.yml/badge.svg"></a>
  <a href="#licence"><img alt="Licence: MIT or Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20or%20Apache--2.0-0f9d76"></a>
</p>

Slimmy is a storage optimizer for developers' machines. It finds the dependencies, build
artifacts and caches that fill your disk — `node_modules`, `target/`, `vendor/`, `.venv`,
Gradle and Go caches, Docker images and build cache — then compresses and deduplicates them
**where they are**. The files keep their paths and your tools keep working. A background
service keeps doing it in the folders you approve, and anything regenerable can be deleted
when you explicitly ask.

> [!IMPORTANT]
> Slimmy is in early development and nothing has been released yet. Linux is the reference
> platform; macOS and Windows support is implemented in part and not yet verified. See
> [platform support](https://ndnci.github.io/slimmy/guide/platforms) for exactly what works
> where.

## Principles

* **Your data comes first.** Every operation copies, verifies, then swaps, with a journal: a
  crash or a full disk at any moment leaves the old state or the new one, never a mix. Every
  block is checked against its BLAKE3 hash when it is read.
* **Automatic work never deletes.** The daemon only compresses and deduplicates. Deleting
  anything needs your decision, item by item.
* **Reversible.** Any optimized folder goes back to an ordinary folder with one command. If
  Slimmy itself is gone, `slimmy-rescue` extracts the files from a store with nothing else.
* **Measured, not promised.** Savings are measured on disk after each action; estimates are
  labelled as estimates. No telemetry; the only network request is the update check, when you ask for it.

## Quick start

On Linux, for your user only (no root needed):

```sh
curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh | sh
```

Transparent compression needs FUSE 3 (`sudo apt install fuse3`). Then:

```sh
slimmy scan                  # read-only: what takes space and what could be saved
slimmy optimize --dry-run    # the plan, without doing anything
slimmy optimize              # the plan, a confirmation, then the work
slimmy status                # what is managed and what was saved

slimmy projects add ~/code   # approve a folder for automatic work
slimmy daemon install        # keep it optimized in the background

slimmy projects restore --all   # undo everything
```

Or open **Slimmy** from your applications menu: a guided first run takes you from the scan to
the first optimization, and nothing changes before you approve the plan.

## Features

* **Scanner** — read-only, follows no symbolic link, never crosses into network, removable or
  virtual filesystems, counts hard-linked files once.
* **Transparent compression** — managed folders are served from a content-addressed,
  compressed store (Zstandard or LZ4) through a FUSE mount, at the same path.
* **Deduplication** — identical blocks are stored once inside a store; across ordinary files,
  the kernel's extent sharing is used where the filesystem has it. Never hard links.
* **Daemon** — automatic cycles in approved folders only, held back when you are on battery,
  when the machine is busy or low on memory, or when a folder is in use.
* **Docker** — analysis through the Engine API, selective cleanup that protects running,
  labelled, pinned, Compose and Coolify resources and the last images of each repository,
  never touches volumes, and checks everything again just before removal. BuildKit cache
  management included.
* **Desktop application** — dashboard, projects, Docker, storage, activity and settings,
  light and dark themes, keyboard navigation, system notifications and a tray icon on Linux.
* **CLI** — JSON output, stable exit codes, shell completions and manual pages.
* **Ten languages** — English, French, German, Spanish, Italian, Portuguese, Turkish,
  Russian, Chinese and Japanese.

## Ecosystems

Rust, JavaScript and TypeScript, PHP, Python, C and C++, Android, JVM (Gradle, Maven), Go,
.NET, Swift, Zig, Dart and Flutter, Ruby, Elixir, and Docker. Every match rests on a manifest
or a marker file, never on a folder name alone, and you can add your own
[rules](https://ndnci.github.io/slimmy/reference/rules) in TOML.

## Storage backends

| Backend | Platforms | Status |
| --- | --- | --- |
| Slimmy store over FUSE | Linux | Validated end to end |
| Btrfs native compression | Linux | Experimental |
| NTFS compression | Windows | Experimental |
| Extent sharing (deduplication) | Linux, Btrfs and XFS | Experimental |
| ZFS compression | Linux, macOS | Reported, never changed |

Experimental backends are off unless you set `compression.experimental_backends = true`.

## Architecture

A Cargo workspace of focused crates: a domain core with no I/O, an OS layer, the scanner, the
compression, deduplication and storage layers, the engine (scan → plan → apply, with
crash-safe migrations), the daemon and its local protocol, the CLI, the rescue tool, the
desktop application built with [GPUI](https://www.gpui.rs/), and a benchmark runner. The store
format is [specified](https://ndnci.github.io/slimmy/reference/store-format) and every design
decision is recorded in [docs/adr](docs/adr/).

More in the [architecture overview](https://ndnci.github.io/slimmy/architecture).

## Benchmarks

Benchmarks run on GitHub Actions for every release: real builds (Rust, JavaScript, Python, C,
PHP, Go, Java), a compression matrix and filesystem micro-benchmarks, each on the original disk
and on Slimmy's backends. The results, the conditions they were measured under and every raw
file are published on the [results page](https://ndnci.github.io/slimmy/benchmarks/results)
and the [`benchmark-results` branch](https://github.com/ndnci/slimmy/tree/benchmark-results).
Nothing is estimated there; on your own folders, `slimmy scan` estimates what Slimmy would save
and labels it as an estimate. See [how benchmarks are produced](https://ndnci.github.io/slimmy/benchmarks/).

## Documentation

* [Getting started](https://ndnci.github.io/slimmy/guide/getting-started)
* [Installation](https://ndnci.github.io/slimmy/guide/installation)
* [Command line reference](https://ndnci.github.io/slimmy/reference/cli)
* [Configuration](https://ndnci.github.io/slimmy/reference/configuration)
* [Backup and recovery](https://ndnci.github.io/slimmy/guide/recovery)
* [Security model](https://ndnci.github.io/slimmy/security/)

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the
[developer guide](https://ndnci.github.io/slimmy/contributing/development) first; security
issues go through [SECURITY.md](SECURITY.md), never public issues.

## Licence

Slimmy is dual-licensed under the [MIT licence](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option. Third-party notices are in
[NOTICE](NOTICE).
