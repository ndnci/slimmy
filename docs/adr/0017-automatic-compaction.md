# 0017 — Compact stores automatically

**Status:** accepted; completes [0012](./0012-automation-never-deletes.md)

## Context

A store only grows: a deleted or rewritten file leaves its old blocks behind until the store is
compacted. Folders that are rebuilt all day, such as `target/`, pile them up quickly. One store
was seen taking 153 GB for 21 MB of files. Compaction existed, but only as a command, and it had
to unmount the folder.

0012 says that automatic work never deletes. Did it forbid this?

## Decision

* 0012 is about **files**. Compaction removes no file and changes no content: it only drops
  blocks that no file uses, which nothing can bring back anyway. It is allowed automatically.
* It is on by default, with its own setting (`automation.compact`), whatever
  `automation.enabled` says. That one lets Slimmy take in more folders. This one looks after the
  folders the user already gave it, and leaving it out makes them take more space than before.
* The daemon looks every hour, and compacts the stores of which at least 30 % and 1 GiB is
  waste. On a volume short of space it looks every ten minutes, and 10 % and 64 MiB are enough.
* It never unmounts a folder. A folder that is not mounted, or whose process is too old to
  compact while in use, is left alone.
* Like all automatic work it waits while the computer is on battery, busy or short of memory, or
  while the user paused it. A compaction in progress then stops at the end of its current step;
  the next one goes on from there.

## Consequences

* Compacting writes: up to 70 % of a segment is copied to give back the rest. Lower thresholds
  would give back more space and wear the disk more.
* Below the thresholds waste stays. `slimmy compact` gives it back on request.
