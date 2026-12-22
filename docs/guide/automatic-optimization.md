# Automatic optimization

Once configured, the [daemon](./daemon.md) keeps optimizing the folders you approved: it
notices new projects, and compresses and deduplicates them when the machine has resources to
spare.

## Turning it on

From the desktop application, in **Settings → Automation**, or from the command line:

```sh
slimmy projects add ~/work
slimmy config set automation.enabled true
slimmy daemon install          # start the daemon with your session
```

## What it may do

Automatic work is limited by design ([ADR 0012](../adr/0012-automation-never-deletes.md)):

* **It never deletes a file.** Plans built by the daemon contain compression and
  deduplication only. Deleting needs a decision from you, for each item.
* **It only acts below approved folders** (`automation.approved_paths`), and never on
  protected ones.
* **It never moves a folder in use.** A folder with an open file, a mapped file or a process
  working inside is skipped and retried at a later run.
* **It waits for a folder to go quiet.** On volumes where compression means moving a folder
  into a store, it waits until the folder has not been modified for two hours (warm). Set
  `automation.adopt_cold = true` to wait until it is cold (30 days) instead. On a volume
  short of space (see below), 15 minutes are enough, unless `automation.act_on_disk_pressure`
  is off.
* Each kind of work can be turned off: `automation.compress`, `automation.dedup`.
* `automation.managed_quota_bytes` caps the size of all stores together; folders that would go
  over it are skipped.

Deduplication across files uses an [experimental backend](./backends.md) and only runs when
`compression.experimental_backends` is on.

## Giving space back

A store keeps the blocks of deleted and rewritten files until it is compacted. The daemon does it
for you, **even when automatic optimization is off**: it only concerns folders you already let
Slimmy manage, and it changes none of their files
([ADR 0017](../adr/0017-automatic-compaction.md)).

* It looks every hour, and compacts the stores of which at least 30 % and 1 GiB is waste. When
  the disk is almost full, it looks every ten minutes, and 10 % and 64 MiB are enough.
* Folders stay mounted and usable. A folder still mounted by an older version is left alone until
  it is mounted again (after a restart of the computer, for example).
* It waits, or stops where it is, in the same cases as an automatic run (see below).

`automation.compact = false` turns it off, as does **Settings → Automation**. The thresholds are
`automation.compact_waste_percent` and `automation.compact_waste_bytes`. `slimmy compact` does it
right away.

## When it runs

* Every `automation.scan_interval_minutes` (6 hours by default).
* About ten minutes after a new folder appears in an approved place, so that a clone or an
  install can finish first.
* Sooner when a volume holding an approved folder drops below `automation.disk_pressure_percent`
  free space (10 % by default), and then at least every 30 minutes while it stays short of
  space (`automation.act_on_disk_pressure`, on by default; **Settings → Automation**). You are
  notified at most once a day per volume.

A run is held back — and a run in progress pauses at its next safe point — while:

* the computer runs on battery (`performance.pause_on_battery`);
* the load is above `performance.pause_above_load_percent` per core (70 % by default);
* less than `performance.min_available_memory_mib` of memory is available (1 GiB by default);
* you paused it.

The daemon also runs at low CPU and I/O priority (`Nice=10`, idle I/O class on Linux).

## Pausing

```sh
slimmy pause               # until you resume
slimmy pause --for 2h      # 30m, 2h, 1d...
slimmy resume
```

Pausing stops automatic work at its next safe point; it never interrupts access to managed
folders.

## Checking what happened

```sh
slimmy status              # space saved now, what can be given back, daemon state, next run
slimmy history             # each operation with sizes measured before and after
slimmy history --export csv > slimmy-history.csv
```
