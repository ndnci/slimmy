# Command line

```text
slimmy [OPTIONS] <COMMAND>
```

Every command is described by `slimmy <command> --help`, and by its manual page
(`man slimmy-<command>`, written by `slimmy man`). Shell completions: `slimmy completions
bash|zsh|fish|elvish|powershell`.

## Global options

| Option | Environment | Effect |
|---|---|---|
| `--json` | | Print one JSON document on standard output instead of text. Messages and warnings go to standard error. |
| `-y`, `--yes` | | Answer yes to confirmations. It never selects a deletion. |
| `--no-input` | `SLIMMY_NO_INPUT=1` | Never ask; a command that needs an answer fails with exit code 10. |
| `--lang <LANG>` | `SLIMMY_LANG` | `en`, `fr`, `de`, `es`, `it`, `pt`, `tr`, `ru`, `zh`, `ja`. Default: the configuration, then the system. |
| `--color <WHEN>` | `NO_COLOR` | `auto` (default), `always`, `never`. |
| `-q`, `--quiet` | | Only results and errors. |

A command asks for confirmation only in a terminal; with `--json`, without a terminal or with
`--no-input`, it needs `--yes` or fails.

## Commands

### Analysis

| Command | Description |
|---|---|
| `scan [PATHS]... [--full]` | Find what takes space and estimate what can be saved. Changes nothing. Default: the configured roots; `--full`: every mounted local volume. |
| `status` | Managed folders, measured savings, the daemon's state. |
| `compression status` | Managed folders, codec and levels, what each volume supports. |
| `dedup status` | Estimated duplicate savings and reflink support per volume. |
| `history [--limit N] [--export csv\|json] [--clear]` | Operations with the sizes measured before and after. |
| `disk` | How the disks wear, what is written to them each day and Slimmy's part in it, and when the system last ran TRIM. Linux only. |
| `disk trim` | Run the system's TRIM now (`fstrim.service`). The system asks for the administrator password; without a terminal it is refused. |
| `doctor` | Check the installation and the machine. Exit code 1 if a problem is found. |

### Optimization

| Command | Description |
|---|---|
| `optimize [PATHS]... [--dry-run] [--cleanup] [--full] [--assume-idle]` | Scan, show the plan, ask, apply. `--dry-run` (alias `--plan-only`) stops after the plan. `--cleanup` also offers deletions, asked separately and only to a person. |
| `plan [--cleanup] [--rescan]` | Build a plan from the last scan and save it. Deletions are listed unselected. |
| `apply [--only N,...] [--except N,...]` | Carry out the saved plan, once. `--only` selects exactly these actions, deletions included. |
| `projects list` | Projects of the last scan and managed folders. |
| `projects add <PATH>` | Approve a folder for automatic work. |
| `projects exclude <PATH>` | Protect a folder: nothing below it is ever changed. |
| `projects restore [PATH] [--all] [--to <NEW>] [--assume-idle]` | Turn managed folders back into ordinary ones. `--to` puts the old copy of a folder that is gone or was recreated in a new folder. |
| `projects detached [ROOTS]...` | Inspect unmounted stores and search the supplied roots for moved mount points. Defaults to approved folders. |
| `projects relocate <OLD> <NEW>` | Confirm a new mount point for one detached store. |
| `projects discard <PATH>` | Permanently delete the old copy of a folder that is gone or was recreated, or an adoption that never finished, after an interactive confirmation. The folder now at the path is not touched. |
| `verify [PATH] [--all]` | Read every block of managed folders back and check it. Exit code 7 on damage. |
| `compact [PATH] [--all] [--min-waste PERCENT]` | Give back the space of blocks no file uses any more. |
| `repair [ROOTS]...` | Finish or undo interrupted operations and remount available folders. In an interactive terminal, review the remaining stores and confirm actions. |
| `tune list` | Tool settings that keep space from being used, for the tools on this machine, with their state: `available`, `applied` (by Slimmy) or `already` (yours). |
| `tune apply <ID>` | Set one key in the tool's own configuration file, after recording what it held. |
| `tune undo <ID>` | Put back what the key held before, unless it was changed since. |

### Daemon

