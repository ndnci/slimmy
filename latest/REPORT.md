# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.6.1 (commit `02962a8fde7b`) |
| Date | 2026-12-16 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V74 80-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | MSFT NVMe Accelerator v1.0 (ssd) |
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
| Load average at the end (1, 5, 15 min) | 1.11, 3.17, 3.81 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.5 MiB | 1.00 | 0.2 % | 205 (182–207) | 2647 (2604–2669) | 2 / 42 / 46 | 349 ms / 157 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 268 (258–269) | 1438 (1432–1440) | 2 / 84 / 97 | 957 ms / 289 ms | 110 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 276 (275–276) | 1026 (985–1026) | 2 / 118 / 147 | 1.09 s / 405 ms | 111 MiB | 1.01× |
| zstd 3 | 128 KiB | 112 MiB | 1.3 MiB | 3.73 | 73.3 % | 242 (241–242) | 994 (955–995) | 2 / 121 / 154 | 1.32 s / 419 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.6 MiB | 3.99 | 75.1 % | 99 (98–99) | 983 (981–986) | 2 / 121 / 165 | 3.84 s / 423 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 1.9 MiB | 4.06 | 75.5 % | 66 (66–66) | 1035 (1019–1038) | 2 / 117 / 158 | 5.98 s / 402 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 234 (234–235) | 935 (934–935) | 2 / 73 / 90 | 1.36 s / 445 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 226 (226–227) | 974 (973–974) | 2 / 221 / 304 | 1.45 s / 427 ms | 112 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 312 (310–330) | 2586 (2580–2587) | 2 / 41 / 45 | 310 ms / 157 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 399 (399–399) | 1414 (1410–1447) | 2 / 83 / 96 | 661 ms / 287 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 414 (413–414) | 1023 (1023–1025) | 2 / 121 / 148 | 740 ms / 397 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 368 (367–369) | 1011 (1009–1012) | 2 / 124 / 155 | 869 ms / 402 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.5 MiB | 6.53 | 84.8 % | 157 (157–157) | 1012 (1012–1013) | 2 / 124 / 164 | 2.35 s / 401 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.5 MiB | 6.63 | 85.0 % | 105 (104–105) | 1050 (1048–1051) | 2 / 121 / 158 | 3.63 s / 387 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 362 (358–363) | 951 (948–952) | 2 / 74 / 90 | 894 ms / 427 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 342 (339–344) | 985 (981–986) | 2 / 224 / 307 | 948 ms / 412 ms | 112 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 14.5 MiB | 0.99 | 5.0 % | 160 (155–167) | 2038 (2037–2067) | 6 / 17 / 44 | 775 ms / 245 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 14.4 MiB | 2.15 | 56.3 % | 208 (187–209) | 1264 (1258–1271) | 7 / 27 / 84 | 1.56 s / 396 ms | 129 MiB | 1.04× |
| zstd 1 | 128 KiB | 173 MiB | 14.4 MiB | 2.89 | 67.5 % | 201 (201–205) | 877 (877–878) | 8 / 38 / 112 | 1.80 s / 570 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.5 MiB | 3.03 | 69.0 % | 179 (178–180) | 866 (865–868) | 8 / 38 / 112 | 2.14 s / 578 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.0 MiB | 3.21 | 70.8 % | 82 (82–82) | 858 (854–861) | 8 / 38 / 109 | 5.49 s / 583 ms | 132 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 15.9 MiB | 3.25 | 71.2 % | 56 (56–56) | 875 (871–881) | 8 / 38 / 107 | 8.32 s / 572 ms | 131 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.7 MiB | 2.95 | 68.2 % | 174 (174–174) | 819 (818–820) | 8 / 38 / 66 | 2.20 s / 611 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 170 (170–170) | 855 (845–856) | 8 / 38 / 210 | 2.32 s / 585 ms | 137 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 153 (150–155) | 1618 (1603–1620) | 7 / 23 / 45 | 374 ms / 92 ms | 109 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 169 (168–169) | 1042 (1034–1044) | 8 / 45 / 84 | 629 ms / 143 ms | 110 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.1 MiB | 2.67 | 66.6 % | 160 (158–161) | 735 (731–738) | 11 / 61 / 127 | 714 ms / 203 ms | 110 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 143 (141–144) | 733 (727–734) | 11 / 61 / 129 | 826 ms / 203 ms | 111 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.0 MiB | 2.98 | 70.1 % | 71 (71–72) | 726 (720–730) | 10 / 62 / 126 | 1.87 s / 205 ms | 112 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 49 (49–50) | 742 (738–746) | 10 / 60 / 127 | 2.79 s / 201 ms | 111 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 138 (137–141) | 698 (697–702) | 11 / 59 / 76 | 847 ms / 213 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 7.0 MiB | 2.88 | 69.0 % | 138 (136–139) | 714 (710–716) | 11 / 61 / 196 | 866 ms / 209 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 153 (151–154) | 1610 (1607–1621) | 2 / 9 / 27 | 44 ms / 9 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 155 (140–161) | 1165 (1160–1166) | 2 / 12 / 51 | 61 ms / 12 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 57.9 % | 152 (147–152) | 880 (878–881) | 2 / 16 / 69 | 70 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 144 (141–144) | 874 (873–877) | 2 / 16 / 71 | 77 ms / 16 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 85 (84–85) | 878 (877–880) | 2 / 16 / 72 | 145 ms / 16 ms | 27 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 63 (63–63) | 894 (894–894) | 2 / 16 / 68 | 204 ms / 16 ms | 27 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.08 | 58.2 % | 143 (142–145) | 838 (835–840) | 2 / 18 / 61 | 77 ms / 17 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 145 (140–146) | 876 (874–879) | 2 / 16 / 70 | 78 ms / 16 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.6.1 (commit `02962a8fde7b`) |
| Date | 2026-12-16 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V74 80-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | MSFT NVMe Accelerator v1.0 (ssd) |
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
| Load average at the end (1, 5, 15 min) | 4.43, 6.47, 4.79 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 7.16 s (7.07 s–7.18 s) | 7.40 s (7.35 s–9.34 s) [1.03×] | 7.47 s (7.38 s–7.97 s) [1.04×] |
| no-op build | 33 ms (33 ms–33 ms) | 47 ms (45 ms–48 ms) [1.42×] | 47 ms (45 ms–48 ms) [1.43×] |
| incremental build | 1.42 s (1.41 s–1.43 s) | 1.52 s (1.51 s–1.53 s) [1.07×] | 1.52 s (1.51 s–1.55 s) [1.07×] |
| unit tests | 4.45 s (4.43 s–4.52 s) | 4.73 s (4.73 s–6.56 s) [1.06×] | 4.79 s (4.73 s–5.40 s) [1.08×] |
| launch ×100 | 121 ms (121 ms–121 ms) | 140 ms (139 ms–142 ms) [1.15×] | 140 ms (138 ms–141 ms) [1.15×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 605 MiB for 416 MiB logical | 163 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 13.2 s (13.2 s–13.2 s) | 13.8 s (13.8 s–15.1 s) [1.04×] | 13.9 s (13.8 s–14.4 s) [1.05×] |
| no-op build ×2 in parallel | 1.44 s (1.44 s–1.45 s) | 1.59 s (1.58 s–1.71 s) [1.10×] | 1.59 s (1.58 s–1.68 s) [1.10×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 433 MiB for 406 MiB logical | 117 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 4.71 s (4.69 s–4.73 s) | 6.24 s (6.22 s–9.43 s) [1.32×] | 6.24 s (6.22 s–8.36 s) [1.32×] |
| tsc type check | 1.43 s (1.42 s–1.44 s) | 1.46 s (1.46 s–1.51 s) [1.02×] | 1.45 s (1.45 s–1.46 s) [1.01×] |
| vite build | 754 ms (751 ms–767 ms) | 789 ms (768 ms–822 ms) [1.05×] | 765 ms (764 ms–787 ms) [1.01×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 7.32 s (7.31 s–7.35 s) | 9.64 s (9.58 s–10.3 s) [1.32×] | 9.75 s (9.60 s–10.1 s) [1.33×] |
| import ×10 | 2.46 s (2.45 s–2.46 s) | 2.98 s (2.98 s–2.99 s) [1.21×] | 2.96 s (2.95 s–2.98 s) [1.20×] |
| compute | 277 ms (277 ms–277 ms) | 326 ms (322 ms–330 ms) [1.18×] | 325 ms (325 ms–338 ms) [1.17×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 264 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 9.45 s (9.44 s–9.47 s) | 9.51 s (9.50 s–9.52 s) [1.01×] | 9.49 s (9.47 s–9.50 s) [1.00×] |
| no-op build | 96 ms (95 ms–96 ms) | 99 ms (98 ms–99 ms) [1.03×] | 100 ms (99 ms–100 ms) [1.04×] |
| incremental build | 1.77 s (1.77 s–1.77 s) | 1.79 s (1.78 s–1.79 s) [1.01×] | 1.79 s (1.79 s–1.80 s) [1.01×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.3 MiB for 2.5 MiB logical | 1.8 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 49.0 s (48.9 s–49.1 s) | 50.1 s (50.1 s–56.8 s) [1.02×] | 50.3 s (50.2 s–50.9 s) [1.03×] |
| no-op build | 173 ms (164 ms–174 ms) | 243 ms (243 ms–245 ms) [1.41×] | 246 ms (245 ms–251 ms) [1.42×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 4.37 s (4.25 s–4.40 s) | 4.49 s (4.26 s–14.3 s) [1.03×] | 4.44 s (4.39 s–5.09 s) [1.02×] |
| no-op build | 3.98 s (3.94 s–4.00 s) | 3.96 s (3.81 s–4.08 s) [0.99×] | 3.91 s (3.75 s–3.95 s) [0.98×] |
| tests | 4.99 s (4.91 s–5.03 s) | 5.18 s (4.99 s–6.85 s) [1.04×] | 5.00 s (4.96 s–5.22 s) [1.00×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.6.1 (commit `02962a8fde7b`) |
| Date | 2026-12-16 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V74 80-Core Processor (4 threads, x86_64) |
| RAM | 15.6 GiB |
| Disk | MSFT NVMe Accelerator v1.0 (ssd) |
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
| Load average at the end (1, 5, 15 min) | 1.38, 2.97, 3.71 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 47316 (47138–47347) | 6307 (5560–6416) | 5483 (5273–5591) |
| Stat 5 000 files | files/s | 489509 (486312–490872) | 54113 (51823–54252) | 53349 (51686–54713) |
| Read 5 000 small files, cold | files/s | 136926 (136890–137479) | 11028 (10526–11545) | 9827 (9707–10484) |
| Read 5 000 small files, 8 threads, cold | files/s | 416279 (414528–455330) | 23270 (22771–23496) | 19801 (19777–19958) |
| Delete 5 000 files | files/s | 75137 (73972–75578) | 13909 (13637–14755) | 14365 (13920–15202) |
| Sequential write, 256 MiB + fsync | MiB/s | 218 (195–220) | 178 (165–212) | 168 (165–172) |
| Sequential read, cold | MiB/s | 504 (492–520) | 1521 (1492–1565) | 806 (763–816) |
| Sequential read, warm | MiB/s | 18351 (17587–21876) | 9099 (8368–9670) | 9440 (8303–9565) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 132 / 157 / 206 | 60 / 119 / 134 | 129 / 186 / 242 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 115 / 136 / 170 | 59 / 121 / 136 | 129 / 181 / 200 |
| Launch an executable | µs p50 / p95 / p99 | 403 / 473 / 508 | 436 / 490 / 581 | 435 / 491 / 528 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
