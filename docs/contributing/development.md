# Developer guide

This page explains how to build Slimmy, run its programs without touching your own files, and
run the tests. Read the [contribution guide](./index.md) first: it lists the rules every
change follows.

## Requirements

| Tool | Version | Needed for |
| --- | --- | --- |
| Rust | 1.89 or newer; 1.100 for the desktop | everything |
| X11 and xkbcommon development files | — | the desktop application on Linux |
| FUSE 3 (`/dev/fuse`, `fusermount3`) | — | the FUSE backend and its tests on Linux |
| Node.js | 22 or newer | the documentation |
| pnpm | 12, pinned in `package.json` | the documentation (`corepack enable` installs it) |

On Debian or Ubuntu:

```sh
sudo apt install build-essential pkg-config fuse3 \
                 libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

On Fedora:

```sh
sudo dnf install gcc pkgconf fuse3 libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel
```

SQLite is compiled into the binaries, so no SQLite package is needed.

## Building

The repository is a Cargo workspace. Its default members are every crate except the desktop
application, so that the engine, the daemon and the CLI build on machines without a graphical
stack:

```sh
cargo build                      # CLI, daemon, mount helper, rescue tool, benchmark runner
cargo build -p slimmy-desktop    # the desktop application
cargo build --workspace          # everything
```

The programs land in `target/debug/`:

| Program | Crate | Role |
| --- | --- | --- |
| `slimmy` | `slimmy-cli` | command line |
| `slimmyd` | `slimmy-daemon` | background service |
| `slimmy-fs` | `slimmy-fuse` | serves one store at one mount point |
| `slimmy-rescue` | `slimmy-rescue` | extracts files from a store with no daemon |
| `slimmy-bench` | `slimmy-benchmarks` | benchmark runner |
| `slimmy-desktop` | `slimmy-desktop` | desktop application |

The daemon and the CLI look for `slimmy-fs` next to their own executable, so build the whole
default set before trying a managed folder.

## Running without touching your files

Slimmy keeps its configuration, its state database and its stores under your home directory.
While developing, point every one of those places at a throwaway directory:

```sh
export SANDBOX=$(mktemp -d)
export HOME=$SANDBOX XDG_CONFIG_HOME=$SANDBOX/.config XDG_DATA_HOME=$SANDBOX/.local/share \
       XDG_STATE_HOME=$SANDBOX/.local/state XDG_CACHE_HOME=$SANDBOX/.cache \
       XDG_RUNTIME_DIR=$SANDBOX/run SLIMMY_LANG=en
mkdir -p $XDG_RUNTIME_DIR && chmod 700 $XDG_RUNTIME_DIR
```

Then create something to work on inside the sandbox and use the programs as usual:

```sh
mkdir -p $SANDBOX/code/demo/node_modules/left-pad
echo '{"name":"demo"}' > $SANDBOX/code/demo/package.json
head -c 50M /dev/zero > $SANDBOX/code/demo/node_modules/left-pad/blob

