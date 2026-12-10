# Updating

Slimmy can tell you when a new version is out and, when it was installed with the install
script, install it for you. Nothing is checked unless you ask, or turn on the automatic check
(the desktop's first-run guide offers it).

## Check and install

From a terminal:

```sh
slimmy update            # look for a new version, then offer to install it
slimmy update --check    # only look
```

In the desktop application: <Icon name="settings" /> **Settings**, then **Updates**, then
**Check now**. When a new version is available, the same section offers to install it, or
gives the command or the page to get it, depending on how Slimmy was installed.

`slimmy update` links to the release notes of the version found, asks before installing, and
accepts `--yes` and `--json` like every other command.

## What happens during an update

How Slimmy updates depends on how it was installed. It finds out by itself:

| Installed with | `slimmy update` |
|---|---|
| The install script (`install.sh`, Linux) | <Status kind="ok">Installs the new version itself</Status> |
| A `.deb` package | <Status kind="info">Prints the `apt` command to run</Status> |
| An `.rpm` package | <Status kind="info">Prints the `dnf` command to run</Status> |
| The AppImage, the macOS DMG, the Windows installer | <Status kind="info">Gives the download page</Status> |
| Built from source, or copied by hand | <Status kind="info">Gives the download page</Status> |
| The container image | <Status kind="info">Pull the new tag: `docker pull ghcr.io/ndnci/slimmy:<version>`</Status> |

Packages are never updated behind your back: installing one needs an administrator, and
Slimmy never asks for those rights.

With the install script, an update:

1. downloads the install script of the new version and runs it with the same edition and
   the same prefix;
2. the script downloads the archive and the release's `SHA256SUMS`, and stops if the checksum
   does not match;
3. replaces the installed files, records them in the install manifest, and removes the files
   of the earlier version that the new one no longer ships;
4. restarts the daemon if it was running.

Managed folders stay available throughout. Their mount helpers keep running across the
daemon's restart and switch to the new version the next time each folder is mounted, for
example after a reboot. The configuration, the history and the stores are kept as they are.

## Automatic check

The automatic check is **off by default** in the configuration. The last step of the desktop's
first-run guide offers it, ticked; you can untick it there. Turn it on or off later in
**Settings**, then **Updates**, or:

```sh
slimmy config set updates.check_automatically true
```

The desktop application then looks once a day. When a new version is out:

* a notification says so, once per version;
* a bar at the top of every screen offers **Install** where Slimmy can install it (the
  install script), or **How to update** otherwise; **Later** hides it until the next start;
* the tray icon gets a dot, and its menu an item that installs the new version.

Once it is installed, the same bar offers **Restart now**, which starts the new version and
closes the old one. Nothing is installed without your click.

## Channels

| `updates.channel` | Versions offered |
|---|---|
| `auto` (default) | Stable versions; pre-releases too while the installed version is itself a pre-release (every `0.x` version, or one with a suffix such as `1.2.0-rc.1`). |
| `stable` | Stable versions only. |
| `pre-release` | Every published version, pre-releases included. |

`slimmy update --channel stable` overrides the setting for one run.

## What the check sends

The check is a single HTTPS request to GitHub's public API
(`api.github.com/repos/ndnci/slimmy/releases`) made with `curl`, which must be installed. It
carries no identifier: only the `User-Agent` `slimmy/<version>`, which GitHub requires. GitHub
sees your IP address, as with any visit to a web page. The answer is kept in
`update-check.json` in Slimmy's data folder, so the desktop application knows when it last
looked.

Nothing else in Slimmy uses the network. See the [threat model](../security/threat-model.md#a-tampered-update).

## Going back to an earlier version

Run the install script of that version:

```sh
curl -fsSLO https://raw.githubusercontent.com/ndnci/slimmy/v0.3.0/scripts/install.sh
sh install.sh --version 0.3.0
```

Read the [changelog](../changelog.md) first: if a later version changed the store format,
an earlier one may not read the stores it wrote.
