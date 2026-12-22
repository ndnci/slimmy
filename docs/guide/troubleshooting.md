# Troubleshooting

Start with `slimmy doctor`: it checks the configuration, the detection rules, FUSE, the mount
helper, the state database, each volume, the managed folders, the service, the daemon and
Docker, and says what to do about anything that is wrong.

```sh
slimmy doctor
slimmy --json doctor       # the same, for a bug report
```

## Common problems

### "FUSE is not available"

Transparent compression through a store needs FUSE 3:

* Debian, Ubuntu: `sudo apt install fuse3`
* Fedora: `sudo dnf install fuse3`
* Arch: `sudo pacman -S fuse3`

`/dev/fuse` must exist and be usable by your user, and `fusermount3` must be installed. In a
container or a restricted VM, FUSE may be unavailable altogether; Slimmy then only scans and
reports.

### A folder is skipped as "active" or "in use"

A process has a file open, a file mapped, or its working directory inside the folder: an
editor, a language server, a file watcher, a running build. Slimmy never moves a folder from
under a running program. Close it, or wait: automatic work retries at its next run.

On systems where Slimmy cannot see other programs' open files, it cannot prove a folder is
idle. It then asks you to vouch for it with `--assume-idle`.

### A folder is skipped as "not worth it"

The estimated saving is below 16 MiB, or the content does not compress (images, archives,
already-compressed packages). Nothing is gained by moving it.

### A folder is skipped as "experimental backend" or "unsupported"

The filesystem has no validated backend. On Btrfs, turn on
`compression.experimental_backends` if you accept an experimental backend
([details](./backends.md)). On a network share, removable media or a read-only volume, Slimmy
never changes anything.

### A program says "permission denied" in a managed folder

* If **every** program gets it, the folder is not being served: run `slimmy repair`
  ([details](./recovery.md#a-managed-folder-says-permission-denied)).
* If only **root, another user or a container** gets it, that is expected: only your user can
  open a managed folder. Restore it (`slimmy projects restore <path>`) if something else needs
  it, and protect it so it is not adopted again.

### A managed folder "could not be mounted"

Usually something was created in its place while it was not served. The daemon tries again
after 30 seconds, then 5 minutes, then every hour, and at once when the place changes. The
data stays safe in its store: see
[A managed folder was moved, replaced or deleted](./recovery.md#a-managed-folder-was-moved-replaced-or-deleted).

### "Another Slimmy operation is running" (exit code 5)

Only one process changes managed data at a time. The message names the operation holding the
lock. Wait for it, or stop it (`slimmy pause`, or close the program running it).

### Docker: "permission denied" on the socket

Your user is not allowed to use the Docker socket. Add it to the `docker` group (and log in
again), or use rootless Docker.

### Docker: the context is "unsupported"

Only local Unix sockets are supported; remote contexts over SSH or TCP are listed but not
analyzed ([details](./docker.md#which-daemon)).

### The tray icon does not appear

On GNOME, tray icons need the
[AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/).
Without a tray, closing the window quits the application; the daemon keeps running.

## Logs

* Daemon under systemd: `journalctl --user -u slimmy`
* Daemon started by hand: `~/.local/share/slimmy/logs/daemon.log`
* A mount helper: `mount.log` next to the store, and `mount.log.old` once it passed 1 MiB
* More detail: `SLIMMY_LOG=debug`

## Reporting a bug

[Open an issue](https://github.com/ndnci/slimmy/issues/new/choose) with the output of
`slimmy --version` and `slimmy --json doctor`, and what you did. Remove any path you would
rather not share. For a security problem, follow the [security policy](../security/) instead.