cargo run -p slimmy-cli -- scan $SANDBOX/code
cargo run -p slimmy-daemon &          # slimmyd, listening on $XDG_RUNTIME_DIR/slimmy/daemon.sock
cargo run -p slimmy-cli -- status
cargo run -p slimmy-desktop           # talks to the same daemon
```

Remove the sandbox when you are done. If a managed folder is still mounted inside it, release
it first with `slimmy projects restore <path>`, or at least unmount it with
`fusermount3 -u <mount point>`.

::: warning Never point the sandbox at real data
Every command that changes files — `optimize`, `apply`, `projects add`, `projects restore`,
`compact`, `repair` — must only ever run on folders inside the sandbox, and `docker cleanup`
only against a disposable Docker engine. The scanner is read-only and can look at real
folders, but nothing else should while you develop.
:::

### Overriding single locations

Each of Slimmy's directories can also be set on its own. These variables take precedence over
the platform defaults and are what the integration tests use:

| Variable | Default on Linux | Holds |
| --- | --- | --- |
| `SLIMMY_CONFIG_DIR` | `$XDG_CONFIG_HOME/slimmy` | `config.toml`, `rules/` |
| `SLIMMY_DATA_DIR` | `$XDG_DATA_HOME/slimmy` | `state.db`, `stores/`, `logs/`, journals |
| `SLIMMY_RUNTIME_DIR` | `$XDG_RUNTIME_DIR/slimmy` | `daemon.sock`, pid files |
| `SLIMMY_LANG` | the configuration, then `LC_ALL`, `LC_MESSAGES`, `LANGUAGE`, `LANG` | interface language |

The defaults on other systems are listed in the
[configuration reference](../reference/configuration.md).

## Testing

```sh
cargo test                         # every crate except the desktop
cargo test --workspace             # including the desktop
cargo test -p slimmy-engine        # one crate
cargo test -p slimmy-i18n          # translations complete and consistent
```

Tests work in temporary directories only. Some depend on what the machine offers, and say
`skipped:` with the reason on their standard error when it is missing rather than failing:

| Needs | Tests | How to provide it |
| --- | --- | --- |
| `/dev/fuse` and `fusermount3` | `slimmy-fuse`, the end-to-end CLI and daemon tests | install `fuse3`; in a container, `--device /dev/fuse --cap-add SYS_ADMIN` |
| A Btrfs directory | `slimmy-storage` native compression | `SLIMMY_TEST_BTRFS_DIR=/path/on/btrfs` |
| A filesystem with extent sharing (Btrfs, XFS) | `slimmy-dedup` real merge | `SLIMMY_TEST_REFLINK_DIR=/path/on/xfs-or-btrfs` |

The variables must point to a writable directory you own on such a filesystem; the tests
create and remove their own subdirectories inside it. In CI a filesystem job creates them on
loop devices. Do not create loop devices or mount filesystems on your own machine for this:
it needs administrator rights, and the CI covers it.

### Docker

Docker tests never talk to the Docker daemon of the machine they run on. They use the fake
Engine API in `slimmy-docker` (`client::fake`): a Unix socket that returns the answers the
test gives it for each request and records every request it receives, so a test can check
exactly what Slimmy would have asked a real engine to do. Anything that must
run against a real engine uses a disposable one — a separate `dockerd` with its own data root,
or Docker-in-Docker — never the host's.

### Before sending a change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
pnpm spellcheck            # English everywhere except the translation catalogs (CSpell)
```

`cargo deny` checks licences, security advisories and the origin of every dependency. Install
it with `cargo install cargo-deny`.

Code, comments, documentation, commit messages and pull request titles are written in English;
only the Fluent catalogs in `crates/slimmy-i18n/locales/` hold other languages. A technical term
that CSpell does not know goes into `.cspell/project-words.txt`; text that is in another
language on purpose gets a `cspell:ignore` comment at the top of its file.

