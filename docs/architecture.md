# Architecture

Slimmy is one Rust workspace ([ADR 0001](./adr/0001-monorepo.md)): a domain model, an engine,
several storage backends, and the programs built on them. This page shows how the parts fit
and where each guarantee is enforced. Decisions and their reasons are in the
[architecture decision records](./adr/).

## Processes

```text
 slimmy-desktop ──┐                              ┌── slimmy-fs  (one per managed folder,
                  │  JSON lines over a           │               serves its store at the path)
 slimmy (CLI) ────┼─ user-only Unix socket ──► slimmyd ──┤
                  │  (or in-process engine       │
 scripts --json ──┘   when no daemon runs)       └── Docker Engine API (local socket)

 slimmy-rescue: reads stores directly, needs none of the above
```

* **`slimmyd`** — the daemon: automatic cycles, mount supervision, disk-pressure checks, the
  protocol server. Runs as the user.
* **`slimmy-fs`** — the FUSE helper. One process per managed folder, started detached so that
  it outlives the daemon (`KillMode=process`): stopping or crashing the daemon never cuts
  access to files ([ADR 0006](./adr/0006-processes.md)).
* **`slimmy`** and **`slimmy-desktop`** — clients. With a daemon they ask it; without one, they
  open the engine themselves. Either way, a machine-wide lock ensures one writer at a time.
* **`slimmy-rescue`** — standalone; depends only on the store format.

## Crates

| Crate | Role |
|---|---|
| `slimmy-core` | Domain model: errors with stable codes, configuration, sizes, plans, progress. No I/O dependencies. |
| `slimmy-i18n` | Fluent catalogues for every interface, ten languages. |
| `slimmy-platform` | The operating-system layer: volumes and capabilities, physical sizes, open-file detection, load and battery, safe filesystem primitives, service registration. |
| `slimmy-ecosystems` | Declarative adapters (`builtin.toml`) and user rule files. |
| `slimmy-scanner` | Read-only scan and savings estimates. |
| `slimmy-compression` | Block codecs (zstd, lz4), BLAKE3, the sampling estimator. |
| `slimmy-dedup` | Duplicate finding and kernel extent sharing. |
| `slimmy-storage` | The store format, its SQLite index, native backends, tree transfer. |
| `slimmy-fuse` | `slimmy-fs`, and starting, inspecting and stopping mounts. |
| `slimmy-engine` | Scan → plan → apply; adopt, restore and recover; the history. |
| `slimmy-docker` | Engine API client, analysis, protections, selective cleanup, BuildKit. |
| `slimmy-ipc` | The versioned protocol, client and server. |
| `slimmy-daemon` | `slimmyd`. |
| `slimmy-cli` | `slimmy`. |
| `slimmy-desktop` | The GPUI application. Not a default member of the workspace, so the rest builds without a graphical stack. |
| `slimmy-rescue` | `slimmy-rescue`. Builds `slimmy-storage` without its index feature: no SQLite. |
| `slimmy-benchmarks` | `slimmy-bench`. |
| `slimmy-update` | The update check (one HTTPS request through `curl`), how this copy was installed, and updating it when the install script did. |

## The flow of an optimization

1. **Scan** (`slimmy-scanner`): walk the roots, recognize projects with the adapters, measure
   each target (apparent, physical and shared bytes, each inode once), classify it hot, warm
   or cold, sample its content to estimate compression, find duplicates. Nothing is written.
2. **Plan** (`slimmy-engine::plan`): for each target, choose a backend for the volume it is on,
   and propose actions with their estimated saving, risk and reversibility. Automatic plans
   are filtered to approved folders and never contain deletions.
3. **Apply** (`slimmy-engine::apply`): re-validate each action against the machine as it is
   now, run it, measure its real effect, record it in the history. One failure never stops the
   others.

## Where each guarantee is enforced

| Guarantee | Where |
|---|---|
| The log and the segments are the source of truth; `index.db` can be rebuilt | `slimmy-storage` (`store::recovery`) |
| Every block read is checked against its hash | `format::ChunkHeader::open` |
| A migration leaves the old or the new state, never a mix | `slimmy-engine::migrate` (journal, recovery) |
| Nothing is moved from under a running process | `slimmy-platform::activity`, `migrate::ensure_idle` |
| The scanner never writes, never follows links, never leaves local disks | `slimmy-scanner` |
| Automatic plans never delete | `slimmy-engine::plan` (`automatic`), tested |
| `--yes` never selects a deletion | `slimmy-cli` (`optimize`), tested |
| Docker volumes are never part of a cleanup; resources are re-checked before removal | `slimmy-docker::execute` |
| Only the user can reach the daemon | `slimmy-ipc::transport` (socket modes, peer credentials) |
| No telemetry | `slimmy-core::config` rejects it; no networking dependency: the update check runs `curl` (`slimmy-update`) |

## Storage

A managed folder lives in a *container* on the same filesystem as the folder:
`ORIGIN.json` (where it is served), `JOURNAL.json` (during an operation), `mount.log` and the
store itself. These plain files are what Slimmy manages; the state database only holds the
history. The store format is specified in [Store format](./reference/store-format.md).
