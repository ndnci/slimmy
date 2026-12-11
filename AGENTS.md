# AGENTS.md

Instructions for AI coding agents (and humans) working in this repository. Read it before
changing anything. [CONTRIBUTING.md](CONTRIBUTING.md) has the same rules for people.

## What Slimmy is

A storage optimizer for developers' machines. It finds dependencies, build artifacts and
caches, then compresses and deduplicates them **transparently** — the files stay where they
are and tools keep working — and can delete regenerable content when the user explicitly asks.
A daemon keeps doing it in folders the user approved; a CLI and a GPUI desktop application
drive it.

## Absolute rules

These are not style preferences. A change that breaks one of them is wrong even if every test
passes.

1. **Never risk user data.** Every operation that moves files is copy → verify → swap, with
   a journal so that a crash at any point leaves either the old or the new state, never a
   mix. Do not add a shortcut that skips verification.
2. **Never run anything destructive on a real machine** while developing: no cleanup,
   prune, migration, restore or `rm` outside a temporary directory. Tests and experiments use
   temporary directories and a throwaway `HOME` (see below), never the developer's files.
3. **Never touch the host's Docker resources** in tests or experiments. Docker tests talk to
   the fake Engine API in `slimmy-docker` (`client::fake`); anything run against a real daemon
   uses a disposable one (a separate `dockerd` or Docker-in-Docker), never the host's.
   Read-only analysis of the local daemon is acceptable.
4. **No privileged changes**: no `sudo`, no system configuration, no kernel modules, no
   mounting outside temporary directories.
5. **Automatic work never deletes.** Plans built by the daemon contain compression and
   deduplication only. Deletion always needs an explicit, per-item user decision.
6. **Never invent results.** Benchmarks are measured or recorded as skipped with the reason.
   Estimates are labelled as estimates. A feature that relies on a mock or an unverified
   assumption is not "done" and a backend not validated end to end is marked experimental.
