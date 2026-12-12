# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.6.0 (commit `9b5267fca6d0`) |
| Date | 2026-12-12 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 7763 64-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | Virtual Disk (rotational) |
| Filesystem | ext4 (`rw,relatime`) |
| FUSE | fusermount3 version: 3.14.0 |
| Repetitions | 3 |
| cargo | cargo 1.100.1 (3acc79c0c 2026-11-05) |
| composer | Composer version 2.11.3 2026-11-24 10:14:18 |
| gcc | gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 |
| git | git version 2.56.1 |
| go | go version go1.26.11 linux/amd64 |
| gradle | Gradle 9.9.3 |
| java | openjdk 17.0.21.1 2026-11-17 |
| make | GNU Make 4.3 |
| node | v22.23.5 |
| npm | 10.9.9 |
| php | PHP 8.3.6 (cli) (built: Nov 18 2026 23:42:07) (NTS) |
| pnpm | 12.28.0 |
| python3 | Python 3.12.3 |
| rustc | rustc 1.100.1 (20ddd0171 2026-11-25) |
| zstd (library) | 1.6.0 |
| Load average at the end (1, 5, 15 min) | 1.08, 2.86, 4.00 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Summary (Slimmy defaults: zstd 3, 128 KiB blocks)

| Corpus | Files | Logical | On disk before | In a Slimmy store | Saved |
|---|---:|---:|---:|---:|---:|
| Rust (target/ of ripgrep) | 495 | 416 MiB | 418 MiB | 111 MiB | 73.3 % |
| Rust (two worktrees' target/) | 696 | 406 MiB | 409 MiB | 66.4 MiB | 83.8 % |
| JavaScript (node_modules) | 10342 | 500 MiB | 533 MiB | 165 MiB | 69.0 % |
| Python (.venv with NumPy and pandas) | 6580 | 149 MiB | 167 MiB | 53.1 MiB | 68.2 % |
| C/C++ (zstd sources and objects) | 732 | 14.1 MiB | 16.2 MiB | 6.7 MiB | 58.9 % |
| **Total** | | | **1.51 GiB** | **403 MiB** | **73.9 %** |

"On disk" is allocated blocks, each inode counted once. The store figure includes its index and log.

### Compression alone, deduplication alone, both

Block data only (no index or log), for zstd 3 with 128 KiB blocks. Deduplication is by block content.

| Corpus | Logical | Compression only | Deduplication only | Both |
|---|---:|---:|---:|---:|
| Rust (target/ of ripgrep) | 416 MiB | 110 MiB | 416 MiB | 110 MiB |
| Rust (two worktrees' target/) | 406 MiB | 106 MiB | 251 MiB | 65.3 MiB |
| JavaScript (node_modules) | 500 MiB | 158 MiB | 497 MiB | 157 MiB |
| Python (.venv with NumPy and pandas) | 149 MiB | 48.5 MiB | 148 MiB | 48.2 MiB |
| C/C++ (zstd sources and objects) | 14.1 MiB | 6.6 MiB | 13.0 MiB | 6.1 MiB |

### Rust (target/ of ripgrep)

Rust CLI — ripgrep 14.1.1 — `target` after the build benchmark

495 files, 416 MiB logical, 418 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 417 MiB | 1.1 MiB | 1.00 | 0.2 % | 471 (468–478) | 1827 (1816–1835) | 3 / 56 / 65 | 454 ms / 228 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 351 (344–356) | 1053 (1032–1055) | 3 / 115 / 130 | 1.15 s / 395 ms | 109 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 303 (301–303) | 776 (776–780) | 3 / 156 / 196 | 1.35 s / 536 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 111 MiB | 1.3 MiB | 3.73 | 73.3 % | 240 (238–240) | 743 (710–753) | 3 / 157 / 204 | 1.71 s / 559 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.8 MiB | 3.99 | 75.1 % | 84 (84–84) | 749 (748–756) | 3 / 157 / 212 | 4.92 s / 556 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 2.0 MiB | 4.06 | 75.5 % | 54 (54–54) | 789 (788–791) | 3 / 150 / 203 | 7.64 s / 527 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 233 (232–233) | 718 (717–719) | 3 / 94 / 114 | 1.76 s / 579 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 216 (216–217) | 739 (739–740) | 3 / 290 / 402 | 1.90 s / 563 ms | 111 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 891 (877–902) | 1850 (1835–1859) | 3 / 57 / 61 | 399 ms / 219 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 490 (487–494) | 1024 (1005–1036) | 3 / 115 / 128 | 805 ms / 396 ms | 109 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 420 (410–428) | 766 (759–768) | 3 / 159 / 197 | 940 ms / 530 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 357 (355–358) | 768 (760–771) | 3 / 161 / 201 | 1.12 s / 529 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.4 MiB | 6.52 | 84.8 % | 134 (133–134) | 763 (762–765) | 3 / 163 / 213 | 3.02 s / 532 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.7 MiB | 6.63 | 85.0 % | 87 (87–87) | 796 (791–798) | 3 / 157 / 207 | 4.66 s / 510 ms | 111 MiB | 1.02× |
| zstd 3 | 64 KiB | 67.7 MiB | 1.9 MiB | 6.00 | 83.5 % | 346 (331–347) | 726 (724–730) | 3 / 96 / 129 | 1.16 s / 559 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 321 (319–323) | 746 (739–746) | 3 / 296 / 405 | 1.25 s / 544 ms | 111 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 13.8 MiB | 0.99 | 5.0 % | 365 (361–369) | 1491 (1478–1491) | 7 / 21 / 62 | 993 ms / 336 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 13.8 MiB | 2.15 | 56.3 % | 255 (254–257) | 931 (920–933) | 8 / 36 / 115 | 1.91 s / 538 ms | 128 MiB | 1.03× |
| zstd 1 | 128 KiB | 173 MiB | 14.1 MiB | 2.89 | 67.5 % | 217 (216–217) | 666 (666–670) | 10 / 46 / 145 | 2.26 s / 751 ms | 132 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.4 MiB | 3.03 | 69.0 % | 177 (177–178) | 660 (660–663) | 10 / 47 / 143 | 2.79 s / 758 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.3 MiB | 3.22 | 70.8 % | 70 (69–71) | 652 (646–654) | 10 / 49 / 146 | 7.07 s / 767 ms | 130 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 16.1 MiB | 3.26 | 71.2 % | 47 (47–47) | 676 (674–676) | 10 / 47 / 141 | 10.6 s / 740 ms | 131 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.8 MiB | 2.95 | 68.2 % | 176 (176–176) | 632 (632–637) | 10 / 47 / 87 | 2.81 s / 792 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 162 (162–163) | 649 (647–654) | 10 / 46 / 279 | 3.04 s / 771 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 295 (287–296) | 1242 (1226–1243) | 8 / 32 / 70 | 474 ms / 120 ms | 109 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.0 MiB | 2.06 | 56.7 % | 190 (188–191) | 787 (704–794) | 9 / 59 / 117 | 765 ms / 189 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.8 MiB | 7.1 MiB | 2.67 | 66.6 % | 163 (163–164) | 572 (567–574) | 13 / 78 / 160 | 901 ms / 261 ms | 111 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.0 MiB | 2.81 | 68.2 % | 138 (138–140) | 573 (572–574) | 13 / 78 / 164 | 1.06 s / 260 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.1 MiB | 2.99 | 70.1 % | 62 (62–62) | 568 (568–569) | 13 / 78 / 164 | 2.38 s / 262 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 42 (42–42) | 580 (574–580) | 12 / 75 / 157 | 3.52 s / 257 ms | 110 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 134 (133–135) | 543 (540–551) | 13 / 74 / 97 | 1.10 s / 274 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 6.9 MiB | 2.88 | 69.0 % | 130 (129–131) | 553 (551–559) | 13 / 78 / 251 | 1.13 s / 269 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 226 (224–232) | 1208 (1181–1220) | 3 / 11 / 42 | 57 ms / 12 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 178 (176–179) | 901 (897–903) | 3 / 15 / 67 | 75 ms / 16 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 58.0 % | 153 (152–154) | 684 (682–686) | 3 / 20 / 92 | 88 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 138 (138–139) | 677 (675–678) | 3 / 21 / 91 | 98 ms / 21 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 75 (74–75) | 682 (675–683) | 3 / 20 / 92 | 185 ms / 21 ms | 26 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 53 (52–53) | 688 (675–689) | 3 / 20 / 91 | 263 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.08 | 58.2 % | 135 (134–136) | 647 (647–649) | 3 / 22 / 78 | 101 ms / 22 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 135 (135–135) | 673 (669–678) | 3 / 20 / 90 | 101 ms / 21 ms | 26 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.6.0 (commit `9b5267fca6d0`) |
| Date | 2026-12-12 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 7763 64-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | Virtual Disk (rotational) |
| Filesystem | ext4 (`rw,relatime`) |
| FUSE | fusermount3 version: 3.14.0 |
| Repetitions | 3 |
| cargo | cargo 1.100.1 (3acc79c0c 2026-11-05) |
| composer | Composer version 2.11.3 2026-11-24 10:14:18 |
| gcc | gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 |
| git | git version 2.56.1 |
| go | go version go1.26.11 linux/amd64 |
| gradle | Welcome to Gradle 9.9.3! |
| java | openjdk 17.0.21.1 2026-11-17 |
| make | GNU Make 4.3 |
| node | v22.23.5 |
| npm | 10.9.9 |
| php | PHP 8.3.6 (cli) (built: Nov 18 2026 23:42:07) (NTS) |
| pnpm | 12.28.0 |
| python3 | Python 3.12.3 |
| rustc | rustc 1.100.1 (20ddd0171 2026-11-25) |
| zstd (library) | 1.6.0 |
| Load average at the end (1, 5, 15 min) | 3.66, 5.91, 5.12 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 9.05 s (9.04 s–9.10 s) | 9.85 s (9.12 s–9.97 s) [1.09×] | 9.56 s (9.45 s–9.87 s) [1.06×] |
| no-op build | 40 ms (39 ms–40 ms) | 58 ms (56 ms–61 ms) [1.46×] | 56 ms (55 ms–59 ms) [1.41×] |
| incremental build | 1.79 s (1.77 s–1.81 s) | 1.94 s (1.90 s–1.96 s) [1.09×] | 1.92 s (1.92 s–1.92 s) [1.07×] |
| unit tests | 5.60 s (5.57 s–5.63 s) | 6.07 s (5.98 s–6.12 s) [1.08×] | 5.99 s (5.98 s–6.58 s) [1.07×] |
| launch ×100 | 143 ms (141 ms–146 ms) | 165 ms (165 ms–169 ms) [1.15×] | 166 ms (166 ms–170 ms) [1.16×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 607 MiB for 416 MiB logical | 166 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 16.9 s (16.9 s–17.0 s) | 17.7 s (17.7 s–17.8 s) [1.04×] | 17.7 s (17.7 s–18.7 s) [1.04×] |
| no-op build ×2 in parallel | 1.80 s (1.79 s–1.81 s) | 2.01 s (2.00 s–2.02 s) [1.12×] | 2.06 s (2.01 s–2.06 s) [1.14×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 434 MiB for 406 MiB logical | 120 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 6.33 s (6.30 s–6.36 s) | 8.58 s (8.51 s–9.40 s) [1.36×] | 8.55 s (8.50 s–10.5 s) [1.35×] |
| tsc type check | 1.94 s (1.93 s–1.94 s) | 1.97 s (1.92 s–2.01 s) [1.02×] | 1.97 s (1.94 s–1.97 s) [1.02×] |
| vite build | 1000 ms (969 ms–1.02 s) | 1.00 s (996 ms–1.06 s) [1.00×] | 989 ms (981 ms–1.01 s) [0.99×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 542 MiB for 500 MiB logical | 198 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 8.99 s (8.98 s–9.04 s) | 12.0 s (11.9 s–12.2 s) [1.34×] | 12.1 s (12.0 s–12.7 s) [1.34×] |
| import ×10 | 3.05 s (3.04 s–3.08 s) | 3.73 s (3.72 s–3.74 s) [1.22×] | 3.78 s (3.72 s–3.80 s) [1.24×] |
| compute | 342 ms (341 ms–343 ms) | 412 ms (402 ms–414 ms) [1.20×] | 415 ms (404 ms–457 ms) [1.21×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 264 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 12.7 s (12.7 s–12.8 s) | 12.8 s (12.7 s–12.9 s) [1.01×] | 12.7 s (12.7 s–12.7 s) [1.00×] |
| no-op build | 112 ms (112 ms–113 ms) | 117 ms (117 ms–118 ms) [1.05×] | 120 ms (117 ms–120 ms) [1.07×] |
| incremental build | 2.20 s (2.20 s–2.21 s) | 2.23 s (2.21 s–2.24 s) [1.02×] | 2.23 s (2.22 s–2.24 s) [1.01×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.4 MiB for 2.5 MiB logical | 1.9 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 65.9 s (64.5 s–65.9 s) | 65.6 s (65.3 s–70.3 s) [1.00×] | 66.2 s (65.6 s–67.0 s) [1.00×] |
| no-op build | 224 ms (214 ms–224 ms) | 333 ms (324 ms–343 ms) [1.49×] | 333 ms (326 ms–344 ms) [1.49×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 6.20 s (6.12 s–6.30 s) | 6.22 s (6.14 s–25.5 s) [1.00×] | 6.39 s (6.18 s–6.40 s) [1.03×] |
| no-op build | 5.77 s (5.66 s–5.93 s) | 5.63 s (5.53 s–5.67 s) [0.98×] | 5.31 s (5.23 s–5.35 s) [0.92×] |
| tests | 7.19 s (7.18 s–7.20 s) | 7.20 s (6.93 s–9.50 s) [1.00×] | 7.27 s (7.00 s–7.33 s) [1.01×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.6.0 (commit `9b5267fca6d0`) |
| Date | 2026-12-12 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 7763 64-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | Virtual Disk (rotational) |
| Filesystem | ext4 (`rw,relatime`) |
| FUSE | fusermount3 version: 3.14.0 |
| Repetitions | 3 |
| cargo | cargo 1.100.1 (3acc79c0c 2026-11-05) |
| composer | Composer version 2.11.3 2026-11-24 10:14:18 |
| gcc | gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 |
| git | git version 2.56.1 |
| go | go version go1.26.11 linux/amd64 |
| gradle | Gradle 9.9.3 |
| java | openjdk 17.0.21.1 2026-11-17 |
| make | GNU Make 4.3 |
| node | v22.23.5 |
| npm | 10.9.9 |
| php | PHP 8.3.6 (cli) (built: Nov 18 2026 23:42:07) (NTS) |
| pnpm | 12.28.0 |
| python3 | Python 3.12.3 |
| rustc | rustc 1.100.1 (20ddd0171 2026-11-25) |
| zstd (library) | 1.6.0 |
| Load average at the end (1, 5, 15 min) | 1.13, 2.60, 3.85 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 38208 (38034–38415) | 4232 (4178–4859) | 3943 (3688–4268) |
| Stat 5 000 files | files/s | 422953 (418613–423839) | 44017 (42381–44085) | 37044 (34558–44561) |
| Read 5 000 small files, cold | files/s | 129433 (129011–130664) | 8159 (7465–8635) | 7426 (7230–7536) |
| Read 5 000 small files, 8 threads, cold | files/s | 366533 (336674–372375) | 16482 (16171–16800) | 14165 (13930–14388) |
| Delete 5 000 files | files/s | 59490 (59444–60204) | 9318 (9147–10584) | 10153 (9228–10199) |
| Sequential write, 256 MiB + fsync | MiB/s | 544 (540–554) | 508 (502–518) | 167 (167–168) |
| Sequential read, cold | MiB/s | 402 (402–404) | 1147 (1121–1151) | 611 (597–612) |
| Sequential read, warm | MiB/s | 15639 (14839–16169) | 10073 (9685–10223) | 8960 (8877–9570) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 121 / 167 / 231 | 87 / 145 / 177 | 170 / 247 / 324 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 113 / 149 / 226 | 83 / 144 / 172 | 171 / 243 / 268 |
| Launch an executable | µs p50 / p95 / p99 | 495 / 576 / 659 | 537 / 611 / 674 | 539 / 607 / 697 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
