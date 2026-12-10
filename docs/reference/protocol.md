# Local protocol

The CLI and the desktop application talk to the daemon over a local socket, with JSON messages
one per line ([ADR 0007](../adr/0007-local-protocol.md)). This page describes protocol
version **1**. The definitions are in `crates/slimmy-ipc/src/protocol.rs`.

The protocol is meant for Slimmy's own programs. It is documented so that scripts can use it,
but for scripting, `slimmy --json` is simpler and just as stable.

## Transport

* A Unix socket at `$XDG_RUNTIME_DIR/slimmy/daemon.sock` (Linux), or
  `<data folder>/run/daemon.sock` when there is no runtime directory (macOS).
  `SLIMMY_RUNTIME_DIR` overrides the folder.
* The folder is created with mode `0700` and the socket with `0600`.
* The daemon checks the peer's credentials (`SO_PEERCRED`, `getpeereid`) and closes any
  connection from another user. There is no network listener.
* Messages are UTF-8 JSON objects, one per line, terminated by `\n`. A line over 64 MiB is a
  protocol error.

There is no Windows transport yet (named pipes are not implemented).

## Handshake

The client speaks first:

```json
{"protocol":1,"client":"cli","version":"0.1.0"}
```

The daemon answers with the version the conversation will use, or `null` if it does not
support the client's:

```json
{"protocol":1,"min_protocol":1,"max_protocol":1,"daemon_version":"0.1.0","pid":4242}
```

## Requests and answers

After the handshake, the client sends requests, each with an `id` it chooses:

```json
{"id":7,"request":{"type":"pause","minutes":30}}
```

The daemon may send any number of events for that request, then exactly one result:

```json
{"kind":"event","id":7,"event":{"type":"progress","value":{"phase":"scan.walk","files_scanned":1200,"...":"..."}}}
{"kind":"result","id":7,"ok":{"type":"done"},"error":null}
```

On failure, `ok` is `null` and `error` is `{"code": "...", "message": "..."}`. `code` is one of
the stable [error codes](./cli.md#error-codes); `message` is for people and may change.

Requests run concurrently: a client may send another request (a `cancel`, for example) while
one is running. An unknown request type is an error, never interpreted as something else.

| `type` | Fields | Result `ok` |
|---|---|---|
| `status` | — | `{"type":"status","value":DaemonStatus}` |
| `scan` | `mode` (`quick`, `full`, `custom`), `roots` | `scan` with the report; streams `progress` |
| `last-scan` | — | `last-scan` with the report or `null` |
| `plan` | `options`: `include_cleanup`, `automatic`, `min_savings` | `plan` |
| `apply` | `plan` | `apply` with measured results; streams `progress` |
| `managed` | — | `managed`: the managed folders and their state |
| `restore` | `path`, `assume_idle` | `restore` with what was measured |
| `history` | `limit`, `offset` | `history` |
| `totals` | — | `totals`: savings measured so far |
| `pause` | `minutes` (`null`: until resumed) | `done` |
| `resume` | — | `done` |
| `run-now` | — | `done`; starts an automatic cycle whatever the load |
| `reload` | — | `done`; reads the configuration file again |
| `cancel` | `id` of an earlier request on this connection | `done` |
| `subscribe` | — | never answered; streams every event until the connection closes |
| `shutdown` | — | `done`; the daemon stops, mounts stay up |

## Events

| `type` | `value` |
|---|---|
| `progress` | `phase` (stable identifier such as `scan.walk`, `optimize.verify`), `files_scanned`, `files_processed`, `bytes_processed`, `bytes_total` (`null` when unknown), `bytes_saved`, `current`, `warnings`, `errors`, `elapsed_ms` |
| `status` | `DaemonStatus`: `version`, `pid`, `started_at`, `automation`, `paused`, `paused_until`, `holding` (`paused`, `on-battery`, `busy`, `low-memory` or `null`), `job`, `last_cycle_at`, `next_cycle_at`, `managed`, `mounted`, `disk_pressure`, `totals` |
| `notice` | `key` (a message identifier), `path`, `bytes` |

## Versioning

Any change to a message's shape bumps `PROTOCOL_VERSION`. A daemon keeps accepting the
versions from `MIN_PROTOCOL_VERSION` up, so a CLI from a previous release keeps working with a
newer daemon as long as its version is in that range.
