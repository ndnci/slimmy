# The daemon

`slimmyd` is a small background process that runs as **your user**, never as root. It:

* keeps every managed folder served, and restarts a mount whose helper died;
* finishes or undoes any operation a crash interrupted, as soon as it starts;
* watches the folders you approved and runs [automatic optimization](./automatic-optimization.md);
* warns you when a volume runs short of space;
* counts what is written to the disks each day and warns you when one
  [wears out too fast](./disks.md);
* answers the CLI and the desktop application over a local socket
  ([protocol](../reference/protocol.md)).

The CLI and the desktop application work without it: they then do the work themselves. Only
automatic work and mount supervision need the daemon.

## Starting and stopping

```sh
slimmy daemon install      # start it with your session from now on
slimmy daemon uninstall    # stop doing that
slimmy daemon start        # start it now
slimmy daemon stop         # stop it now
slimmy daemon status       # what it is doing
```

`slimmy daemon install` registers a **systemd user unit** (`slimmy.service`) on Linux or a
**launchd agent** (`io.github.ndnci.slimmy`) on macOS. It needs no privileges. The unit runs
the daemon at low priority (`Nice=10`, idle I/O class) with `NoNewPrivileges`. Inside an
AppImage, registration is refused, because the path to the program changes each time the
AppImage is mounted; use a package or the install script instead.

When no service is installed, `slimmy daemon start` starts the daemon in the background on its
own, in a separate process group, so that closing the terminal does not stop it.

## Stopping never cuts access to files

Each managed folder is served by its own helper process (`slimmy-fs`). Helpers are not
children the daemon takes down with it: the systemd unit uses `KillMode=process`, and stopping,
restarting, crashing or uninstalling the daemon leaves every managed folder mounted and
readable. When it starts again, the daemon picks the existing mounts up.

## Logs

* Under systemd: `journalctl --user -u slimmy`.
* Started by `slimmy daemon start` without a service: `~/.local/share/slimmy/logs/daemon.log`
  (the data folder, see [Configuration](../reference/configuration.md#files-and-folders)).
* The desktop application shows the end of the log in **Activity**.

The level is set with `SLIMMY_LOG` (`error`, `warn`, `info` — the default — `debug`, `trace`),
using the [`tracing` filter syntax](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html).

## One job at a time

Every process that changes managed data — the daemon, the CLI, the desktop application — takes
the same lock first. Two of them can never migrate, restore or delete at the same moment; the
second one gets a clear "busy" error (exit code 5) naming who holds the lock. Reading never
needs the lock.

## Resource use

The daemon sleeps between ticks and does its scanning and compressing in short, pausable
steps. Scans use `performance.workers` threads (half the cores by default), and each mounted
folder's block cache is bounded by `compression.cache_mib` (64 MiB by default). No figures
for its real memory and CPU use are published yet; see [Benchmarks](../benchmarks/).
