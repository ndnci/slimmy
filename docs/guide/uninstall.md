# Uninstalling

Removing Slimmy must never leave a folder you cannot open. So uninstalling is two steps:
first decide what happens to the managed folders, then remove the programs.

## 1. Prepare with `slimmy uninstall`

```sh
slimmy uninstall --restore-all       # recommended: everything back to ordinary folders
slimmy uninstall --leave-managed     # keep managed folders as they are
```

If any folder is managed, you must choose one of the two; otherwise the command stops
without changing anything.

* `--restore-all` restores every managed folder, smallest first. If one cannot be restored
  (not enough space, folder in use), uninstalling **stops there**, with the daemon and its
  service still in place, so that everything stays reachable. Free some space or close the
  programs, then run it again. `--assume-idle` vouches for folders the system cannot check.
* `--leave-managed` keeps the folders managed. They stay readable until the next reboot; after
  that they need Slimmy (`slimmy repair`) or [`slimmy-rescue`](./recovery.md#without-slimmy-slimmy-rescue).
  Keep one of the two installed.

Then the command removes the service (systemd unit or launchd agent) and stops the daemon.
Other options:

* `--export-history <file.csv|file.json>` saves the history first.
* `--purge-config` also deletes the configuration and your rule files.

Slimmy's data folder (`~/.local/share/slimmy` on Linux) is never deleted for you: it holds the
stores of any folder left managed. Delete it yourself once nothing is managed any more.

## 2. Remove the programs

Use the tool you installed with:

| Installed with | Remove with |
|---|---|
| `.deb` | `sudo apt remove slimmy-desktop slimmy-headless slimmy-cli` |
| `.rpm` | `sudo dnf remove slimmy-desktop slimmy-headless slimmy-cli` |
| install script | `sh ~/.local/lib/slimmy/uninstall.sh --restore-all` — runs step 1 for you, then removes exactly the files it installed |
| AppImage | delete the AppImage file |
| macOS `.dmg` | move `Slimmy.app` to the Trash |
| Windows `.msi` | Settings → Apps → Slimmy → Uninstall |

The install script's uninstaller passes `--restore-all` or `--leave-managed` through to
`slimmy uninstall`, and keeps `slimmy-rescue` when folders are left managed.

## Docker

Slimmy changes nothing in Docker that needs undoing, except a `daemon.json` you asked it to
write with `slimmy docker cache gc --write`: the previous version is kept next to it as a
backup.
