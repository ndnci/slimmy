# Installation

You never need to compile Rust to install Slimmy. Pick the edition that fits the machine:

| Edition | Contains | For |
|---|---|---|
| **Slimmy Desktop** | desktop application, daemon, CLI, FUSE helper, rescue tool | laptops and workstations |
| **Slimmy Headless** | daemon, CLI, FUSE helper, rescue tool | servers and machines without a screen |
| **Slimmy CLI** | CLI, FUSE helper, rescue tool | scripts, CI, occasional use |

Headless and CLI have no graphical dependency at all.

## Packages per platform

| Platform | Formats |
|---|---|
| Linux (x86_64, aarch64) | `.deb`, `.rpm`, `.tar.gz` archives, AppImage (desktop), [install script](./install-linux.md#install-script) |
| macOS (Apple silicon, Intel) | `.dmg` with `Slimmy.app`, `.tar.gz` archives |
| Windows (x86_64) | `.msi` per-user installer, `.zip` archives — experimental |
| Containers | `ghcr.io/ndnci/slimmy` for linux/amd64 and linux/arm64 — see [the image](./docker-image.md) |

Every release lists a `SHA256SUMS` file, a software bill of materials (SBOM) and build
provenance attestations. Check a download with:

```sh
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify slimmy-headless-0.1.0-x86_64-unknown-linux-gnu.tar.gz --repo ndnci/slimmy
```

::: warning No release yet
Slimmy has not published a release yet. Until then, [build from source](../contributing/development.md).
:::

## After installation

* **Desktop**: the first launch opens a short guide. Nothing is changed before you approve a
  plan.
* **Headless / CLI**: run `slimmy doctor` to check FUSE, the filesystems and the
  installation, then `slimmy scan`.
* Nothing starts on its own: the daemon runs only after `slimmy daemon install` (or from the
  desktop application), and no graphical window is ever opened by an installer.

Platform guides: [Linux](./install-linux.md) · [macOS](./install-macos.md) · [Windows](./install-windows.md)
