# Servers and headless use

The **Headless** edition (daemon, CLI, FUSE helper, rescue tool) has no graphical dependency.
It suits build servers, development VMs and self-hosted machines.

## Typical setup

```sh
slimmy doctor                          # FUSE, filesystems, installation
slimmy scan ~/builds ~/projects        # read-only
slimmy optimize --dry-run ~/builds     # the plan, without changing anything
slimmy projects add ~/builds           # approve for automatic work
slimmy config set automation.enabled true
slimmy daemon install                  # systemd user unit
```

The daemon is a **user** service. On a server where nobody logs in, enable lingering so that
the user's services start at boot without a session (this one command needs an administrator):

```sh
sudo loginctl enable-linger builder
```

## Non-interactive use

Every command can run unattended:

* `--no-input` (or `SLIMMY_NO_INPUT=1`): never ask; a command that needs an answer fails with
  exit code 10 (`refused`) instead of waiting.
* `-y` / `--yes`: answer yes to confirmations. It never selects a deletion for you: deletions
  must still be named with `slimmy apply --only`.
* `--json`: print one JSON document on standard output; messages go to standard error.
* `-q` / `--quiet`: only results and errors.
* Exit codes are stable and documented in the [CLI reference](../reference/cli.md#exit-codes).

```sh
slimmy --json status | jq '.totals'
slimmy --no-input --json plan > plan.json
slimmy --yes apply --only 1,2,3
```

## Build machines and CI runners

For a CI runner with a persistent cache, approve the cache folders and leave the workspace
alone: a workspace is rebuilt at every job and moving it would only cost time.

```toml
[automation]
enabled = true
approved_paths = ["~/.cache", "~/.cargo/registry", "~/.gradle/caches"]

[scan]
protected = ["~/actions-runner/_work"]
```

For **Docker** build hosts, `slimmy docker cache gc --budget 50GB` proposes the change to
Docker's `daemon.json` that turns on BuildKit's own garbage collection; see
[BuildKit cache](./buildkit.md).

## Containers

The [Docker image](./docker-image.md) runs the CLI for analysis and Docker cleanups. It does
not run the daemon or serve compressed folders: that needs FUSE on the host, as your user.
