# Docker

Docker is often the largest consumer of disk on a developer's machine or a small server:
images, build cache, stopped containers, logs. Slimmy reads Docker through its Engine API and
removes only what you approve, with protections that are checked again right before anything
is removed ([ADR 0008](../adr/0008-docker.md)).

```sh
slimmy docker status            # disk usage and recommendations
slimmy docker scan              # every resource and what protects it
slimmy docker cleanup --dry-run # what a cleanup would remove
slimmy docker cleanup           # remove it, after confirmation
```

## Which daemon

Slimmy talks to the daemon of the current Docker context (`docker context use`, `DOCKER_HOST`,
`DOCKER_CONTEXT`), or the one named with `--context`. It finds Docker Engine, rootless Docker,
Docker Desktop and Colima sockets.

* Only **local Unix sockets** are supported. A context over `ssh://` or `tcp://`, or behind an
  API proxy, is listed but not analyzed. When remote daemons are supported, each one will have
  to be listed in `docker.allowed_remote_contexts` first: its disk is not this machine's disk,
  and a cleanup there is a decision to take knowingly.
* The named-pipe transport of Docker on Windows is not implemented.
* Set `docker.enabled = false` to keep Slimmy away from Docker entirely.

## What a cleanup removes

By default, `slimmy docker cleanup` removes:

* **unused images** older than `docker.image_min_age_hours` (7 days), except the newest
  `docker.keep_versions_per_repository` (2) tagged images of each repository, kept for rollbacks;
* **build cache** records not used for `docker.build_cache_min_age_hours` (72 hours), down to
  `docker.build_cache_budget_bytes` when a budget is set (see [BuildKit](./buildkit.md)).

On request only:

* `--containers`: **stopped containers** older than the image age limit (or set
  `docker.prune_stopped_containers`);
* `--networks`: **unused networks** (or set `docker.prune_unused_networks`).

`--no-images` and `--no-build-cache` leave those out.

## What is never removed

* **Volumes.** They hold data nothing can rebuild. A cleanup never touches them. To remove a
  volume, name it: `slimmy docker volumes --remove <name>`; it is removed only if no container
  uses it and nothing protects it.
* Anything **in use**: images used by a container (even a stopped one), running or paused
  containers, networks with containers attached, the built-in `bridge`, `host` and `none`
  networks.
* Resources carrying a **protection label**: `slimmy.protect` by default, or any label in
  `docker.protect_labels` (`key` or `key=value`).
* Images matching `docker.protect_images` (glob patterns such as `postgres:*` or
  `registry.example.com/team/*`).
* Everything belonging to a Compose project in `docker.protect_compose_projects`.
* Everything managed by [Coolify](./coolify.md), when Coolify is detected.
* Recent images and containers (younger than `docker.image_min_age_hours`).

```sh
slimmy docker protect                                # show the protections
slimmy docker protect --image 'postgres:*'
slimmy docker protect --compose-project billing
slimmy docker protect --label env=prod
slimmy docker protect --remove --image 'postgres:*'
```

## Safety checks at removal time

A cleanup plan can be minutes old. Right before removing each resource, Slimmy reads Docker
again and skips anything that is now in use, protected or gone. Docker's own refusal (a `409
Conflict`) is respected, never forced. The result lists each resource with what happened to
it, and the disk usage measured by Docker before and after.

## Recommendations

`slimmy docker status` also gives advice it does not act on:

* container logs that grow without limit (`json-file` driver without `max-size`);
* a build cache that is large or over its budget, or a builder without garbage collection;
* very large images (a slimmer base or a multi-stage build would help);
* stopped containers and unused volumes holding data, to review yourself;
* Docker's storage on a filesystem that could compress it (Btrfs, ZFS);
* a context that is another machine.

Slimmy never edits container log settings, never restarts Docker and never runs
`docker system prune`.

## Permissions

Talking to the Docker socket requires being in the `docker` group (or using rootless Docker).
Being able to use the socket amounts to root access on the host; Slimmy only uses it for the
reads and the removals described here, and the desktop application shows every removal before
it happens.
