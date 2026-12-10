# Installing on Linux

Linux is Slimmy's reference platform: every feature is available there.

## Requirements

* x86_64 or aarch64, glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later).
* **FUSE 3** for transparent compression: package `fuse3`. Without it, Slimmy can still scan,
  manage Docker and clean up.
* For the desktop: X11 or Wayland, and a Vulkan or EGL driver.

## Install script

For your user only, under `~/.local`, without root:

```sh
curl -fsSL https://raw.githubusercontent.com/ndnci/slimmy/main/scripts/install.sh | sh
```

Options:

```sh
sh install.sh --edition headless          # desktop, headless or cli
sh install.sh --version 0.3.0             # a specific release
sh install.sh --prefix /opt/slimmy        # another prefix (you need write access)
sh install.sh --archive slimmy-…tar.gz --checksums SHA256SUMS   # offline
sh install.sh --no-launch                 # do not open the application afterwards
```

The script downloads the archive and `SHA256SUMS`, **refuses to install if the checksum does
not match**, copies the files and writes the list of what it installed to
`~/.local/lib/slimmy/install-manifest.txt`, next to the uninstaller
(`~/.local/lib/slimmy/uninstall.sh`). The desktop edition adds Slimmy to the applications
menu, with its icon. After a first installation in a graphical session the script opens the
application, which starts with its guide; updates never open it. No service is started.

## Debian, Ubuntu

```sh
sudo apt install ./slimmy-desktop_0.3.0_amd64.deb ./slimmy-headless_0.3.0_amd64.deb ./slimmy-cli_0.3.0_amd64.deb
```

The packages install a systemd **user** unit (`/usr/lib/systemd/user/slimmy.service`) but do
not enable it. Each user who wants automatic optimization runs:

```sh
slimmy daemon install       # or: systemctl --user enable --now slimmy
```

## Fedora, openSUSE

```sh
sudo dnf install ./slimmy-desktop-0.3.0-1.x86_64.rpm ./slimmy-headless-0.3.0-1.x86_64.rpm ./slimmy-cli-0.3.0-1.x86_64.rpm
```

## AppImage

The AppImage is a convenient way to **try** the desktop application:

```sh
chmod +x Slimmy-0.3.0-x86_64.AppImage && ./Slimmy-0.3.0-x86_64.AppImage
```

An AppImage runs from a temporary mount that disappears when it closes, so it **cannot start
the daemon with your session**; Slimmy refuses to register it. Install a package or the
archive for automatic optimization.

## Tray icon on GNOME

GNOME shows tray icons only with the
[AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/)
(preinstalled on Ubuntu). Without it Slimmy works the same, without a tray icon.

## Checking the installation

```sh
slimmy doctor
```

It reports the version, the daemon and service, FUSE, every filesystem with what it can do,
and the configuration, and exits with 1 if it found a problem.
