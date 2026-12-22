# Architecture decision records

Short records of the decisions that shape Slimmy: the context, what was decided, and what it
costs. A decision is changed by a new record that supersedes the old one, never by editing it.

| # | Decision | Status |
|---|---|---|
| [0001](./0001-monorepo.md) | One repository: a Cargo workspace and the documentation | Accepted |
| [0002](./0002-transparent-compression-backends.md) | A FUSE-served store as the reference backend, native compression where it is safe | Accepted |
| [0003](./0003-store-format.md) | Log and segments are the truth; the SQLite index is derived | Accepted |
| [0004](./0004-deduplication-without-hard-links.md) | Deduplicate with extent sharing, never hard links | Accepted |
| [0005](./0005-migrations.md) | Copy, verify, then swap, with a journal | Accepted, amended by 0013 |
| [0006](./0006-processes.md) | Mount helpers outlive the daemon; interfaces are only clients | Accepted |
| [0007](./0007-local-protocol.md) | JSON lines over a user-only Unix socket | Accepted |
| [0008](./0008-docker.md) | Docker through its public interfaces only | Accepted |
| [0009](./0009-licensing.md) | MIT OR Apache-2.0, with an audited dependency tree | Accepted |
| [0010](./0010-gpui.md) | GPUI for the desktop application | Accepted |
| [0011](./0011-i18n.md) | Fluent catalogues shared by every interface | Accepted |
| [0012](./0012-automation-never-deletes.md) | Automatic work never deletes | Accepted, completed by 0017 |
| [0013](./0013-in-place-migration.md) | Move a folder in place, batch by batch, when the disk is nearly full | Accepted |
| [0014](./0014-cross-project-sharing.md) | No shared store per volume for now: duplicates across projects are mostly packages, which their tools can share | Deferred; superseded for worktrees by 0015 |
| [0015](./0015-shared-stores-for-worktrees.md) | The worktrees of one repository share one store, served by one process | Accepted |
| [0016](./0016-detached-stores.md) | Recover detached stores through explicit commands | Accepted |
| [0017](./0017-automatic-compaction.md) | Compact stores automatically, without unmounting them | Accepted |
