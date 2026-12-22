# Configuration

Slimmy reads one TOML file. Every setting has a default, and every default is
non-destructive; a missing file means "all defaults".

```sh
slimmy config path                         # where the file is
slimmy config show                         # every value, defaults included
slimmy config get compression.level_cold
slimmy config set compression.level_cold 12
```

`config set` validates the whole configuration before saving, writes the file atomically and
tells a running daemon to reload it. The desktop application's **Settings** change the same
file. If you edit it by hand, run `slimmy config show` to check it, then
`slimmy daemon stop && slimmy daemon start` (or change any value with `config set`) so the
daemon reads it.

**Unknown keys are errors**, so that a typo never silently disables a protection.

## Files and folders

| | Linux | macOS | Windows |
|---|---|---|---|
| Configuration | `~/.config/slimmy/config.toml` | `~/Library/Application Support/Slimmy/config.toml` | `%APPDATA%\Slimmy\config.toml` |
| Rule files | `~/.config/slimmy/rules/*.toml` | `…/Slimmy/rules/` | `%APPDATA%\Slimmy\rules\` |
| Data (history, stores, logs) | `~/.local/share/slimmy/` | `~/Library/Application Support/Slimmy/` | `%LOCALAPPDATA%\Slimmy\` |
| Daemon socket | `$XDG_RUNTIME_DIR/slimmy/daemon.sock` | `<data>/run/daemon.sock` | — |

`XDG_CONFIG_HOME` and `XDG_DATA_HOME` are honoured on Linux. `SLIMMY_CONFIG_DIR`,
`SLIMMY_DATA_DIR` and `SLIMMY_RUNTIME_DIR` override each folder on every system.

The data folder holds `state.db` (history and caches; it can be deleted without losing any
file), `last-scan.json`, `stores/` (the stores of folders on the same volume), `native/`
(records of folders compressed by their filesystem) and `logs/`. Stores of folders on other
volumes live in `<mount point>/.slimmy-<uid>/stores/`, so that each store is on the disk whose
space it saves.

## `[general]`

| Key | Default | Meaning |
|---|---|---|
| `language` | `"auto"` | `auto` follows the system; or `en`, `fr`, `de`, `es`, `it`, `pt`, `tr`, `ru`, `zh`, `ja`. |
| `onboarded` | `false` | Set when the desktop's first-run guide has been completed. |

## `[scan]`

| Key | Default | Meaning |
|---|---|---|
| `roots` | `["~"]` | Folders a scan walks when none is given. |
| `exclude` | `[]` | Glob patterns on absolute paths that are never entered (`"~/VMs/**"`). |
| `protected` | `[]` | Folders below which nothing is ever changed. |
| `estimate_compression` | `true` | Compress samples to estimate savings. `false` for a faster, size-only scan. |
| `duplicate_min_size` | `65536` | Files smaller than this (bytes) are not checked for duplicates. |
| `hot_window_secs` | `7200` | A target modified more recently than this is *hot* (2 hours). |
| `cold_after_secs` | `2592000` | A target not modified for this long is *cold* (30 days). |

## `[automation]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `false` | Let the daemon optimize on its own. |
| `approved_paths` | `[]` | Only folders below these are optimized automatically. |
| `skip` | `[]` | Folders below approved ones that automatic work leaves alone. They can still be optimized on request. `slimmy projects add <path>` takes one off the list. |
| `compress` | `true` | Automatic work may compress. |
| `dedup` | `true` | Automatic work may share identical files (needs experimental backends). |
| `adopt_cold` | `false` | Where compressing means moving a folder into a store: `true` moves only cold folders; `false` moves warm ones too. Hot folders and folders in use are never moved unattended. |
| `scan_interval_minutes` | `360` | Time between automatic runs. |
| `disk_pressure_percent` | `10` | Below this much free space on a volume holding approved folders, the volume is short of space: Slimmy notifies (once a day at most) and, with `act_on_disk_pressure`, acts sooner. |
| `act_on_disk_pressure` | `true` | On a volume short of space, run the automatic cycle at least every 30 minutes and move folders into stores once they have been left alone for 15 minutes, instead of waiting for the usual window (`adopt_cold`). Folders in use are still never moved, and nothing is deleted. |
| `managed_quota_bytes` | `0` | Upper bound for the disk space of all stores together; `0` is no limit. |
| `compact` | `true` | Give back the space that deleted and rewritten files still take in the stores, while the folders stay in use. Does not depend on `enabled`. |
| `compact_waste_percent` | `30` | Compact a store once at least this part of it is waste (10 % at most on a volume short of space)... |
| `compact_waste_bytes` | `1073741824` | ...and at least this much of it (64 MiB at most on a volume short of space). |

Automatic work never deletes a file: there is no setting for it.

## `[compression]`

