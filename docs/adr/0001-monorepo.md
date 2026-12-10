# 0001 — One repository

**Status:** accepted

## Context

Slimmy has a storage engine, a daemon, a CLI, a desktop application, a rescue tool, a
benchmark runner and documentation. They share types and a store format that must never drift
apart: a size shown by the desktop must mean what the CLI means, and the rescue tool must read
exactly what the engine writes.

## Decision

One repository. A Cargo workspace with one crate per responsibility (`crates/`), and a pnpm
workspace for the VitePress documentation (`docs/`). The desktop application is a workspace
member but not a default member, so `cargo build` and `cargo test` work on servers without a
graphical stack.

## Consequences

* A change to the format, the protocol or the configuration is made, tested and reviewed in
  one place, together with its documentation.
* Versions move together: every binary of a release has the same version.
* CI builds more on each change; the cost is accepted for the consistency.
