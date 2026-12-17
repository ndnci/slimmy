# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.7.0 (commit `9818e48d9f5d`) |
| Date | 2026-12-17 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | INTEL(R) XEON(R) PLATINUM 8573C (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 1.11, 2.88, 4.07 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Summary (Slimmy defaults: zstd 3, 128 KiB blocks)

| Corpus | Files | Logical | On disk before | In a Slimmy store | Saved |
|---|---:|---:|---:|---:|---:|
| Rust (target/ of ripgrep) | 495 | 416 MiB | 418 MiB | 112 MiB | 73.3 % |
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
| C/C++ (zstd sources and objects) | 14.1 MiB | 6.6 MiB | 12.9 MiB | 6.1 MiB |

### Rust (target/ of ripgrep)

Rust CLI — ripgrep 14.1.1 — `target` after the build benchmark

495 files, 416 MiB logical, 418 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 417 MiB | 1.5 MiB | 1.00 | 0.2 % | 173 (170–174) | 1968 (1968–1985) | 3 / 54 / 63 | 439 ms / 211 ms | 110 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 207 (205–211) | 1101 (1099–1109) | 3 / 108 / 122 | 1.26 s / 378 ms | 110 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 231 (230–233) | 768 (765–770) | 3 / 158 / 207 | 1.33 s / 542 ms | 111 MiB | 1.01× |
| zstd 3 | 128 KiB | 112 MiB | 1.3 MiB | 3.73 | 73.3 % | 205 (204–205) | 748 (746–754) | 3 / 161 / 212 | 1.58 s / 556 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.8 MiB | 3.99 | 75.1 % | 84 (84–84) | 741 (724–744) | 3 / 161 / 220 | 4.55 s / 562 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 2.0 MiB | 4.06 | 75.5 % | 54 (54–54) | 773 (759–779) | 3 / 157 / 223 | 7.26 s / 538 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 199 (198–199) | 710 (709–711) | 3 / 94 / 121 | 1.63 s / 586 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 193 (192–194) | 724 (719–731) | 3 / 295 / 419 | 1.72 s / 574 ms | 112 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.3 MiB | 1.61 | 38.4 % | 284 (275–291) | 1975 (1958–2029) | 3 / 54 / 59 | 387 ms / 206 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 327 (326–328) | 1099 (1099–1100) | 3 / 105 / 119 | 845 ms / 369 ms | 109 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 345 (339–346) | 763 (735–775) | 3 / 159 / 206 | 896 ms / 532 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 313 (311–314) | 763 (749–764) | 3 / 163 / 211 | 1.04 s / 532 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.4 MiB | 6.53 | 84.8 % | 135 (135–135) | 754 (752–757) | 3 / 165 / 221 | 2.76 s / 538 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.7 MiB | 6.63 | 85.0 % | 88 (88–88) | 786 (782–788) | 3 / 163 / 221 | 4.36 s / 517 ms | 111 MiB | 1.02× |
| zstd 3 | 64 KiB | 67.7 MiB | 1.9 MiB | 6.00 | 83.5 % | 302 (300–305) | 717 (716–719) | 3 / 98 / 123 | 1.08 s / 566 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 293 (293–294) | 740 (736–742) | 3 / 297 / 421 | 1.12 s / 548 ms | 111 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 14.4 MiB | 0.99 | 5.0 % | 152 (148–154) | 1620 (1610–1622) | 7 / 20 / 59 | 852 ms / 309 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 14.5 MiB | 2.15 | 56.3 % | 170 (167–175) | 1002 (987–1002) | 7 / 34 / 110 | 1.89 s / 499 ms | 129 MiB | 1.04× |
| zstd 1 | 128 KiB | 173 MiB | 14.4 MiB | 2.89 | 67.5 % | 178 (177–179) | 672 (667–675) | 9 / 49 / 152 | 2.09 s / 744 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.4 MiB | 3.03 | 69.0 % | 159 (158–159) | 664 (661–666) | 9 / 49 / 151 | 2.46 s / 753 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.6 MiB | 3.21 | 70.8 % | 71 (71–71) | 662 (660–662) | 9 / 49 / 150 | 6.36 s / 756 ms | 132 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 16.2 MiB | 3.25 | 71.2 % | 47 (47–47) | 671 (671–674) | 9 / 49 / 143 | 10.1 s / 745 ms | 130 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.7 MiB | 2.95 | 68.2 % | 154 (154–154) | 628 (626–631) | 9 / 49 / 91 | 2.53 s / 797 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.8 MiB | 3.13 | 70.0 % | 150 (150–150) | 649 (646–650) | 9 / 48 / 279 | 2.66 s / 770 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 148 (146–149) | 1339 (1326–1342) | 7 / 31 / 63 | 386 ms / 111 ms | 109 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 147 (146–147) | 849 (832–849) | 8 / 58 / 110 | 722 ms / 176 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.1 MiB | 2.67 | 66.6 % | 145 (144–145) | 576 (571–579) | 12 / 80 / 168 | 795 ms / 259 ms | 110 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 130 (129–131) | 570 (567–574) | 12 / 81 / 171 | 919 ms / 261 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.1 MiB | 2.98 | 70.1 % | 62 (62–63) | 574 (573–576) | 12 / 81 / 168 | 2.17 s / 260 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 41 (41–41) | 587 (584–590) | 12 / 78 / 167 | 3.44 s / 254 ms | 110 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 127 (126–128) | 545 (519–547) | 12 / 76 / 102 | 935 ms / 273 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 7.0 MiB | 2.88 | 69.0 % | 126 (123–127) | 560 (559–560) | 12 / 80 / 266 | 962 ms / 266 ms | 114 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 146 (142–147) | 1375 (1348–1414) | 3 / 10 / 37 | 44 ms / 10 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 143 (138–143) | 969 (967–982) | 3 / 14 / 61 | 68 ms / 15 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 57.9 % | 138 (135–139) | 702 (696–714) | 3 / 20 / 93 | 76 ms / 20 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 135 (131–137) | 714 (709–717) | 3 / 20 / 91 | 83 ms / 20 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 75 (74–76) | 698 (694–705) | 3 / 19 / 89 | 165 ms / 20 ms | 27 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 52 (51–52) | 721 (715–730) | 3 / 20 / 88 | 250 ms / 20 ms | 27 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.09 | 58.3 % | 130 (130–131) | 680 (679–684) | 3 / 22 / 76 | 85 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 133 (131–133) | 701 (697–713) | 3 / 19 / 87 | 85 ms / 20 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.7.0 (commit `9818e48d9f5d`) |
| Date | 2026-12-17 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | INTEL(R) XEON(R) PLATINUM 8573C (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 3.83, 6.47, 5.34 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 8.84 s (8.80 s–9.02 s) | 9.05 s (8.97 s–10.7 s) [1.02×] | 9.15 s (9.13 s–9.45 s) [1.04×] |
| no-op build | 36 ms (35 ms–36 ms) | 52 ms (52 ms–54 ms) [1.47×] | 60 ms (54 ms–63 ms) [1.67×] |
| incremental build | 1.81 s (1.80 s–1.83 s) | 1.91 s (1.84 s–1.94 s) [1.06×] | 1.90 s (1.87 s–1.90 s) [1.05×] |
| unit tests | 5.16 s (5.15 s–5.16 s) | 5.39 s (5.39 s–6.53 s) [1.04×] | 5.43 s (5.41 s–6.24 s) [1.05×] |
| launch ×100 | 115 ms (115 ms–116 ms) | 130 ms (125 ms–136 ms) [1.13×] | 128 ms (126 ms–131 ms) [1.11×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 607 MiB for 416 MiB logical | 166 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 16.0 s (15.8 s–16.1 s) | 16.9 s (16.8 s–18.5 s) [1.06×] | 16.8 s (16.7 s–17.6 s) [1.05×] |
| no-op build ×2 in parallel | 1.78 s (1.77 s–1.79 s) | 2.01 s (1.97 s–2.30 s) [1.13×] | 1.98 s (1.96 s–1.99 s) [1.11×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 436 MiB for 406 MiB logical | 119 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 5.93 s (5.90 s–5.99 s) | 7.89 s (7.84 s–11.4 s) [1.33×] | 7.87 s (7.75 s–10.4 s) [1.33×] |
| tsc type check | 1.70 s (1.70 s–1.71 s) | 1.74 s (1.73 s–1.80 s) [1.02×] | 1.74 s (1.72 s–1.90 s) [1.02×] |
| vite build | 914 ms (913 ms–931 ms) | 959 ms (944 ms–985 ms) [1.05×] | 942 ms (927 ms–945 ms) [1.03×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 8.58 s (8.54 s–8.61 s) | 11.8 s (11.6 s–13.4 s) [1.37×] | 11.7 s (11.7 s–12.3 s) [1.36×] |
| import ×10 | 3.02 s (3.01 s–3.04 s) | 3.58 s (3.58 s–3.66 s) [1.19×] | 3.57 s (3.52 s–3.64 s) [1.18×] |
| compute | 332 ms (332 ms–337 ms) | 386 ms (385 ms–389 ms) [1.16×] | 388 ms (384 ms–391 ms) [1.17×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 263 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 12.1 s (12.1 s–12.3 s) | 12.1 s (12.1 s–12.1 s) [1.00×] | 12.2 s (12.1 s–12.2 s) [1.01×] |
| no-op build | 103 ms (103 ms–103 ms) | 108 ms (107 ms–109 ms) [1.04×] | 106 ms (105 ms–109 ms) [1.02×] |
| incremental build | 2.17 s (2.16 s–2.17 s) | 2.20 s (2.18 s–2.20 s) [1.01×] | 2.20 s (2.19 s–2.21 s) [1.01×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.4 MiB for 2.5 MiB logical | 1.9 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 59.6 s (59.6 s–59.7 s) | 61.9 s (61.3 s–67.7 s) [1.04×] | 61.1 s (60.6 s–62.2 s) [1.02×] |
| no-op build | 184 ms (179 ms–189 ms) | 271 ms (265 ms–274 ms) [1.47×] | 271 ms (266 ms–273 ms) [1.47×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 5.05 s (5.03 s–5.38 s) | 4.99 s (4.95 s–19.7 s) [0.99×] | 5.19 s (4.99 s–5.47 s) [1.03×] |
| no-op build | 4.86 s (4.67 s–5.09 s) | 4.72 s (4.41 s–4.78 s) [0.97×] | 4.70 s (4.65 s–4.76 s) [0.97×] |
| tests | 6.25 s (5.91 s–6.45 s) | 6.28 s (6.26 s–8.24 s) [1.00×] | 6.20 s (6.11 s–6.34 s) [0.99×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.7.0 (commit `9818e48d9f5d`) |
| Date | 2026-12-17 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | INTEL(R) XEON(R) PLATINUM 8573C (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 1.22, 2.61, 3.90 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 76940 (76865–77903) | 4312 (4293–4546) | 4026 (3958–4634) |
| Stat 5 000 files | files/s | 790958 (782899–799401) | 36077 (33104–37308) | 32872 (29783–43958) |
| Read 5 000 small files, cold | files/s | 240132 (235817–255987) | 7485 (7479–8011) | 7838 (7671–8013) |
| Read 5 000 small files, 8 threads, cold | files/s | 612399 (549681–618898) | 19996 (19568–24542) | 17780 (17233–20064) |
| Delete 5 000 files | files/s | 129047 (124365–129760) | 10264 (10054–10319) | 11318 (9836–11382) |
| Sequential write, 256 MiB + fsync | MiB/s | 176 (175–184) | 167 (157–181) | 154 (150–155) |
| Sequential read, cold | MiB/s | 240 (240–241) | 1231 (1211–1266) | 680 (662–697) |
| Sequential read, warm | MiB/s | 9792 (9608–10091) | 7010 (6777–7153) | 7072 (6985–7146) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 181 / 221 / 271 | 82 / 142 / 176 | 179 / 227 / 323 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 161 / 194 / 224 | 79 / 139 / 163 | 177 / 220 / 250 |
| Launch an executable | µs p50 / p95 / p99 | 342 / 414 / 560 | 407 / 498 / 609 | 403 / 493 / 756 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
