# Coolify and self-hosted platforms

[Coolify](https://coolify.io/) deploys applications with Docker and manages their images,
including the previous versions it rolls back to. A generic cleanup could remove exactly the
image a rollback needs. Slimmy recognizes Coolify and steps aside.

## Detection

Coolify is detected when the Docker daemon runs a container named `coolify` or `coolify-*`, a
container from a `coollabsio/` image, or containers carrying `coolify.*` labels.

## What changes when Coolify is detected

* **Coolify's own infrastructure** (its containers, images, networks and volumes) is protected.
* **Every tagged image is kept.** Coolify keeps previous images of each application for
  rollbacks and prunes them itself; Slimmy leaves that to Coolify.
* **Stopped containers, networks and volumes** are protected as well.
* What remains for Slimmy: **untagged images** old enough to be removed, and the **build
  cache**, which Coolify's builds fill and which is usually the largest part.
* `slimmy docker status` recommends letting Coolify do its own cleanup and using Slimmy for the
  build cache.

On a Coolify server, a budget for BuildKit is the most useful setting:

```sh
slimmy docker cache gc --budget 30GB        # review the change to /etc/docker/daemon.json
```

## Other platforms

Slimmy has no specific knowledge of Dokku, CapRover, Portainer or Kubernetes. Use the general
protections for them:

```toml
[docker]
protect_labels = ["slimmy.protect", "com.example.keep"]
protect_images = ["dokku/*", "portainer/*"]
protect_compose_projects = ["infra"]
```

Images and containers in use are always protected, whatever manages them.
