# Contributing

Thank you for helping. Slimmy changes how people's files are stored, so every contribution is
held to one standard first: **it must never put a user's data at risk**. Speed, features and
polish come after that.

* For anything larger than a small fix, [open an issue](https://github.com/ndnci/slimmy/issues/new/choose)
  first so the approach can be agreed on.
* Security problems are reported privately: see [Security](../security/).
* Everyone taking part follows the
  [Code of Conduct](https://github.com/ndnci/slimmy/blob/main/CODE_OF_CONDUCT.md).

## Where to start

* [Development](./development.md): building, testing, and running Slimmy without touching your
  own files.
* [Translation](./translation.md): adding or improving a language.
* [Architecture](../architecture.md) and the [decision records](../adr/): how it fits together
  and why.

## The checks every change passes

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
pnpm --dir docs build        # when the documentation changed
```

Continuous integration runs the same checks on Linux, macOS and Windows.

## Rules of the code base

* **English everywhere** in code, comments, commit messages and documentation sources.
* **Every user-facing string goes through the catalogue** in `crates/slimmy-i18n/locales/`, in
  all ten languages with the same variables.
* **Errors carry a stable code.** Scripts rely on error codes and exit codes: changing one is
  a breaking change.
* **`unsafe` only for operating-system calls**, each block with a `// SAFETY:` comment.
* **Tests never touch real data**: temporary folders only, never your home folder, never the
  machine's Docker resources (Docker tests use the fake Engine API in `slimmy-docker`).
* **Numbers are measured, never invented.** An estimate is labelled as one; a benchmark that
  cannot run is recorded as skipped, with the reason.
* **Nothing is "done" on an assumption.** A backend not validated end to end is marked
  experimental.

## Commits and pull requests

* [Conventional Commits](https://www.conventionalcommits.org/): `feat(scanner): …`,
  `fix(fuse): …`, `docs: …`. The scope is the crate or area.
* Small, self-contained commits; each one builds and passes the tests.
* In the pull request: what changes for users, how you tested it, and what you could not test.
* Changes to the store format, the protocol, the configuration or the rule format need an ADR
  and a changelog entry.

By contributing you agree that your contribution is licensed under both the MIT License and the
Apache License 2.0, like the rest of Slimmy.
