# BuildKit build cache

BuildKit, Docker's build engine, keeps every layer and cache mount it produces. On a machine
that builds often, this cache can grow to tens of gigabytes. Slimmy offers two answers: prune
it now, and make BuildKit keep it in check by itself.

```sh
slimmy docker cache status                       # size, records, builders
slimmy docker cache prune --keep 10GB            # prune down to 10 GB now
slimmy docker cache prune --older-than 72        # only records unused for 72 hours
slimmy docker cache gc --budget 20GB             # show the daemon.json change
slimmy docker cache gc --budget 20GB --write     # write it (a backup is kept)
```

## Pruning now

`slimmy docker cache prune` asks BuildKit, through the Docker API, to prune its cache. BuildKit
decides what goes, oldest and least used first, and never removes a record in use. A normal
`slimmy docker cleanup` includes the same pruning, limited to records unused for
`docker.build_cache_min_age_hours` and down to `docker.build_cache_budget_bytes` when a budget
is set.

Only the default builder, which lives inside the Docker daemon, is pruned. Buildx builders
using the `docker-container`, `kubernetes` or `remote` driver keep their cache elsewhere: Slimmy
lists them and tells you to run `docker buildx prune --builder <name>`.

## Garbage collection by BuildKit itself

Pruning by hand only helps until the next builds. The durable answer is BuildKit's own garbage
collector, configured in Docker's `daemon.json`:

```json
{
  "builder": {
    "gc": {
      "enabled": true,
      "defaultMaxUsedSpace": "20000MB"
    }
  }
}
```

`slimmy docker cache gc --budget 20GB` prepares this change:

* The file is **merged**, never rewritten: every key Slimmy does not set is kept as it was.
* Docker 28 and later (BuildKit 0.17+) get `defaultMaxUsedSpace`, the ceiling; earlier versions
  get `defaultKeepStorage`.
* The result is checked with `dockerd --validate` when `dockerd` is installed; otherwise it
  says it could not be checked.
* Without `--write`, nothing is written. With it, the current file is backed up first and the
  new one replaces it atomically.
* **Docker is not restarted.** Docker reads this file when it starts; restart it when stopping
  your containers is acceptable (`sudo systemctl restart docker`, or
  `systemctl --user restart docker` for rootless Docker).

The file is `/etc/docker/daemon.json` for the system daemon — only root can write it, so
either run the command without `--write` and apply the change yourself, or use
`--file` to write to a copy — and `~/.config/docker/daemon.json` for rootless Docker.

**Docker Desktop** keeps this setting in its own preferences (Settings → Docker Engine); Slimmy
does not edit them and says so.
