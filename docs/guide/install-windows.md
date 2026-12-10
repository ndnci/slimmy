# Installing on Windows

::: warning Experimental
On Windows, Slimmy scans, plans and deletes rebuildable content on request. NTFS compression is
available as an experimental backend. The daemon's local protocol (named pipes) and Docker's
named-pipe transport are **not implemented yet**, so automatic optimization and Docker
management are unavailable. None of it is verified on real machines yet.
:::

## Installer

Run `Slimmy-<version>-x64.msi`. It installs for your user only into
`%LOCALAPPDATA%\Programs\Slimmy`, adds that folder to your `PATH`, and creates a Start menu
entry. No administrator rights are needed.

The installer is code-signed when the project's signing certificate is available to the
release workflow; the release notes say whether a given release was. Until then SmartScreen
may warn the first time.

## Archive

Unzip `slimmy-cli-<version>-x86_64-pc-windows-msvc.zip` anywhere and add its `bin` folder to
your `PATH`.

## Starting with your session

`slimmy daemon install` registers a logon task named *Slimmy*. As the daemon cannot yet talk
to the CLI and the desktop on Windows, it is of little use today.

WinGet and Scoop manifests will be published once releases are stable.
