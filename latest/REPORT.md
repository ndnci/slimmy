# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.4.0 (commit `b40bfdecb1c7`) |
| Date | 2026-12-11 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V45 96-Core Processor (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 1.18, 3.21, 3.57 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.3 MiB | 1.00 | 0.2 % | 202 (194–214) | 4252 (4232–4353) | 2 / 25 / 28 | 297 ms / 98 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 288 (284–290) | 1880 (1873–1928) | 2 / 64 / 79 | 810 ms / 221 ms | 110 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 319 (316–320) | 1320 (1281–1334) | 2 / 93 / 118 | 888 ms / 315 ms | 111 MiB | 1.01× |
| zstd 3 | 128 KiB | 111 MiB | 1.3 MiB | 3.73 | 73.3 % | 286 (285–288) | 1293 (1279–1312) | 2 / 95 / 122 | 1.06 s / 322 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.4 MiB | 3.99 | 75.1 % | 121 (120–121) | 1269 (1232–1283) | 2 / 95 / 128 | 3.06 s / 328 ms | 112 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 1.8 MiB | 4.06 | 75.5 % | 80 (80–80) | 1325 (1294–1326) | 2 / 92 / 123 | 4.86 s / 314 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 272 (268–276) | 1196 (1171–1198) | 2 / 58 / 71 | 1.13 s / 348 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 268 (267–271) | 1230 (1136–1255) | 2 / 173 / 244 | 1.17 s / 338 ms | 111 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 330 (317–346) | 4549 (4193–4586) | 2 / 24 / 26 | 262 ms / 89 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 452 (451–453) | 1915 (1634–1968) | 2 / 61 / 75 | 545 ms / 212 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 483 (479–496) | 1356 (1323–1363) | 2 / 93 / 117 | 592 ms / 299 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 434 (396–437) | 1294 (1290–1300) | 2 / 98 / 122 | 688 ms / 314 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.3 MiB | 6.53 | 84.8 % | 187 (187–196) | 1269 (1244–1314) | 2 / 99 / 130 | 1.87 s / 320 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.4 MiB | 6.63 | 85.0 % | 125 (124–126) | 1343 (1331–1357) | 2 / 95 / 125 | 2.93 s / 302 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 425 (388–428) | 1228 (1192–1229) | 2 / 58 / 70 | 716 ms / 331 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 381 (377–411) | 1268 (1202–1291) | 2 / 176 / 243 | 752 ms / 320 ms | 112 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 14.5 MiB | 0.99 | 5.0 % | 166 (164–176) | 2974 (2958–3001) | 5 / 13 / 27 | 685 ms / 168 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 14.5 MiB | 2.15 | 56.3 % | 222 (215–223) | 1654 (1632–1694) | 6 / 23 / 64 | 1.31 s / 302 ms | 128 MiB | 1.04× |
| zstd 1 | 128 KiB | 173 MiB | 14.5 MiB | 2.89 | 67.5 % | 233 (224–235) | 1108 (1069–1108) | 7 / 31 / 86 | 1.49 s / 452 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.4 MiB | 3.03 | 69.0 % | 211 (206–214) | 1087 (1068–1116) | 7 / 31 / 85 | 1.77 s / 460 ms | 132 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.0 MiB | 3.22 | 70.8 % | 100 (99–100) | 1081 (1080–1090) | 7 / 32 / 85 | 4.43 s / 463 ms | 131 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 15.6 MiB | 3.26 | 71.2 % | 68 (67–68) | 1111 (1107–1123) | 7 / 31 / 83 | 6.83 s / 450 ms | 131 MiB | 1.06× |
| zstd 3 | 64 KiB | 170 MiB | 15.7 MiB | 2.95 | 68.2 % | 203 (195–204) | 1029 (1022–1038) | 7 / 31 / 51 | 1.81 s / 486 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 200 (195–205) | 1084 (1069–1097) | 7 / 31 / 162 | 1.89 s / 461 ms | 137 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 172 (170–172) | 2177 (2163–2191) | 6 / 17 / 29 | 326 ms / 68 ms | 108 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 188 (187–190) | 1270 (1248–1275) | 7 / 36 / 63 | 537 ms / 117 ms | 110 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.0 MiB | 2.67 | 66.6 % | 173 (172–185) | 911 (897–912) | 9 / 50 / 101 | 593 ms / 164 ms | 110 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.0 MiB | 2.81 | 68.2 % | 169 (168–171) | 886 (886–898) | 10 / 51 / 104 | 687 ms / 168 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.0 MiB | 2.99 | 70.1 % | 88 (87–90) | 898 (886–899) | 9 / 51 / 104 | 1.52 s / 166 ms | 110 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.1 MiB | 3.02 | 70.4 % | 60 (60–60) | 924 (920–928) | 9 / 48 / 95 | 2.32 s / 161 ms | 111 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 169 (169–171) | 909 (864–910) | 9 / 44 / 57 | 681 ms / 164 ms | 109 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 7.0 MiB | 2.88 | 69.0 % | 168 (166–168) | 905 (888–927) | 9 / 49 / 153 | 700 ms / 165 ms | 114 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 161 (155–164) | 2123 (2117–2138) | 2 / 9 / 21 | 39 ms / 7 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 173 (172–190) | 1453 (1453–1466) | 2 / 11 / 40 | 52 ms / 10 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 58.0 % | 187 (186–191) | 1093 (1073–1102) | 2 / 15 / 57 | 58 ms / 13 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 165 (164–168) | 1088 (1079–1094) | 2 / 15 / 57 | 64 ms / 13 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 103 (103–104) | 1105 (1085–1111) | 2 / 14 / 57 | 118 ms / 13 ms | 27 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 76 (72–76) | 1109 (1090–1109) | 2 / 14 / 57 | 171 ms / 13 ms | 26 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.08 | 58.2 % | 166 (166–169) | 1038 (1014–1044) | 2 / 16 / 47 | 66 ms / 14 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 160 (158–165) | 1105 (1029–1105) | 2 / 14 / 52 | 66 ms / 13 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.4.0 (commit `b40bfdecb1c7`) |
| Date | 2026-12-11 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V45 96-Core Processor (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 3.54, 5.76, 4.30 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 7.04 s (6.91 s–7.07 s) | 7.54 s (7.36 s–9.34 s) [1.07×] | 7.28 s (7.25 s–7.66 s) [1.04×] |
| no-op build | 32 ms (31 ms–32 ms) | 52 ms (49 ms–54 ms) [1.64×] | 52 ms (52 ms–53 ms) [1.64×] |
| incremental build | 1.36 s (1.36 s–1.41 s) | 1.56 s (1.49 s–1.56 s) [1.14×] | 1.52 s (1.49 s–1.53 s) [1.11×] |
| unit tests | 4.02 s (3.98 s–4.04 s) | 4.34 s (4.21 s–5.69 s) [1.08×] | 4.42 s (4.28 s–4.72 s) [1.10×] |
| launch ×100 | 120 ms (118 ms–122 ms) | 136 ms (136 ms–137 ms) [1.13×] | 141 ms (136 ms–145 ms) [1.17×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 602 MiB for 416 MiB logical | 162 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 13.0 s (12.7 s–13.8 s) | 13.8 s (13.6 s–15.1 s) [1.06×] | 13.7 s (13.6 s–14.0 s) [1.06×] |
| no-op build ×2 in parallel | 1.42 s (1.39 s–1.50 s) | 1.60 s (1.60 s–1.67 s) [1.12×] | 1.54 s (1.51 s–1.60 s) [1.08×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 431 MiB for 406 MiB logical | 117 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 3.96 s (3.91 s–3.98 s) | 5.47 s (5.32 s–8.85 s) [1.38×] | 5.45 s (5.41 s–7.36 s) [1.38×] |
| tsc type check | 1.24 s (1.23 s–1.31 s) | 1.31 s (1.26 s–1.34 s) [1.06×] | 1.27 s (1.26 s–1.33 s) [1.03×] |
| vite build | 676 ms (661 ms–714 ms) | 736 ms (682 ms–747 ms) [1.09×] | 721 ms (684 ms–734 ms) [1.07×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 542 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 6.25 s (6.09 s–6.27 s) | 8.49 s (8.25 s–9.23 s) [1.36×] | 8.42 s (8.20 s–8.72 s) [1.35×] |
| import ×10 | 2.35 s (2.31 s–2.38 s) | 2.76 s (2.76 s–2.79 s) [1.18×] | 2.75 s (2.74 s–2.80 s) [1.17×] |
| compute | 254 ms (254 ms–270 ms) | 301 ms (301 ms–304 ms) [1.18×] | 303 ms (299 ms–309 ms) [1.19×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 264 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 7.91 s (7.85 s–7.91 s) | 7.96 s (7.92 s–7.96 s) [1.01×] | 7.95 s (7.89 s–8.06 s) [1.01×] |
| no-op build | 86 ms (84 ms–90 ms) | 92 ms (89 ms–93 ms) [1.07×] | 90 ms (86 ms–96 ms) [1.05×] |
| incremental build | 1.56 s (1.52 s–1.57 s) | 1.56 s (1.54 s–1.57 s) [1.00×] | 1.60 s (1.59 s–1.60 s) [1.02×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.2 MiB for 2.5 MiB logical | 1.7 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 45.7 s (45.3 s–46.3 s) | 47.5 s (46.2 s–53.2 s) [1.04×] | 47.6 s (46.8 s–48.6 s) [1.04×] |
| no-op build | 156 ms (152 ms–161 ms) | 225 ms (222 ms–238 ms) [1.44×] | 224 ms (223 ms–229 ms) [1.43×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 200 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 4.23 s (3.94 s–4.24 s) | 4.18 s (4.18 s–17.0 s) [0.99×] | 4.09 s (4.05 s–4.48 s) [0.97×] |
| no-op build | 3.74 s (3.57 s–3.79 s) | 3.67 s (3.62 s–3.71 s) [0.98×] | 3.59 s (3.42 s–3.63 s) [0.96×] |
| tests | 4.78 s (4.52 s–5.00 s) | 4.89 s (4.82 s–6.29 s) [1.02×] | 4.68 s (4.65 s–5.04 s) [0.98×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.4.0 (commit `b40bfdecb1c7`) |
| Date | 2026-12-11 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1020-azure |
| CPU | AMD EPYC 9V45 96-Core Processor (4 threads, x86_64) |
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
| Load average at the end (1, 5, 15 min) | 1.23, 2.96, 3.47 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 47134 (46161–47267) | 6939 (6536–7538) | 6365 (6348–6665) |
| Stat 5 000 files | files/s | 498439 (479481–503675) | 57128 (52534–57784) | 54205 (52841–54898) |
| Read 5 000 small files, cold | files/s | 153943 (149765–155386) | 12301 (11733–12888) | 11901 (11893–12238) |
| Read 5 000 small files, 8 threads, cold | files/s | 360757 (346182–462917) | 27183 (26674–27976) | 25527 (25167–25864) |
| Delete 5 000 files | files/s | 69927 (68905–71683) | 15993 (15231–16270) | 16958 (16446–16972) |
| Sequential write, 256 MiB + fsync | MiB/s | 220 (203–221) | 184 (162–185) | 211 (201–213) |
| Sequential read, cold | MiB/s | 553 (543–554) | 2127 (2008–2252) | 1144 (1051–1186) |
| Sequential read, warm | MiB/s | 28118 (27065–28595) | 10276 (9985–15011) | 10268 (9692–10569) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 128 / 157 / 186 | 42 / 87 / 99 | 94 / 138 / 173 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 1 / 2 | 1 / 1 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 124 / 147 / 161 | 42 / 85 / 93 | 94 / 141 / 153 |
| Launch an executable | µs p50 / p95 / p99 | 354 / 435 / 537 | 389 / 452 / 568 | 374 / 432 / 503 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
