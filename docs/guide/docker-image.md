# Docker image

`ghcr.io/ndnci/slimmy` packages the CLI and the rescue tool in a minimal, distroless image that
runs as a non-root user. It is meant for:

* storage reports of folders mounted read-only (servers, CI);
* Docker analysis, and Docker cleanups you approve;
* extracting files from a Slimmy store with `slimmy-rescue`.

It **cannot** compress the host's folders transparently: that needs FUSE and a native install
running as your user. It does not run the daemon.

::: warning Not published yet
No image has been published yet. Until the first release, build it yourself:
`docker buildx build -t slimmy .` from a clone of the repository.
:::

## Tags

| Tag | Meaning |
|---|---|
| `X.Y.Z`, `X.Y`, `X` | A release and the latest release of its minor and major line |
| `latest` | The latest stable release (never a pre-release) |
| `edge` | The latest build of the main branch |

Versions 0.x and versions with a suffix (`1.0.0-rc.1`) are pre-releases: they get only their
exact `X.Y.Z` tag, never `X.Y`, `X` or `latest`. Until 1.0, pin a version or use `edge`.

Images are built for `linux/amd64` and `linux/arm64`, come with build provenance attestations
and an SBOM. Check an image with
`gh attestation verify oci://ghcr.io/ndnci/slimmy:<tag> --repo ndnci/slimmy`.

## Storage report

```sh
docker run --rm --read-only --network none \
  -v /srv/projects:/data:ro \
  ghcr.io/ndnci/slimmy scan /data --json
```

The folder is mounted read-only: a scan never writes, and here it could not even if it tried.

## Docker analysis

```sh
docker run --rm --network none \
  --group-add "$(getent group docker | cut -d: -f3)" \
  -v /var/run/docker.sock:/var/run/docker.sock \
  ghcr.io/ndnci/slimmy docker status
```

::: danger The Docker socket is root access
Whoever can talk to the Docker socket controls Docker, which amounts to root on the host.
Mounting it `:ro` does **not** make the API read-only. Give this access only where you would
let the image run `docker` commands. `docker status` and `docker scan` only read; nothing is
removed unless you run `docker cleanup` yourself.
:::

A cleanup asks for confirmation; in a container there is nobody to ask (`SLIMMY_NO_INPUT=1` is
set), so it is refused unless you add `--yes`. Always look at the `--dry-run` first:

```sh
docker run --rm ... ghcr.io/ndnci/slimmy docker cleanup --dry-run
docker run --rm ... ghcr.io/ndnci/slimmy docker cleanup --yes
```

## Compose

[`packaging/docker/compose.example.yaml`](https://github.com/ndnci/slimmy/blob/main/packaging/docker/compose.example.yaml)
runs both reports with a read-only root filesystem, no capabilities, no network and
`no-new-privileges`.

## Rescue

```sh
docker run --rm --network none --entrypoint slimmy-rescue \
  -v /path/to/store:/store:ro -v "$PWD/out":/out \
  ghcr.io/ndnci/slimmy extract /store /out
```

See [Recovery](./recovery.md). The output folder must be writable by the image's user
(uid 65532).