Commit messages and pull request titles follow
[Conventional Commits](https://www.conventionalcommits.org): `type(scope): summary`, for
example `fix(daemon): keep the schedule after a restart`. Enable the `commit-msg` hook once
with `git config core.hooksPath .githooks` (`pnpm install` at the root does it too).

## Documentation

The documentation is a VitePress site in `docs/`, part of the repository's pnpm workspace:

```sh
corepack enable
pnpm --dir docs install
sh .github/scripts/fetch-screenshots.sh   # the current screenshots, from the screenshots branch
pnpm --dir docs dev        # live preview on http://localhost:5173/slimmy/
pnpm --dir docs build      # what CI runs; fails on dead links
```

Write in plain English, describe what the program really does today, and check every number,
default and command against the code. Pages that describe an experimental backend or a
feature limited to some systems say so at the top.

## Screenshots

The screenshots of the README and of this site are taken by GitHub Actions, never on a
developer's machine: the [Screenshots workflow](https://github.com/ndnci/slimmy/actions/workflows/screenshots.yml)
builds the desktop application on a runner, captures every screen in English, light and dark,
and uploads them. "Publish screenshots" then stores them on the
[`screenshots` branch](https://github.com/ndnci/slimmy/tree/screenshots), kept as a single
commit so that the repository's history does not grow with images:

- on a pull request that changes the desktop application or its texts, `pr-<number>/` gets the
  captures and the pull request's description shows the screens that are new or changed:
  before, after, and the pixels that differ in red. A change below the noise threshold of
  anti-aliasing is not shown;
- after a merge to `main`, `current/` gets the new images, the presentation image is composed
  again and the documentation site is republished. When the pull request's branch was up to
  date, its captures are reused instead of being taken again.

Two captures of the same commit give the same images, so that a preview shows only what the
change does: the demo machine has a disk of its own, a fixed clock and pinned demo content (see
the comments at the top of `.github/scripts/screenshots.sh`).

Nothing is ever committed to `main` by these workflows, and the screenshots check is not
required for a merge.

## Benchmarks

`slimmy-bench` measures Slimmy on reproducible workloads and records the conditions of every
run. Its use is described on the [benchmarks page](../benchmarks/index.md). Results are only
ever published from real runs; a workload that cannot run on a machine is recorded as skipped
with the reason.

## Continuous integration

Every pull request and every change on `main` runs `.github/workflows/ci.yml`: formatting,
Clippy, the tests on Linux, macOS and Windows (desktop included), a build with the minimum
Rust version, the native backend tests on real Btrfs and XFS filesystems, `cargo deny`, the
documentation build, a container build that is not pushed, and an archive that is installed
into a throwaway home directory and uninstalled again. Its token can only read the
repository.

A change that cannot break the code starts none of these builds: text (`*.md`), the
documentation site (`docs/`), the funding file (`.github/FUNDING.yml`) and the spelling
dictionaries (`cspell.json`, `.cspell/`). On a pull request, the `changes` job reads the list of
changed files and the build and test jobs are skipped; the spelling check always runs, the
documentation build runs when `docs/` or `CHANGELOG.md` changed, and **CI ok** passes, so the pull
request can merge. On `main`, such a merge starts neither `ci.yml` nor the container image. The
list is written three times, in `ci.yml` (`paths-ignore` and the pattern of the `changes` job) and
in `container.yml`: change the three together.

## Releasing

Releases are cut by a maintainer, never automatically:

1. Move the `[Unreleased]` entries of `CHANGELOG.md` under a `## [X.Y.Z] - YYYY-MM-DD`
   heading and set `version` in the root `Cargo.toml` to `X.Y.Z`.
2. Commit, then tag `vX.Y.Z` and push the tag.
3. `.github/workflows/release.yml` checks that the tag, `Cargo.toml` and the changelog
   agree, builds every package on its own platform, and publishes the release with
   `SHA256SUMS`, an SBOM and build provenance attestations. The release notes are the
   changelog section, followed by whether each macOS and Windows package was signed.
   Versions with a suffix (`1.0.0-rc.1`) are marked as pre-releases; every other one is a
   regular release. Nothing is published
   unless the version check and every build passed.
4. The release then starts `.github/workflows/benchmarks.yml`, which publishes its results
   to the `benchmark-results` branch and the documentation.

`.github/workflows/container.yml` publishes the container image (`edge` from every change on
`main` that is not text alone, the version tags from a release tag).

macOS signing and notarization happen only when the `MACOS_CERTIFICATE`,
`MACOS_CERTIFICATE_PASSWORD`, `MACOS_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID` and
`APPLE_APP_PASSWORD` secrets are set. Windows packages are not signed yet.

## Where things are

The [architecture page](../architecture.md) describes every crate and how they work together.
Decisions that shaped the design are recorded in the [decision records](../adr/index.md).
