# Detection rules

Slimmy's [ecosystem adapters](../guide/ecosystems.md) are declarative TOML. The built-in ones
are in
[`crates/slimmy-ecosystems/src/builtin.toml`](https://github.com/ndnci/slimmy/blob/main/crates/slimmy-ecosystems/src/builtin.toml),
written in exactly the format of this page: any entry there can be copied into your own file
and adapted.

Your rule files go in the `rules` folder next to the configuration
(`~/.config/slimmy/rules/*.toml` on Linux). They are read in file-name order. Your adapters are
consulted before the built-in ones, so they can claim a folder first. A file that does not
parse or fails validation is skipped as a whole, with a warning in `slimmy doctor`,
`slimmy config rules` and the desktop application; the other files keep working.

```sh
slimmy config rules          # every rule, built in and yours, with its source
```

## A rule file

```toml
# Switch rules off, by identifier (built in or not).
disable = ["python.pycache"]

[[adapter]]
id = "bazel"
manifests = ["MODULE.bazel", "WORKSPACE", "WORKSPACE.bazel"]

[[adapter.target]]
id = "bazel-out"
path = "bazel-out"
kind = "build-artifacts"
requires = ["volatile-status.txt", "stable-status.txt"]

[[adapter.global]]
id = "bazel-cache"
paths = ["${BAZEL_OUTPUT_USER_ROOT:-{cache}/bazel}"]
markers = ["_bazel_*"]
```

Rule identifiers are `<adapter>.<target or global>`, here `bazel.bazel-out` and
`bazel.bazel-cache`. They appear in plans, in the history and in `disable`, so keep them
stable.

## `[[adapter]]`

| Key | Required | Meaning |
|---|---|---|
| `id` | yes | Ecosystem identifier. Reusing a built-in identifier (`rust`, `javascript`...) adds to that ecosystem. |
| `manifests` | if there are targets | [Conditions](#conditions): a folder where one holds is a project of this ecosystem. |
| `workspace` | no | Conditions that make a project a monorepo root: its sub-projects belong to it. |
| `target` | no | Folders inside a project. |
| `global` | no | Locations outside projects: shared caches and toolchains. |

## `[[adapter.target]]`

| Key | Default | Meaning |
|---|---|---|
| `id` | required | Rule identifier within the adapter. |
| `path` | required | Path relative to the project folder (`node_modules`, `.angular/cache`). A single-component path may be a `*` pattern (`cmake-build-*`, or `*` for any folder). |
| `kind` | required | `dependencies`, `build-artifacts` or `project-cache`. |
| `requires` | `[]` | Relative patterns: the folder must contain at least one. Required for `*` patterns and recursive rules. |
| `when` | `[]` | Conditions on the project folder; at least one must hold. Empty: the manifest is enough. |
| `regenerable` | `true` | Whether tools can rebuild the content. Only regenerable folders are ever offered for deletion. |
| `recursive` | `false` | Match at any depth below the project, not only next to the manifest (`__pycache__`). Needs a literal one-component `path` and `requires`. |
| `caches` | `[]` | Folders inside the target that only hold the tool's own cache, which it rebuilds by itself (`["*/incremental", "*/*/incremental"]`). Each can be offered for deletion alone while the target is in use. Relative paths, at most three levels, a component may be `*` except the last. Only in a regenerable target. |
| `variants` | `[]` | Folders inside the target that each hold the builds of one thing side by side, in subfolders named by a hash (`["*/build/*"]` for Cargo's `<profile>/build/<package>/<hash>`). A build that nothing used for seven days, while a newer one of the same thing was, can be offered for deletion. Two to four levels, a component may be `*`. Only in a regenerable target. |

## `[[adapter.global]]`

| Key | Default | Meaning |
|---|---|---|
| `id` | required | Rule identifier within the adapter. |
| `paths` | required | [Location templates](#location-templates), tried in order; every one that exists is reported. |
| `markers` | required | Relative patterns: the location must contain at least one. A location alone proves nothing. |
| `kind` | `global-cache` | `global-cache` or `toolchain` (or a project kind). |
| `regenerable` | `true` | As for targets. Use `false` for toolchains and anything not rebuilt automatically. |
| `link_source` | `false` | Other places link into this one (the pnpm store): never moved, never deleted. |
| `caches` | `[]` | As for targets. |
| `prune` | `[]` | The tool's own command that removes from this location only what nothing uses any more, as a program name and its arguments, run without a shell in the home folder (`["pnpm", "store", "prune"]`). Offered on request when the program is on `PATH`, never automatically; what it frees is measured. |

## `[[adapter.tuning]]`

A setting of the ecosystem's tool that keeps space from being used in the first place. It is
offered (desktop dashboard, `slimmy tune`), never applied on its own. Applying it records what
the key held and changes that key only; undoing puts the record back, unless the key was
changed since, in which case it is the user's and is left alone.

| Key | Default | Meaning |
|---|---|---|
| `id` | required | Identifier within the adapter. |
| `file` | required | [Location template](#location-templates) of the tool's configuration file. |
| `format` | required | `toml` (a dotted key, tables created as needed and removed again if left empty) or `yaml` (a top-level key). |
| `key` | required | Plain words joined by dots (`profile.dev.debug`); one word in YAML. |
| `value` | required | A boolean, a whole number or a plain word. |

The built-in settings are `rust.dev-line-tables-only` (`profile.dev.debug = "line-tables-only"`
in Cargo's `config.toml`) and `javascript.yarn-global-cache` (`enableGlobalCache: true` in
`~/.yarnrc.yml`).

## Conditions

A condition is `file` or `file:text`:

* `Cargo.toml` — the file exists in the folder;
* `Cargo.toml:[workspace]` — it exists and contains the text `[workspace]`;
* file names may use `*`: `*.csproj`, `requirements*.txt`.

## Location templates

| Template | Expands to |
|---|---|
| `~` | Your home folder. |
| `{cache}` | The per-user cache folder (`~/.cache`, `~/Library/Caches`, `%LOCALAPPDATA%`). |
| `{data}` | The per-user data folder (`~/.local/share`, `~/Library/Application Support`, `%APPDATA%`). |
| `{config}` | The per-user configuration folder. |
| `{localappdata}` | `%LOCALAPPDATA%`, on Windows only; elsewhere the template is skipped. |
| `${VAR}` | An environment variable; the template is skipped when it is unset. |
| `${VAR:-fallback}` | The variable, or the fallback template (which may itself use `~`, `{…}` or `${…}`). |

A template must start with `/`, `~`, `{` or `$`.

## Validation

Rules that could match on a name alone, or reach outside what they describe, are rejected:

* identifiers use lowercase letters, digits and dashes, up to 64 characters;
* patterns in `path`, `requires` and `markers` are relative, without `.` or `..` components;
* an adapter with targets needs `manifests`;
* a `*` target needs `requires`; a recursive target needs `requires` and a literal name;
* a global location needs `markers`;
* `global-cache` and `toolchain` are for global locations only;
* `caches` end with a literal name, at most three levels down, in a regenerable rule;
* `prune` starts with a bare program name: no path, no shell line.

Whatever the rules say, Slimmy never touches a Git repository, a mount point, another user's
files, or a protected folder ([details](../guide/projects.md#protecting-and-excluding)).
