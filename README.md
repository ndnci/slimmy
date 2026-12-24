<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg">
    <img src="assets/brand/logo-light.svg" alt="Slimmy" width="380">
  </picture>
</p>

<p align="center">
  <strong>Build more. Store less.</strong><br>
  Finds the dependencies, builds and caches that fill a developer's disk, and compresses them
  where they are — without breaking a single tool.
</p>

<p align="center">
  <a href="https://github.com/ndnci/slimmy/actions/workflows/ci.yml"><img src="https://github.com/ndnci/slimmy/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/ndnci/slimmy/releases"><img src="https://img.shields.io/github/v/release/ndnci/slimmy?include_prereleases&amp;color=0b7a45&amp;label=release" alt="Latest release"></a>
  <a href="https://ndnci.github.io/slimmy/"><img src="https://img.shields.io/badge/docs-ndnci.github.io%2Fslimmy-0b7a45" alt="Documentation"></a>
  <a href="https://ndnci.github.io/slimmy/benchmarks/results"><img src="https://img.shields.io/badge/benchmarks-measured%20on%20CI-0b7a45" alt="Benchmarks"></a>
  <a href="https://github.com/ndnci/slimmy/pkgs/container/slimmy"><img src="https://img.shields.io/badge/ghcr.io-ndnci%2Fslimmy-0b7a45" alt="Container image"></a>
  <a href="#licence"><img src="https://img.shields.io/badge/licence-MIT%20or%20Apache--2.0-0b7a45" alt="Licence: MIT or Apache-2.0"></a>
</p>

<p align="center">
  <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/presentation.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/presentation.png" alt="Slimmy's desktop application in light and dark mode" width="100%"></a>
</p>

---

Slimmy is a storage optimizer for developers' machines. `node_modules`, `target/`, `vendor/`,
`.venv`, Gradle and Go caches, Docker images and build cache: it finds them, then compresses and
deduplicates them **where they are**. The files keep their paths, so Cargo, npm, your IDE, your
file watchers and your AI agents keep working. A background service keeps doing it in the
folders you approve, and anything that can be rebuilt is deleted only when you choose it, item
by item.

## Quick start

On Linux, for your user only (no root needed):

```sh
curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh | sh
```

Transparent compression needs FUSE 3 (`sudo apt install fuse3`). Then open **Slimmy** from your
applications menu — a guided first run goes from the scan to the first optimization, and nothing
changes before you approve the plan — or use the command line:

```sh
slimmy scan                  # read-only: what takes space and what could be saved
slimmy optimize              # the plan, a confirmation, then the work
slimmy projects add ~/code   # approve a folder for automatic work
slimmy daemon install        # keep it optimized in the background
slimmy update                # look for a new version and install it
slimmy projects restore --all   # undo everything
```

