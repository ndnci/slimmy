# Installing on macOS

::: warning Partial support
On macOS, Slimmy scans, plans, deletes rebuildable content on request and manages Docker.
**Transparent compression is not available**: it relies on FUSE, which Slimmy supports on Linux
only. These features are implemented but not yet verified on real Macs.
:::

## The application

1. Download `Slimmy-<version>-aarch64.dmg` (Apple silicon) or `-x86_64.dmg` (Intel).
2. Open it and drag **Slimmy** to **Applications**.
3. Open Slimmy. The first launch shows a short guide.

Releases are signed and notarized when the project's Apple credentials are available to the
release workflow; the release notes say whether a given release was. An unsigned build needs
a right-click → **Open** the first time.

## The command line

The CLI and the daemon are inside the application bundle:

```sh
export PATH="/Applications/Slimmy.app/Contents/MacOS:$PATH"
slimmy doctor
```

Or install the `slimmy-cli` / `slimmy-headless` `.tar.gz` archive and put its `bin/` on your
`PATH`.

## Starting with your session

```sh
slimmy daemon install   # writes ~/Library/LaunchAgents/io.github.ndnci.slimmy.plist
```

Homebrew distribution will be added once releases are stable.
