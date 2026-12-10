# 0008 — Docker through its public interfaces

**Status:** accepted

## Context

Docker data is often the largest consumer of space on a developer machine. Its internal
directories (overlay2, containerd snapshotters, volume data) are private implementation
details; changing them behind Docker's back corrupts it.

## Decision

* Slimmy uses only the Engine API and the `docker` CLI (Buildx for builders). It never reads
  or writes Docker's own files.
* Volumes are never part of a cleanup. Removing one is a separate command that names it.
* Nothing is removed with `force` or with a blanket prune. Each resource is checked again
  against fresh data immediately before it is removed.
* Sizes reported by Docker are labelled as Docker's figures; freed space is measured.
* What Coolify manages is protected, and Coolify's own retention stays in charge.
* Remote contexts are analyzed but cleaned only when listed in
  `docker.allowed_remote_contexts`.

## Consequences

* Slimmy cannot reclaim space that Docker itself would not free.
* The tests run against a fake Engine API that records every request. Validation against a
  disposable real daemon (Docker-in-Docker) is still to be added; until then cleanup is
  covered by those tests and by the re-check before each removal, not by an end-to-end run.