Packages for Debian, Fedora, the AppImage, macOS and Windows are attached to every
[release](https://github.com/ndnci/slimmy/releases); see [Installation](https://ndnci.github.io/slimmy/guide/installation).

## Features

- **Transparent compression** — a managed folder moves into a content-addressed, compressed
  store (Zstandard or LZ4) served at the same path through FUSE. Every block is checked against
  its BLAKE3 hash each time it is read.
- **Deduplication** — identical blocks are stored once; across ordinary files, the kernel's
  extent sharing where the filesystem has it. Never hard links.
- **Knows your projects** — Rust, JavaScript and TypeScript, PHP, Python, C and C++, Android,
  JVM, Go, .NET, Swift, Zig, Dart, Ruby, Elixir and Docker. Every match rests on a manifest or a
  marker file, never on a folder name alone; add your own [rules](https://ndnci.github.io/slimmy/reference/rules) in TOML.
- **Safe at every step** — copy, verify, then swap, with a journal: a crash or a full disk at
  any moment leaves the old state or the new one, never a mix. Nothing is moved from under a
  running program.
- **Automatic work never deletes** — the daemon only compresses and deduplicates, in approved
  folders, and holds back on battery, under load, when memory is short or a folder is in use.
- **Reversible** — any folder goes back to an ordinary one with a click or a command. If
  Slimmy itself is gone, `slimmy-rescue` extracts the files from a store with nothing else.
- **Docker, carefully** — analysis through the Engine API, cleanup that protects running,
  labelled, pinned, Compose and Coolify resources, never touches volumes, and checks everything
  again just before removal. BuildKit cache management included.
- **Desktop and command line** — a native [GPUI](https://www.gpui.rs/) application with light
  and dark themes, keyboard navigation and notifications; a CLI with JSON output, stable exit
  codes and completions. Ten languages.
- **Updates in one step** — `slimmy update` or Settings, then Updates. The check is the only
  network request Slimmy makes, and only when you ask or turn it on. No telemetry.

## Screenshots

Screenshots follow your GitHub theme (light or dark). Click one to open it full size.

<table>
  <tr>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/dashboard-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/dashboard-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/dashboard-light.png" alt="Dashboard"></picture></a><p align="center"><sub><b>Dashboard</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/dashboard-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/dashboard-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/projects-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/projects-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/projects-light.png" alt="Projects"></picture></a><p align="center"><sub><b>Projects</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/projects-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/projects-dark.png">dark</a></sub></p></td>
  </tr>
  <tr>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/docker-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/docker-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/docker-light.png" alt="Docker"></picture></a><p align="center"><sub><b>Docker</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/docker-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/docker-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/storage-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/storage-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/storage-light.png" alt="Storage"></picture></a><p align="center"><sub><b>Storage</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/storage-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/storage-dark.png">dark</a></sub></p></td>
  </tr>
  <tr>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/onboarding-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/onboarding-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/onboarding-light.png" alt="First-run guide"></picture></a><p align="center"><sub><b>First-run guide</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/onboarding-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/onboarding-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/activity-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/activity-dark.png"><img src="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/activity-light.png" alt="Activity"></picture></a><p align="center"><sub><b>Activity</b> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/activity-light.png">light</a> · <a href="https://raw.githubusercontent.com/ndnci/slimmy/screenshots/current/activity-dark.png">dark</a></sub></p></td>
  </tr>
</table>

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/public/diagrams/architecture-dark.svg">
    <img src="docs/public/diagrams/architecture-light.svg" alt="Your tools use the same paths; Slimmy detects projects, compresses and deduplicates their folders into checked stores served at the same path" width="760">
  </picture>
</p>

A Cargo workspace of focused crates: a domain core with no I/O, an OS layer, the scanner, the
compression, deduplication and storage layers, the engine (scan → plan → apply, with
crash-safe migrations), the daemon and its local protocol, the CLI, the rescue tool and the
desktop application. The store format is [specified](https://ndnci.github.io/slimmy/reference/store-format)
and every design decision is recorded in [docs/adr](docs/adr/). More in the
[architecture overview](https://ndnci.github.io/slimmy/architecture).

## Benchmarks

<!-- benchmarks:start -->
Benchmarks run on GitHub Actions for every release: real builds (Rust, JavaScript, Python, C,
PHP, Go, Java), a compression matrix and filesystem micro-benchmarks, each on the original disk
and on Slimmy's backends. Every figure is measured — nothing is estimated or extrapolated — and
comes with the machine it was measured on: see the
[results page](https://ndnci.github.io/slimmy/benchmarks/results) and every raw file on the
[`benchmark-results` branch](https://github.com/ndnci/slimmy/tree/benchmark-results).

<p align="center">
  <a href="https://ndnci.github.io/slimmy/benchmarks/results"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/benchmark-results/latest/storage-dark.svg">
    <img src="https://raw.githubusercontent.com/ndnci/slimmy/benchmark-results/latest/storage-light.svg" alt="Disk space of real development directories before and after Slimmy, as measured by the latest benchmark run" width="100%">
  </picture></a>
</p>

<p align="center">
  <a href="https://ndnci.github.io/slimmy/benchmarks/results"><picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ndnci/slimmy/benchmark-results/latest/build-performance-dark.svg">
    <img src="https://raw.githubusercontent.com/ndnci/slimmy/benchmark-results/latest/build-performance-light.svg" alt="Build time with the managed directory on Slimmy, relative to the original filesystem, as measured by the latest benchmark run" width="100%">
  </picture></a>
</p>
<!-- benchmarks:end -->

## Platforms

Linux is the reference platform: everything above is tested there end to end. On macOS and
Windows, scans, cleanups on request and the desktop application are built and tested in CI but
not yet verified on real machines, and transparent compression is not available yet. See [platform support](https://ndnci.github.io/slimmy/guide/platforms)
for exactly what works where.

| Install | |
| --- | --- |
| Linux, any distribution | `curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh \| sh` |
| Debian, Ubuntu / Fedora | `.deb` / `.rpm` packages of the [release](https://github.com/ndnci/slimmy/releases) |
| Linux, portable | AppImage of the release |
| macOS / Windows | DMG / MSI installer of the release |
| Container (reports, Docker cleanup, rescue) | `docker run --rm ghcr.io/ndnci/slimmy:edge --help` |

## Documentation

**<https://ndnci.github.io/slimmy/>** — getting started, the desktop application, automatic
optimization, Docker, recovery, the CLI and configuration references, the security model and
the architecture.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md) and
the [developer guide](https://ndnci.github.io/slimmy/contributing/development) first; security
issues go through [SECURITY.md](SECURITY.md), never public issues.

You can also support the project through [GitHub Sponsors](https://github.com/sponsors/ndnci):
give once or every month to NDNCI, the organization that makes Slimmy.

## Licence

Slimmy is dual-licensed under the [MIT licence](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option. Third-party notices are in
[NOTICE](NOTICE).
