# Contributing to Slimmy

Thank you for helping. Slimmy changes how people's files are stored, so every contribution is
held to one standard first: **it must never put a user's data at risk**. Everything else —
speed, features, polish — comes after that.

## Before you start

* For anything larger than a small fix, open an issue first so the approach can be agreed on.
* Security problems are **not** reported in issues: see [SECURITY.md](SECURITY.md).
* Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setting up

You need Rust 1.89 or newer, and 1.100 for the desktop application, which also needs the
X11 and xkbcommon development files on Linux:

```sh
sudo apt install libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev   # Debian, Ubuntu
sudo dnf install libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel # Fedora
```

FUSE tests need `/dev/fuse` and the `fusermount3` program (package `fuse3`). Documentation
needs Node.js 22 or newer and pnpm 12 (`corepack enable` installs the pinned version).

The complete guide, including how to run the daemon and the desktop against a throwaway home
directory, is in [docs/contributing/development.md](docs/contributing/development.md).

## The checks every change passes

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
pnpm --dir docs build        # when the documentation changed
```

`cargo build` and `cargo test` without `--workspace` leave the desktop application out, so
that the engine, the daemon and the CLI build on machines without a graphical stack.

## Rules of the code base

* **English everywhere** in code, comments, commit messages and documentation sources.
* **Every user-facing string goes through the catalogue** in `crates/slimmy-i18n/locales/`.
  Add the English message, then the same key in every other language; the i18n tests fail
  if a language is missing a message or uses different variables. If you cannot translate,
  say so in the pull request and a translator will help.
* **Errors carry a stable code** (`slimmy_core::Error::code`). Programs and scripts rely on
  those codes and on the CLI's exit codes: changing one is a breaking change.
* **`unsafe` only for operating-system calls** that have no safe wrapper, each block with a
  `// SAFETY:` comment that explains why it holds.
* **Tests never touch real data.** They work in temporary directories, never on the
  developer's home, never on the machine's Docker resources. A test that needs Docker,
  FUSE or a particular filesystem checks that it is available and says it is skipped
  otherwise.
* **Numbers are measured, never invented.** A benchmark that cannot run here is recorded as
  skipped with the reason; an estimate is always labelled as one.
* **No emoji** in the documentation or the interfaces. Documentation pages use Tabler icons
  through `<Icon name="…" />` and support statuses through `<Status kind="…">`
  (`docs/.vitepress/theme`).

## Commits and pull requests

`main` is protected: every change goes through a pull request, which must pass the **CI ok**
check and is squash-merged by the maintainer, so the pull request title becomes the commit
message.

* Use [Conventional Commits](https://www.conventionalcommits.org/): `feat(scanner): …`,
  `fix(fuse): …`, `docs: …`. The scope is the crate or area.
* Keep commits small and self-contained; each one builds and passes the tests.
* Describe in the pull request what changes for users, how you tested it, and anything you
  could not test (another platform, a filesystem you do not have).
* Changes to the store format, the IPC protocol, the configuration file or the rule format
  need a short ADR in [docs/adr/](docs/adr/) and a note in [CHANGELOG.md](CHANGELOG.md).

## Licence

By contributing you agree that your contribution is licensed under the terms of both the MIT
License and the Apache License 2.0, like the rest of Slimmy, without any additional terms.
