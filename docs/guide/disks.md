# Disk health

SSDs wear out by being written to. Slimmy shows how your disks are doing, counts what is written
to them each day, its own part included, and warns you when something looks wrong. It works on
Linux only, and reads everything as your user.

```sh
slimmy disk          # wear, writes per day, TRIM
slimmy disk trim     # tell the disks now which space was freed
```

The desktop application shows the same under **Storage → Disk health**.

## Wear and writes

* **Wear** is what the disk reports about itself: the share of the endurance its maker planned
  for that is used up. A disk past 100 % still works, but should not be relied on. Slimmy reads it
  through UDisks, which most desktops have. NVMe disks need UDisks 2.10 or later, and some SATA
  disks do not report it: Slimmy then says "unknown".
* **Written each day** is counted by [the daemon](./daemon.md), once an hour, from the kernel's
  own counters: everything written to the disk, by any program. Only full days count, so the
  first figure takes until the second day after the daemon started counting.
* **The folders Slimmy serves** have their own line: what the processes behind your managed
  folders wrote.

The counts stay on your machine, for 60 days.

## Warnings

The daemon notifies you, once a week at most for each disk, when:

* the disk has used 90 % or more of its planned endurance;
* at the pace seen so far, over at least 30 days, the end of it is less than two years away. This
  is an estimate, and says so;
* the last three days saw more than three times the usual writes, and at least 50 GiB a day.

Turn them off with `notifications.on_disk_wear`.

## TRIM

When files are deleted, an SSD does not know that their space is free until the system tells it:
that is TRIM. An SSD that knows stays fast and wears less.

**You rarely have to do anything.** Ubuntu, Fedora and most distributions run it once a week
(`fstrim.timer`). It is worth running by hand only after freeing a lot of space at once, and Slimmy
says so when one of its commands frees 10 GiB or more.

`slimmy disk trim` starts the system's own service, `fstrim.service`. The system asks for the
administrator password, in its own dialog or in the terminal, and Slimmy never sees it. Slimmy
never runs TRIM by itself. The service covers the filesystems listed in `/etc/fstab`.

If Slimmy says that a layer above the disk does not pass TRIM on, the disk is most likely
encrypted. This is a deliberate default of `cryptsetup`: TRIM lets someone who holds the disk see
how much of it is in use. Whether to allow it is your decision; Slimmy does not change it.