| Key | Default | Meaning |
|---|---|---|
| `codec` | `"zstd"` | `zstd`, `lz4` or `none`. |
| `level_hot` | `1` | zstd level for folders adopted while hot (1 to 19). |
| `level_warm` | `3` | zstd level for warm folders. |
| `level_cold` | `9` | zstd level for cold folders. |
| `block_size_kib` | `128` | Block size of new stores: 64, 128 or 256. |
| `min_gain_percent` | `5` | Blocks that shrink less than this are stored raw. |
| `cache_mib` | `64` | Memory for decompressed blocks, per mounted store. |
| `experimental_backends` | `false` | Allow backends not yet validated: Btrfs and NTFS compression, extent sharing. |
| `migration` | `"auto"` | How a directory moves into its store: `copy` (copied whole and verified, then switched: the directory stays usable meanwhile, but the copy needs free space), `in-place` (moved one batch of files at a time, each verified before its original is deleted: little free space needed, the directory is unavailable while it moves) or `auto` (`in-place`: the point is to free space). See [How optimization works](../guide/compression.md#how-a-folder-becomes-a-store). |
| `share_worktrees` | `true` | The same folder in the worktrees of one Git repository (`target`, `node_modules`) shares one store, where what they have in common is kept once. Linux only. See [ADR 0015](../adr/0015-shared-stores-for-worktrees.md). |

## `[dedup]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | Look for duplicate files and propose sharing them. |
| `min_file_size` | `65536` | Files smaller than this (bytes) are left alone. |

## `[docker]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | Analyze Docker and allow cleanups. `false` keeps Slimmy away from Docker. |
| `allowed_remote_contexts` | `[]` | Remote Docker contexts Slimmy may use. Remote daemons are not supported yet; until they are, listing one changes nothing. |
| `protect_labels` | `["slimmy.protect"]` | Resources with one of these labels (`key` or `key=value`) are never removed. |
| `protect_images` | `[]` | Image references (glob patterns) never removed. |
| `protect_compose_projects` | `[]` | Compose projects whose resources are never removed. |
| `image_min_age_hours` | `168` | Images and containers younger than this are kept (7 days). |
| `keep_versions_per_repository` | `2` | Newest tagged images kept per repository, for rollbacks. |
| `prune_stopped_containers` | `false` | Include stopped containers in cleanups. |
| `prune_unused_networks` | `false` | Include unused networks in cleanups. |
| `build_cache_budget_bytes` | `0` | Build cache to keep; `0` leaves it to BuildKit's own policy. |
| `build_cache_min_age_hours` | `72` | Build cache used more recently than this is kept. |

## `[performance]`

| Key | Default | Meaning |
|---|---|---|
| `workers` | `0` | Threads for scans; `0` is half the CPU cores. |
| `pause_above_load_percent` | `70` | Automatic work waits while the load per core is above this. |
| `pause_on_battery` | `true` | Automatic work waits while on battery. |
| `min_available_memory_mib` | `1024` | Automatic work waits while less memory than this is available. |

## `[notifications]`

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | Show desktop notifications at all. |
| `on_completion` | `true` | When an automatic run saved space. |
| `on_error` | `true` | When something failed. |
| `on_disk_pressure` | `true` | When a volume runs short of space (at most once a day per volume). |
| `on_disk_wear` | `true` | When a disk wears out fast, or is written to much more than usual (at most once a week per disk). |
| `on_cycle_start` | `false` | When an automatic check starts. |

Notifications of the same kind are grouped: on Linux the last one is replaced and counts them;
elsewhere a kind is shown at most once every ten minutes, the next one saying how many came.

## `[appearance]`

| Key | Default | Meaning |
|---|---|---|
| `theme` | `"auto"` | `auto`, `light` or `dark`. |
| `reduce_motion` | `false` | Fewer animations in the desktop application. |
| `text_scale` | `1.0` | Text size, from `0.8` to `1.6`. |
| `tray_icon` | `true` | Show the tray icon where the desktop supports it. |
| `keep_running` | `true` | Closing the window keeps the application running, so that a job it started goes on; open it again from the tray or the applications menu, quit from the tray menu. Off: closing the window quits (after asking, while a job runs). |
| `show_technical_details` | `false` | Show paths, identifiers and raw sizes in the desktop application. |

## `[updates]`

| Key | Default | Meaning |
|---|---|---|
| `check_automatically` | `false` | Let the desktop application look for a new version once a day, and offer it in a bar, the tray and a notification. The desktop's first-run guide proposes to turn it on. Nothing is installed without you. |
| `channel` | `"auto"` | `auto`, `stable` or `pre-release`. `auto` offers pre-releases only while the installed version is one. See [Updating](../guide/updating.md#channels). |

## `[privacy]`

| Key | Default | Meaning |
|---|---|---|
| `telemetry` | `false` | Slimmy collects no telemetry. The key exists so that the absence is explicit; `true` is rejected. |

## Example

```toml
[scan]
roots = ["~/work", "~/oss"]
exclude = ["~/work/**/fixtures/**"]
protected = ["~/work/client-prod"]

[automation]
enabled = true
approved_paths = ["~/work", "~/.cache"]

[compression]
level_cold = 12

[docker]
protect_images = ["postgres:*", "registry.example.com/team/*"]
build_cache_budget_bytes = 21474836480   # 20 GiB
```
