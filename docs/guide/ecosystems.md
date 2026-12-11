# Supported ecosystems

Slimmy recognizes projects and caches through *adapters*: declarative rules, one per ecosystem,
written in the same format you can use for [your own rules](../reference/rules.md). Run
`slimmy config rules` for the complete list with every location.

## Nothing is matched by name alone

A folder called `build` or `vendor` could be anything. So:

* a **project target** (`node_modules`, `target`...) is recognized only next to one of the
  adapter's manifests (`package.json`, `Cargo.toml`...) and, for most targets, only when it
  contains a marker the tool leaves there (`CACHEDIR.TAG` and `.rustc_info.json` for Cargo's
  `target`, `pyvenv.cfg` for a Python virtual environment...);
* a **global cache** (`~/.cargo/registry`, the pnpm store...) is recognized only when it
  contains one of its markers.

Each target has a *kind* and says whether it is **regenerable**: whether your tools can rebuild
it. Toolchains (Rust toolchains, Node versions, the Android SDK...) are never regenerable in
Slimmy's sense, and are never offered for deletion.

| Kind | Examples |
|---|---|
| dependencies | `node_modules`, `vendor`, Python virtual environments, `Pods`, `deps` |
| build output | `target`, `build`, `.next`, `obj`, `bin`, `zig-out`, `_build` |
| project cache | `.turbo`, `.vite`, `.mypy_cache`, `__pycache__`, `.gradle`, `.dart_tool` |
| shared cache | `~/.cargo/registry`, npm, Yarn, pnpm, pip, uv, Gradle, Maven, Go, NuGet caches |
| toolchain | `~/.rustup/toolchains`, nvm/fnm/Volta Node versions, pyenv versions, Android SDK |

## Built-in adapters

| Ecosystem | Projects (manifests) | What is found |
|---|---|---|
| Rust | `Cargo.toml` | `target`; Cargo registry and Git checkouts, a shared `CARGO_TARGET_DIR`, sccache, the Mr Boxington (`mbx`) cache and the build folders of the huacnlee/cargo fork; rustup toolchains |
| JavaScript / TypeScript | `package.json`, `deno.json` | `node_modules`; Next.js, Nuxt, SvelteKit, Astro, Turborepo, Vite, Parcel and Angular caches; npm, Yarn, pnpm, Bun and Deno caches; Node versions |
| PHP | `composer.json` | `vendor`; Composer cache |
| Python | `pyproject.toml`, `requirements.txt`, `setup.py` and others | virtual environments, `.tox`, `.nox`, mypy, pytest, Ruff caches, `__pycache__`; pip, uv, Poetry caches; Pipenv environments; pyenv versions |
| C and C++ | `CMakeLists.txt`, `meson.build`, Conan, vcpkg | CMake and Meson build folders, `vcpkg_installed`; ccache, Conan packages, vcpkg archives |
| Android | Gradle Android projects | `build`, `.cxx`, `.externalNativeBuild`; Android build cache; Android SDK |
| Java and JVM | Maven, Gradle, sbt | `target`, `build`, `.gradle`; Gradle caches and distributions, Maven repository, Ivy and Coursier caches |
| Go | `go.mod` | Go build cache and module cache |
| .NET | `*.csproj`, `*.sln` and others | `obj`, `bin`; NuGet packages and HTTP cache |
| Swift and Xcode | `Package.swift`, Xcode projects, `Podfile` | `.build`, `Pods`, Xcode DerivedData; SwiftPM and CocoaPods caches |
| Zig | `build.zig` | `.zig-cache`, `zig-cache`, `zig-out`; Zig global cache |
| Dart and Flutter | `pubspec.yaml` | `.dart_tool`, `build`; pub cache |
| Ruby | `Gemfile` | `vendor/bundle`, `vendor/cache`; Bundler cache; installed gems |
| Elixir | `mix.exs` | `_build`, `deps`; Hex packages, rebar3 cache |
| Docker | `Dockerfile`, `compose.yaml`, `docker-bake.hcl` and others | Tags the project. Docker's own data is analyzed through the Engine API, never through the filesystem: see [Docker](./docker.md) |

Monorepos are handled: a workspace root (a Cargo workspace, an npm/pnpm/Yarn workspace...) is
one project, and its members' targets belong to it.

## Shared stores and links

Some caches are the source of links from elsewhere: every `node_modules` of a pnpm project
hard-links into the pnpm store, and moving that store would break the links or duplicate the
data. Such locations are marked `link_source`; Slimmy never moves them into a store and never
offers to delete them. Hard links are counted once, so the pnpm store and the `node_modules`
pointing into it are not both reported as savings.

## Adding or changing rules

Put TOML files in `~/.config/slimmy/rules/` to add adapters, add targets to an existing one, or
disable built-in rules. The format, with examples, is in the
[rules reference](../reference/rules.md). A file with an error is skipped with a warning; the
others keep working.
