# 0012 — Automatic work never deletes

**Status:** accepted, completed by [0017](./0017-automatic-compaction.md)

## Context

Deleting `node_modules` or `target/` frees the most space, and tools can rebuild them. But a
deletion is irreversible, costs a rebuild, may need a network that is not there, and can hit a
directory a tool was about to use.

## Decision

* Automatic work (the daemon) only compresses and deduplicates, which are reversible, and only
  in folders the user approved.
* Deleting regenerable content is always a separate, explicit, per-item decision in the
  desktop or the CLI, with the irreversibility stated.
* Protected folders are never changed by anything.

## Consequences

* Automatic savings are smaller than an aggressive cleaner's; in exchange the daemon can run
  unattended without ever surprising the user.