7. **Never publish**: no release, tag, package or image upload, and no push other than a work
   branch, unless the maintainer asks for it explicitly. Pushing a work branch and opening its
   pull request is part of every task: see [Git workflow](#git-workflow).

## Language and commit conventions

- Everything in the repository is written in English: code, identifiers, comments,
  documentation, commit messages and pull request titles. The **Spelling** job (CSpell,
  `cspell.json`) enforces it; run `pnpm spellcheck` locally. Translation catalogs are the only
  files in other languages (`ignorePaths` in `cspell.json`).
- A technical term the dictionaries do not know goes into `.cspell/project-words.txt`. Text that
  is meant to be in another language (sample translations in tests or examples) gets a
  `cspell:ignore` comment at the top of its file listing those words, never an entry in the
  project words.
- Commit messages and pull request titles follow Conventional Commits:
  `type(scope): summary`, with type one of feat, fix, docs, style, refactor, perf, test, build,
  ci, chore or revert. The **PR title** check enforces it on the title, which becomes the squash
  commit on `main`; the `commit-msg` hook (`.githooks/commit-msg`, enabled by `pnpm install` at the
  root or once with `git config core.hooksPath .githooks`) enforces it on every local commit. Both run
  `.github/scripts/check-commit-message.sh`.

## Git workflow

`main` is protected: nobody commits or pushes to it directly, and a pull request merges only
once its **CI ok** check passes. History keeps one squash commit per pull request.

1. Start every task on a new branch from an up-to-date `main`:
   `git switch main && git pull --ff-only && git switch -c <type>/<short-topic>`
   (`feat`, `fix`, `docs`, `ci`, `refactor`, `test` or `chore`).
2. Commit on that branch and run the relevant checks locally.
3. Push the branch and open the pull request: `git push -u origin HEAD`, then
   `gh pr create` with a clear title (it becomes the squash commit's message) and description.
4. For the maintainer's own work, enable auto-merge: `gh pr merge --auto --squash`, then follow
   the checks with `gh pr checks --watch`. The pull request merges by itself once they pass.
5. If a check fails, fix it with new commits on the same branch. Never bypass the checks.
6. Finish every task by giving the pull request's link.

Pull requests from other contributors are reviewed and merged by the maintainer by hand.
Pushing anything other than a work branch (`main`, tags, releases, packages) still needs an
explicit request. Dependabot pull requests merge by themselves once the required checks
pass (`dependabot-auto-merge.yml`).

## Conventions

* English in code, comments, commits and documentation sources.
* Every user-facing string is a Fluent message in `crates/slimmy-i18n/locales/*.ftl`, present
  in all ten languages with the same variables. `cargo test -p slimmy-i18n` checks it.
* Errors are `slimmy_core::Error`; each variant has a stable `code()` and the CLI maps codes to
  documented exit codes (`crates/slimmy-cli/src/lib.rs`). Never change an existing code.
* Conventional Commits (`feat(engine): …`, `fix(fuse): …`), small and self-contained.
* `unsafe` only for operating-system calls, each block preceded by a `// SAFETY:` comment.
* No emoji in the documentation or the interfaces: the docs use Tabler icons through
  `<Icon name="…" />` and `<Status kind="…">` (`docs/.vitepress/theme`).
* Formatting: `rustfmt.toml` (width 150). Lints: `clippy -D warnings`.

## Commands

```sh
# Every Linux build of the desktop needs: libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace              # everything; FUSE tests need /dev/fuse and fusermount3
cargo test                          # everything except the desktop (default members)
cargo test -p slimmy-i18n           # translations complete and consistent
cargo deny check                    # licences, advisories, sources
pnpm --dir docs install && pnpm --dir docs build   # documentation
```

Running the programs without touching your own files:

```sh
export SANDBOX=$(mktemp -d)
export HOME=$SANDBOX XDG_CONFIG_HOME=$SANDBOX/.config XDG_DATA_HOME=$SANDBOX/.local/share \
       XDG_STATE_HOME=$SANDBOX/.local/state XDG_CACHE_HOME=$SANDBOX/.cache \
       XDG_RUNTIME_DIR=$SANDBOX/run SLIMMY_LANG=en
cargo run -p slimmy-cli -- scan
```

## Architecture

```
crates/
  slimmy-core         domain model: errors, configuration, sizes, plans, progress (no I/O deps)
  slimmy-i18n         Fluent catalogues for all interfaces, 10 languages
  slimmy-platform     OS layer: volumes and capabilities, physical sizes, activity, pressure,
                      safe filesystem primitives, service registration
  slimmy-ecosystems   declarative adapters (builtin.toml) and user rule files
  slimmy-scanner      read-only scan and savings estimates
  slimmy-compression  block codecs (zstd, lz4), BLAKE3, sampling estimator
  slimmy-dedup        duplicate finding and kernel extent sharing (no hard links)
  slimmy-storage      store format (FORMAT, log/, seg/), SQLite index, backends, transfer
  slimmy-fuse         `slimmy-fs`: serves one store at one mount point, own process
  slimmy-engine       scan → plan → apply, adopt/restore, migrations journal, history
  slimmy-docker       Engine API and CLI analysis, protected selective cleanup, BuildKit
  slimmy-ipc          versioned JSON-lines protocol over a user-only Unix socket
  slimmy-daemon       `slimmyd`: automatic cycles, mount supervision, protocol server
  slimmy-cli          `slimmy`
  slimmy-desktop      GPUI application (not a default member: needs a graphical stack)
  slimmy-rescue       `slimmy-rescue`: extracts files from a store with no daemon or index
  slimmy-benchmarks   `slimmy-bench`: reproducible benchmark runner and report generator
  slimmy-update       update check and self-update of script installs (curl, no network crate)
docs/                 VitePress site; docs/adr/ holds the architecture decisions
packaging/            Linux, macOS and Windows packaging; Docker image
```

Key invariants, with where they are enforced:

* The metadata log and the segments are the source of truth; `index.db` can always be rebuilt
  from them (`slimmy-storage`). The rescue tool reads only the log and segments.
* Every block read is checked against its BLAKE3 hash (`format::ChunkHeader::open`).
* Mount helpers outlive the daemon (`KillMode=process`), so stopping the daemon never cuts
  access to files.
* The scanner never writes, never follows symbolic links, and never crosses into network,
  removable or virtual filesystems.
* Docker volumes are never part of a cleanup; resources are re-checked just before removal.

The store format is specified in [docs/reference/store-format.md](docs/reference/store-format.md)
and decisions are recorded in [docs/adr/](docs/adr/).

## Screenshots

README and documentation screenshots are generated by GitHub Actions in English and stored on
the `screenshots` branch. Never capture them on a developer's machine, never commit generated
screenshots to a work branch, and never push to the `screenshots` branch by hand.
