# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `559099ccde58`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 1.16, 2.90, 4.11 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.1 MiB | 1.00 | 0.2 % | 467 (466–477) | 1814 (1811–1845) | 3 / 57 / 67 | 450 ms / 229 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 348 (326–349) | 1039 (1035–1053) | 3 / 117 / 132 | 1.16 s / 401 ms | 109 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 301 (301–303) | 780 (780–784) | 3 / 153 / 195 | 1.35 s / 533 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 112 MiB | 1.3 MiB | 3.73 | 73.3 % | 242 (242–242) | 763 (760–771) | 3 / 160 / 207 | 1.69 s / 545 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.8 MiB | 3.99 | 75.1 % | 84 (83–84) | 756 (750–764) | 3 / 155 / 212 | 4.94 s / 550 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 2.0 MiB | 4.06 | 75.5 % | 54 (54–54) | 783 (779–792) | 3 / 150 / 204 | 7.72 s / 532 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 232 (232–233) | 721 (721–723) | 3 / 93 / 112 | 1.77 s / 577 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 216 (215–216) | 749 (748–749) | 3 / 289 / 393 | 1.90 s / 556 ms | 111 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 896 (842–901) | 1893 (1832–1904) | 3 / 58 / 66 | 397 ms / 214 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 492 (491–492) | 1043 (1040–1046) | 3 / 115 / 129 | 803 ms / 389 ms | 109 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 433 (431–433) | 781 (779–781) | 3 / 157 / 196 | 922 ms / 520 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 357 (354–358) | 779 (773–780) | 3 / 160 / 200 | 1.12 s / 521 ms | 110 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.4 MiB | 6.53 | 84.8 % | 133 (133–133) | 776 (767–776) | 3 / 162 / 211 | 3.04 s / 523 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.7 MiB | 6.63 | 85.0 % | 86 (86–86) | 799 (790–799) | 3 / 157 / 204 | 4.70 s / 508 ms | 110 MiB | 1.02× |
| zstd 3 | 64 KiB | 67.7 MiB | 1.9 MiB | 6.00 | 83.5 % | 346 (346–347) | 729 (727–730) | 3 / 95 / 115 | 1.16 s / 557 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 322 (321–323) | 749 (744–750) | 3 / 295 / 404 | 1.24 s / 542 ms | 112 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 13.8 MiB | 0.99 | 5.0 % | 362 (358–364) | 1459 (1451–1480) | 7 / 21 / 62 | 1.00 s / 343 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 13.8 MiB | 2.15 | 56.3 % | 255 (254–256) | 932 (929–945) | 8 / 42 / 115 | 1.91 s / 537 ms | 128 MiB | 1.03× |
| zstd 1 | 128 KiB | 173 MiB | 14.1 MiB | 2.89 | 67.5 % | 219 (218–220) | 671 (670–674) | 10 / 46 / 146 | 2.24 s / 746 ms | 132 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.4 MiB | 3.03 | 69.0 % | 177 (176–177) | 662 (658–667) | 10 / 48 / 143 | 2.79 s / 756 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.4 MiB | 3.22 | 70.8 % | 71 (71–71) | 665 (663–665) | 10 / 47 / 147 | 7.02 s / 753 ms | 131 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 16.1 MiB | 3.26 | 71.2 % | 47 (47–47) | 679 (670–682) | 10 / 47 / 140 | 10.6 s / 737 ms | 130 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.8 MiB | 2.95 | 68.2 % | 173 (173–174) | 629 (629–630) | 10 / 46 / 86 | 2.85 s / 795 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 162 (161–162) | 652 (639–652) | 10 / 48 / 272 | 3.05 s / 767 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 289 (286–296) | 1232 (1232–1242) | 8 / 31 / 66 | 479 ms / 121 ms | 109 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.0 MiB | 2.06 | 56.7 % | 188 (188–189) | 796 (794–803) | 9 / 58 / 114 | 769 ms / 187 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.8 MiB | 7.0 MiB | 2.67 | 66.6 % | 162 (161–162) | 576 (576–580) | 13 / 78 / 163 | 906 ms / 259 ms | 110 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.0 MiB | 2.81 | 68.2 % | 137 (137–138) | 564 (564–566) | 13 / 76 / 163 | 1.07 s / 264 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.0 MiB | 2.99 | 70.1 % | 62 (62–62) | 570 (568–570) | 12 / 78 / 161 | 2.39 s / 261 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 42 (42–42) | 582 (578–585) | 12 / 76 / 157 | 3.53 s / 256 ms | 111 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 135 (135–135) | 548 (543–549) | 13 / 75 / 98 | 1.09 s / 272 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 7.0 MiB | 2.88 | 69.0 % | 131 (130–131) | 556 (555–562) | 13 / 77 / 247 | 1.12 s / 268 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 218 (213–218) | 1242 (1230–1249) | 3 / 12 / 41 | 57 ms / 11 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 175 (174–178) | 896 (896–903) | 3 / 15 / 67 | 75 ms / 16 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 57.9 % | 152 (150–152) | 687 (683–689) | 3 / 21 / 90 | 89 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 136 (135–137) | 675 (675–676) | 3 / 20 / 91 | 100 ms / 21 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 74 (74–75) | 678 (675–680) | 3 / 20 / 92 | 186 ms / 21 ms | 26 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 53 (51–53) | 684 (682–687) | 3 / 20 / 88 | 262 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.09 | 58.3 % | 134 (132–135) | 647 (600–652) | 3 / 22 / 78 | 101 ms / 22 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 134 (133–134) | 673 (652–679) | 3 / 20 / 93 | 101 ms / 21 ms | 26 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `559099ccde58`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 3.54, 5.96, 5.25 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 9.56 s (9.53 s–9.57 s) | 10.2 s (9.63 s–10.9 s) [1.07×] | 10.0 s (9.93 s–10.3 s) [1.05×] |
| no-op build | 42 ms (40 ms–44 ms) | 72 ms (70 ms–74 ms) [1.71×] | 70 ms (67 ms–71 ms) [1.67×] |
| incremental build | 1.89 s (1.84 s–1.89 s) | 2.05 s (2.05 s–2.06 s) [1.09×] | 2.04 s (2.03 s–2.04 s) [1.08×] |
| unit tests | 5.80 s (5.75 s–5.80 s) | 6.24 s (6.21 s–6.36 s) [1.08×] | 6.20 s (6.17 s–6.76 s) [1.07×] |
| launch ×100 | 149 ms (148 ms–152 ms) | 172 ms (170 ms–173 ms) [1.16×] | 173 ms (172 ms–174 ms) [1.16×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 606 MiB for 416 MiB logical | 166 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 18.3 s (18.3 s–18.4 s) | 18.7 s (18.6 s–19.1 s) [1.02×] | 19.3 s (19.2 s–19.8 s) [1.05×] |
| no-op build ×2 in parallel | 2.01 s (1.96 s–2.04 s) | 2.17 s (2.16 s–2.18 s) [1.08×] | 2.24 s (2.23 s–2.29 s) [1.11×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 436 MiB for 406 MiB logical | 120 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 6.60 s (6.55 s–6.62 s) | 8.80 s (8.78 s–9.71 s) [1.33×] | 8.88 s (8.82 s–11.0 s) [1.35×] |
| tsc type check | 2.06 s (2.04 s–2.06 s) | 2.12 s (2.05 s–2.17 s) [1.03×] | 2.06 s (2.04 s–2.06 s) [1.00×] |
| vite build | 1.03 s (1.03 s–1.04 s) | 1.10 s (1.07 s–1.13 s) [1.07×] | 1.09 s (1.07 s–1.11 s) [1.05×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 542 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 9.70 s (9.66 s–9.77 s) | 13.1 s (12.9 s–13.1 s) [1.35×] | 13.6 s (13.1 s–13.8 s) [1.40×] |
| import ×10 | 3.40 s (3.32 s–3.42 s) | 4.22 s (4.21 s–4.23 s) [1.24×] | 4.23 s (4.19 s–4.36 s) [1.25×] |
| compute | 380 ms (368 ms–382 ms) | 444 ms (442 ms–459 ms) [1.17×] | 462 ms (449 ms–478 ms) [1.21×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 263 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 13.3 s (13.3 s–13.3 s) | 13.3 s (13.2 s–13.4 s) [1.00×] | 13.3 s (13.3 s–13.3 s) [1.00×] |
| no-op build | 121 ms (120 ms–121 ms) | 128 ms (128 ms–130 ms) [1.06×] | 129 ms (128 ms–129 ms) [1.07×] |
| incremental build | 2.35 s (2.34 s–2.36 s) | 2.35 s (2.35 s–2.36 s) [1.00×] | 2.37 s (2.36 s–2.37 s) [1.01×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.4 MiB for 2.5 MiB logical | 1.9 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 66.2 s (66.0 s–66.3 s) | 70.8 s (70.4 s–71.3 s) [1.07×] | 68.0 s (67.4 s–70.4 s) [1.03×] |
| no-op build | 218 ms (211 ms–222 ms) | 357 ms (352 ms–359 ms) [1.64×] | 339 ms (339 ms–346 ms) [1.55×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 200 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 5.97 s (5.76 s–6.09 s) | 5.93 s (5.87 s–23.0 s) [0.99×] | 5.94 s (5.63 s–6.02 s) [1.00×] |
| no-op build | 5.20 s (5.07 s–5.55 s) | 5.26 s (5.16 s–5.52 s) [1.01×] | 5.11 s (5.02 s–5.27 s) [0.98×] |
| tests | 6.66 s (6.63 s–6.82 s) | 6.97 s (6.75 s–9.15 s) [1.05×] | 6.84 s (6.83 s–7.08 s) [1.03×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `559099ccde58`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 1.26, 2.65, 3.96 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 37268 (36486–37430) | 4401 (4333–4454) | 3765 (3681–3841) |
| Stat 5 000 files | files/s | 421165 (413989–421354) | 36731 (35535–41348) | 43073 (36853–43423) |
| Read 5 000 small files, cold | files/s | 127457 (127038–128644) | 7878 (7482–8139) | 7366 (7020–7672) |
| Read 5 000 small files, 8 threads, cold | files/s | 365031 (364029–379609) | 16114 (15840–16150) | 13776 (13616–13862) |
| Delete 5 000 files | files/s | 60048 (59442–60705) | 9554 (8753–10087) | 9404 (9395–10098) |
| Sequential write, 256 MiB + fsync | MiB/s | 583 (537–590) | 501 (481–510) | 168 (167–168) |
| Sequential read, cold | MiB/s | 402 (401–404) | 1105 (1012–1133) | 616 (610–630) |
| Sequential read, warm | MiB/s | 15019 (14853–15623) | 8540 (8459–9635) | 8421 (7830–9082) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 138 / 256 / 464 | 88 / 151 / 179 | 178 / 259 / 332 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 129 / 242 / 444 | 89 / 154 / 176 | 172 / 247 / 276 |
| Launch an executable | µs p50 / p95 / p99 | 502 / 578 / 656 | 562 / 629 / 694 | 552 / 619 / 687 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
