# 0006 — Processes: helpers outlive the daemon

**Status:** accepted

## Context

If closing the desktop, upgrading Slimmy or a daemon crash unmounted managed directories,
every build in progress would fail and users would lose trust instantly.

## Decision

* Each managed directory is served by its own `slimmy-fs` process.
* The daemon (`slimmyd`) starts and supervises those helpers, runs automatic cycles and serves
  the local protocol. Its service definition uses `KillMode=process` so that stopping it leaves
  the helpers running.
* The desktop and the CLI are clients. Closing them never stops background work.
* The daemon runs as the user, never as root.

## Consequences

* Restarting or upgrading the daemon does not unmount anything. A helper started by an older
  version keeps serving its directory until that directory is unmounted.
* The daemon checks the mounts on every tick and starts again a helper that died; until then
  the directory answers errors rather than appearing empty (it is sealed, see ADR 0005).
