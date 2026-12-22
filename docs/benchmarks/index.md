# Benchmarks

The figures are on the **[results page](./results.md)**. This page explains how they are
produced, so that anyone can run the benchmarks and check them. Slimmy does not publish
estimated, extrapolated or invented numbers.

## Where they run

The [Benchmarks workflow](https://github.com/ndnci/slimmy/actions/workflows/benchmarks.yml)
runs everything below on a GitHub-hosted Linux runner, for every published release and on
demand. Each run is kept, with its raw result files, on the
[`benchmark-results` branch](https://github.com/ndnci/slimmy/tree/benchmark-results); the
latest one is shown on the results page and in the README, which follow each new run.

GitHub-hosted runners are shared virtual machines with an ext4 disk: their timings are
noisier than a dedicated machine's, and native filesystem compression cannot be measured on
them. Compare backends within one run. Running the same tool on your own machine gives figures
for your own hardware.

## The tool

`slimmy-bench` (crate `slimmy-benchmarks`) measures, records the conditions it measured under,
and reports. It never estimates: a workload that cannot run on a machine (a missing compiler,
no FUSE) is written down as skipped, with the reason.

```sh
cargo build --release -p slimmy-benchmarks -p slimmy-fuse
slimmy-bench fetch        # check out and prepare the pinned projects
slimmy-bench storage      # compression matrix over real folders
slimmy-bench fs           # filesystem micro-benchmarks on every backend
slimmy-bench build        # real builds with the managed folder on every backend
slimmy-bench idle         # 0, 1, 10 and 30 mounted folders that nobody uses
slimmy-bench churn        # a folder rebuilt 20 times, then compacted
slimmy-bench threads      # small files read by 1 to 8 threads
slimmy-bench report --results target/bench/results
```

`slimmy benchmark <arguments>` runs `slimmy-bench` from an installed Slimmy.

The fixtures folder (`--fixtures`, `target/bench/fixtures` by default) must be on the
filesystem under test. Every measurement is repeated (`--repeat`, 3 by default).

::: tip Disk space and network
`fetch` clones and builds real projects: several gigabytes of downloads and build output.
Run it on a machine with room to spare, never on a disk that is nearly full.
:::

## What is measured

### Storage matrix

Each corpus — the folders the workloads produce, such as `target/` or `node_modules/`, plus any
`--corpus name=path` — is imported into a Slimmy store under each configuration, each in its
own process so that its memory and CPU are its own:

| Codec | Levels | Block size |
|---|---|---|
| none | — | 128 KiB |
| lz4 | — | 128 KiB |
| zstd | 1, 3, 6, 9 | 128 KiB |
| zstd | 3 | 64 KiB, 256 KiB |

Recorded: logical and physical size, space saved, write and read throughput, CPU time, peak
memory.

### Filesystem operations

The primitive operations build tools are made of, with identical, deterministic inputs:
creating, stating, reading (one thread and several in parallel) and deleting many small files;
writing and reading a large file, cold and from cache; random 4 KiB reads, cold and warm;
touching a memory-mapped file; launching a program stored in the folder. On:

* the original filesystem;
* a Slimmy store without compression (the cost of FUSE alone);
* a Slimmy store with zstd level 3 (the default for warm folders).

### Day after day

* **Folders nobody uses** (`idle`): with 0, 1, 10 and 30 mounted folders, what their processes
  write, how often they wake up, their CPU time and memory, the flushes of the disk, and how long
  the `fsync` of another program takes meanwhile. `--folders` and `--seconds` change the counts and
  the length.
* **Rebuilding again and again** (`churn`): the same files rewritten 20 times with new content
  (`--rebuilds`), with the duration, the size on disk and the bytes written after each, then the
  duration of `compact` and the size it leaves. The content is generated: it is the worst case, not
  a real project.
* **Several threads reading** (`threads`): the same small files read by 1, 2, 4 and 8 threads.

### Real builds

Real projects at pinned versions, with the folder Slimmy would manage placed on each backend
in turn, running the same steps:

| Workload | Managed folder | Steps |
|---|---|---|
| Rust: ripgrep 14.1.1 | `target` | cold, no-op and incremental build, unit tests, 100 launches |
| Rust: two Git worktrees of ripgrep | `targets` | two cold builds in parallel, two no-op builds |
| JavaScript: React 19, Next.js, Vite, TypeScript (npm) | `node_modules` | `npm ci`, `tsc` type check, `vite build` |
| JavaScript: pnpm monorepo (3 packages) | `node_modules` | `pnpm install`, resolve and run |
| Python: NumPy and pandas | `.venv` | create and install, import ×10, compute |
| C: Zstandard 1.5.7 (make, gcc) | build output | cold, no-op and incremental build |
| PHP: Symfony 7.3 components (Composer) | `vendor` | `composer install`, optimized autoload dump, autoload and run ×20 |
| Go: Hugo 0.151.0 | Go build cache | cold and no-op build |
| Java: Gradle library project | `build` | cold and no-op build, tests |

The definitions are in
[`benchmarks/workloads.toml`](https://github.com/ndnci/slimmy/blob/main/benchmarks/workloads.toml).

## How results are reported

* Wall-clock time, CPU time of the whole process tree and peak memory, as the kernel accounts
  them.
* Medians with the minimum, maximum and tail percentiles: outliers stay visible, nothing is
  averaged away.
* The conditions with every result: CPU, memory, kernel, filesystem, mount options, Slimmy's
  version and commit, tool versions.
* `slimmy-bench report` writes CSV, a Markdown report with every number, and SVG charts in
  light and dark variants.

## What the benchmarks do not tell

* Results on one machine and filesystem do not carry over to another.
* A corpus's compression ratio says nothing about another project's; that is why Slimmy
  estimates savings on your own folders before changing anything.
* The daemon's own footprint over days of use is not covered by these runs, nor is the wear of a
  disk: they give the bytes written, not what they do to an SSD.