| Command | Description |
|---|---|
| `daemon start` / `stop` / `status` | Control the background service. Stopping it never unmounts anything. |
| `daemon install` / `uninstall` | Start it with your session (systemd user unit, launchd agent), or stop doing so. |
| `pause [--for 30m\|2h\|1d]` | Hold automatic work back, until `resume` or for a while. |
| `resume` | Let automatic work continue. |

### Docker

All Docker commands accept `--context <NAME>`.

| Command | Description |
|---|---|
| `docker status` | Disk usage and recommendations. |
| `docker scan` | Every image, container, volume, network and cache record, with what protects it. |
| `docker cleanup [--dry-run] [--containers] [--networks] [--no-images] [--no-build-cache]` | Remove unused, unprotected resources after confirmation. Never volumes. |
| `docker protect [--label L] [--image P] [--compose-project N] [--remove]` | Show or change the protections. |
| `docker cache status` | Build cache and builders. |
| `docker cache prune [--keep SIZE] [--older-than HOURS]` | Ask BuildKit to prune now. |
| `docker cache gc [--budget SIZE] [--write] [--file PATH]` | Prepare, and with `--write` apply, BuildKit garbage collection in `daemon.json`. |
| `docker volumes [--remove NAME...]` | List volumes; remove only the ones named, if unused and unprotected. |

### Configuration and the rest

| Command | Description |
|---|---|
| `config show` / `path` | The whole configuration, or where its file is. |
| `config get <KEY>` / `set <KEY> <VALUE>` | One value, by dotted key (`compression.level_cold`). Changes are validated before they are saved, and the daemon reloads them. |
| `config rules` | Detection rules, built in and yours. |
| `update [--check] [--channel CHANNEL]` | Look for a new version and install it, or say how. See [Updating](../guide/updating.md). |
| `benchmark [ARGS]...` | Run `slimmy-bench` with these arguments. |
| `uninstall [--restore-all \| --leave-managed] [--purge-config] [--export-history FILE] [--assume-idle]` | Prepare the removal of Slimmy. See [Uninstalling](../guide/uninstall.md). |
| `completions <SHELL>` | Print a completion script. |
| `man [--out DIR]` | Write the manual pages. |

Sizes accept units: `500MiB`, `10GB`, `1.5TiB`; every unit is a power of 1024, whether written
`GB` or `GiB`. Durations: `30m`, `2h`, `1d`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success. |
| 1 | `doctor` found problems, or an unclassified error. |
| 2 | Invalid usage or configuration. |
| 3 | Not found (a path, a plan, a key, a Docker context). |
| 4 | Permission denied. |
| 5 | Busy: another operation holds the lock, or the folder is in use. |
| 6 | Not supported on this system or volume. |
| 7 | Integrity: damaged data was found. |
| 8 | Not enough free space. |
| 9 | Cancelled (Ctrl-C, or a confirmation answered no). |
| 10 | Refused: a protection, or a confirmation nobody could give. |
| 11 | The daemon is needed and not running. |
| 12 | Partial: some actions succeeded, others failed. |
| 13 | Network: the update check or download failed. |

These codes are stable.

## Error codes

With `--json`, an error is printed on standard error as
`{"error": {"code": "...", "message": "..."}}`. The `code` is stable; the message is for people
and may change.

`io`, `config`, `invalid`, `unsupported`, `busy`, `permission-denied`, `not-found`,
`integrity`, `no-space`, `cancelled`, `refused`, `protocol`, `docker`, `db`,
`daemon-unavailable`, `network`.

## Environment

| Variable | Effect |
|---|---|
| `SLIMMY_LANG` | Language of messages. |
| `SLIMMY_NO_INPUT` | Same as `--no-input`. |
| `NO_COLOR` | No colours with `--color auto`. |
| `SLIMMY_CONFIG_DIR` | Folder of `config.toml` and `rules/`. |
| `SLIMMY_DATA_DIR` | Folder of the state database, stores and logs. |
| `SLIMMY_RUNTIME_DIR` | Folder of the daemon's socket. |
| `SLIMMY_FS_BIN` | Path of the `slimmy-fs` mount helper, when it is not next to `slimmy` or in `PATH`. |
| `SLIMMY_LOG` | Log filter of the daemon (`info` by default). |
