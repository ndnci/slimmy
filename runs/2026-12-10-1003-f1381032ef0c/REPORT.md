# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `f1381032ef0c`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk |  (ssd) |
| Filesystem |  (``) |
| FUSE | fusermount3 version: 3.14.0 |
| Repetitions | 3 |
| cargo | cargo 1.100.1 (3acc79c0c 2026-11-05) |
| composer | Composer version 2.11.3 2026-11-24 10:14:18 |
| gcc | gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 |
| git | git version 2.56.1 |
| go | go version go1.26.11 linux/amd64 |
| gradle | ------------------------------------------------------------ |
| java | openjdk 17.0.21.1 2026-11-17 |
| make | GNU Make 4.3 |
| node | v22.23.5 |
| npm | 10.9.9 |
| php | PHP 8.3.6 (cli) (built: Nov 18 2026 23:42:07) (NTS) |
| pnpm | 12.28.0 |
| python3 | Python 3.12.3 |
| rustc | rustc 1.100.1 (20ddd0171 2026-11-25) |
| zstd (library) | 1.6.0 |
| Load average at the end (1, 5, 15 min) | 1.06, 3.52, 3.82 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.1 MiB | 1.00 | 0.2 % | 244 (243–799) | 2260 (2254–2264) | 2 / 48 / 59 | 465 ms / 184 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 390 (387–391) | 1349 (1344–1352) | 2 / 88 / 105 | 1.05 s / 308 ms | 110 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 376 (376–378) | 970 (966–974) | 2 / 126 / 159 | 1.10 s / 429 ms | 111 MiB | 1.01× |
| zstd 3 | 128 KiB | 111 MiB | 1.3 MiB | 3.73 | 73.3 % | 322 (320–323) | 959 (953–961) | 2 / 126 / 167 | 1.29 s / 434 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.6 MiB | 3.99 | 75.1 % | 115 (115–115) | 943 (937–945) | 2 / 127 / 174 | 3.61 s / 441 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 1.9 MiB | 4.06 | 75.5 % | 71 (70–71) | 975 (965–977) | 2 / 123 / 167 | 5.88 s / 427 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 312 (312–313) | 903 (892–904) | 2 / 76 / 94 | 1.33 s / 461 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 1.0 MiB | 3.86 | 74.3 % | 296 (296–297) | 925 (916–932) | 2 / 228 / 327 | 1.40 s / 450 ms | 112 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 1063 (445–1106) | 2344 (2322–2351) | 2 / 47 / 52 | 362 ms / 173 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 574 (573–577) | 1338 (1337–1344) | 2 / 87 / 105 | 703 ms / 303 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 549 (547–550) | 970 (970–972) | 2 / 127 / 159 | 736 ms / 418 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 476 (474–477) | 963 (962–964) | 2 / 129 / 166 | 849 ms / 422 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.5 MiB | 6.53 | 84.8 % | 182 (182–183) | 943 (938–946) | 2 / 133 / 176 | 2.22 s / 430 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.5 MiB | 6.63 | 85.0 % | 113 (113–113) | 989 (981–990) | 2 / 126 / 170 | 3.58 s / 410 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 466 (463–466) | 911 (908–913) | 2 / 77 / 96 | 867 ms / 445 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 439 (438–440) | 923 (921–929) | 2 / 230 / 331 | 921 ms / 440 ms | 111 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 13.8 MiB | 0.99 | 5.0 % | 248 (248–410) | 1928 (1913–1936) | 5 / 18 / 51 | 819 ms / 259 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 13.8 MiB | 2.15 | 56.3 % | 316 (315–317) | 1206 (1190–1209) | 5 / 27 / 90 | 1.57 s / 415 ms | 128 MiB | 1.03× |
| zstd 1 | 128 KiB | 173 MiB | 13.8 MiB | 2.89 | 67.5 % | 292 (291–293) | 849 (845–849) | 7 / 37 / 115 | 1.70 s / 589 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.1 MiB | 3.03 | 69.0 % | 247 (247–248) | 839 (836–839) | 7 / 37 / 111 | 2.01 s / 596 ms | 132 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.0 MiB | 3.22 | 70.8 % | 99 (99–99) | 833 (829–833) | 8 / 38 / 115 | 5.06 s / 601 ms | 131 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 15.9 MiB | 3.26 | 71.2 % | 62 (62–62) | 848 (845–849) | 7 / 37 / 110 | 8.09 s / 590 ms | 130 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.4 MiB | 2.95 | 68.2 % | 241 (240–242) | 792 (788–794) | 7 / 36 / 69 | 2.06 s / 631 ms | 125 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 230 (230–230) | 821 (817–822) | 7 / 37 / 212 | 2.17 s / 609 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 444 (431–447) | 1599 (1597–1624) | 6 / 27 / 57 | 326 ms / 93 ms | 110 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.0 MiB | 2.06 | 56.7 % | 254 (253–255) | 1042 (1040–1046) | 7 / 47 / 92 | 582 ms / 143 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.0 MiB | 2.67 | 66.6 % | 232 (232–234) | 725 (725–728) | 10 / 63 / 136 | 636 ms / 206 ms | 111 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 200 (199–201) | 725 (721–726) | 10 / 61 / 134 | 739 ms / 206 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.0 MiB | 2.99 | 70.1 % | 87 (87–87) | 725 (723–729) | 9 / 62 / 129 | 1.71 s / 205 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 55 (55–55) | 740 (738–742) | 9 / 61 / 129 | 2.71 s / 201 ms | 111 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 198 (197–198) | 702 (695–702) | 10 / 58 / 79 | 750 ms / 212 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 7.0 MiB | 2.88 | 69.0 % | 192 (191–193) | 708 (704–711) | 10 / 62 / 196 | 770 ms / 211 ms | 114 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 361 (352–364) | 1691 (1690–1727) | 2 / 8 / 35 | 37 ms / 8 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 251 (251–252) | 1228 (1207–1229) | 2 / 11 / 52 | 53 ms / 12 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 58.0 % | 227 (225–227) | 895 (894–900) | 2 / 15 / 71 | 60 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 205 (204–205) | 896 (895–898) | 2 / 15 / 69 | 67 ms / 16 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 106 (106–106) | 894 (887–901) | 2 / 15 / 71 | 131 ms / 16 ms | 27 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 71 (71–71) | 906 (905–908) | 2 / 15 / 69 | 196 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.08 | 58.2 % | 201 (198–203) | 862 (860–863) | 2 / 18 / 59 | 68 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 200 (199–200) | 892 (885–894) | 2 / 15 / 68 | 69 ms / 16 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `f1381032ef0c`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk |  (ssd) |
| Filesystem |  (``) |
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
| Load average at the end (1, 5, 15 min) | 3.97, 6.44, 4.62 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 6.90 s (6.86 s–7.03 s) | 7.12 s (7.04 s–8.99 s) [1.03×] | 7.12 s (7.09 s–7.58 s) [1.03×] |
| no-op build | 29 ms (29 ms–29 ms) | 44 ms (40 ms–51 ms) [1.54×] | 47 ms (40 ms–50 ms) [1.64×] |
| incremental build | 1.42 s (1.42 s–1.42 s) | 1.50 s (1.48 s–1.53 s) [1.05×] | 1.50 s (1.46 s–1.52 s) [1.05×] |
| unit tests | 3.99 s (3.98 s–4.03 s) | 4.18 s (4.18 s–4.47 s) [1.05×] | 4.24 s (4.21 s–4.66 s) [1.06×] |
| launch ×100 | 95 ms (95 ms–97 ms) | 103 ms (102 ms–106 ms) [1.09×] | 104 ms (103 ms–106 ms) [1.10×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 606 MiB for 416 MiB logical | 163 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 12.4 s (12.3 s–12.6 s) | 12.9 s (12.9 s–13.1 s) [1.04×] | 13.0 s (12.8 s–13.4 s) [1.04×] |
| no-op build ×2 in parallel | 1.43 s (1.40 s–1.44 s) | 1.54 s (1.54 s–1.55 s) [1.08×] | 1.55 s (1.54 s–1.56 s) [1.09×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 441 MiB for 406 MiB logical | 116 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 4.03 s (4.03 s–4.10 s) | 5.46 s (5.45 s–6.92 s) [1.36×] | 5.49 s (5.41 s–7.03 s) [1.36×] |
| tsc type check | 1.28 s (1.26 s–1.29 s) | 1.37 s (1.34 s–1.41 s) [1.07×] | 1.31 s (1.30 s–1.34 s) [1.03×] |
| vite build | 693 ms (671 ms–713 ms) | 724 ms (724 ms–753 ms) [1.04×] | 720 ms (710 ms–743 ms) [1.04×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 6.67 s (6.64 s–6.73 s) | 9.01 s (8.75 s–9.14 s) [1.35×] | 9.01 s (8.54 s–9.14 s) [1.35×] |
| import ×10 | 2.35 s (2.30 s–2.36 s) | 2.80 s (2.79 s–2.81 s) [1.19×] | 2.81 s (2.80 s–2.82 s) [1.20×] |
| compute | 262 ms (261 ms–267 ms) | 312 ms (312 ms–325 ms) [1.19×] | 325 ms (314 ms–328 ms) [1.24×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 263 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 8.92 s (8.86 s–8.93 s) | 8.91 s (8.89 s–9.01 s) [1.00×] | 8.91 s (8.91 s–8.93 s) [1.00×] |
| no-op build | 78 ms (76 ms–79 ms) | 79 ms (78 ms–83 ms) [1.01×] | 81 ms (81 ms–84 ms) [1.04×] |
| incremental build | 1.67 s (1.66 s–1.68 s) | 1.70 s (1.68 s–1.71 s) [1.01×] | 1.68 s (1.67 s–1.69 s) [1.00×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.2 MiB for 2.5 MiB logical | 1.7 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 44.4 s (44.0 s–44.6 s) | 44.8 s (44.7 s–48.5 s) [1.01×] | 45.3 s (45.0 s–45.6 s) [1.02×] |
| no-op build | 145 ms (143 ms–145 ms) | 183 ms (182 ms–185 ms) [1.27×] | 188 ms (175 ms–196 ms) [1.29×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 200 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 4.22 s (4.04 s–4.29 s) | 4.30 s (4.18 s–19.5 s) [1.02×] | 4.42 s (4.02 s–4.48 s) [1.05×] |
| no-op build | 3.87 s (3.64 s–4.06 s) | 3.82 s (3.60 s–3.91 s) [0.99×] | 3.77 s (3.51 s–3.83 s) [0.97×] |
| tests | 4.90 s (4.65 s–5.07 s) | 5.13 s (4.88 s–6.17 s) [1.05×] | 5.05 s (4.92 s–5.10 s) [1.03×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.1.0 (commit `f1381032ef0c`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk |  (ssd) |
| Filesystem |  (``) |
| FUSE | fusermount3 version: 3.14.0 |
| Repetitions | 3 |
| cargo | cargo 1.100.1 (3acc79c0c 2026-11-05) |
| composer | Composer version 2.11.3 2026-11-24 10:14:18 |
| gcc | gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 |
| git | git version 2.56.1 |
| go | go version go1.26.11 linux/amd64 |
| gradle | ------------------------------------------------------------ |
| java | openjdk 17.0.21.1 2026-11-17 |
| make | GNU Make 4.3 |
| node | v22.23.5 |
| npm | 10.9.9 |
| php | PHP 8.3.6 (cli) (built: Nov 18 2026 23:42:07) (NTS) |
| pnpm | 12.28.0 |
| python3 | Python 3.12.3 |
| rustc | rustc 1.100.1 (20ddd0171 2026-11-25) |
| zstd (library) | 1.6.0 |
| Load average at the end (1, 5, 15 min) | 1.12, 3.29, 3.74 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 103499 (102482–103547) | 10395 (8818–11580) | 7898 (5794–10812) |
| Stat 5 000 files | files/s | 899403 (896756–902496) | 158576 (141841–161064) | 153261 (141644–161974) |
| Read 5 000 small files, cold | files/s | 294244 (291006–303947) | 22226 (15667–23295) | 17719 (14412–20318) |
| Read 5 000 small files, 8 threads, cold | files/s | 719111 (577845–722635) | 41614 (41503–42503) | 33671 (33548–33765) |
| Delete 5 000 files | files/s | 167376 (166582–169973) | 16906 (16601–22666) | 15576 (14983–24025) |
| Sequential write, 256 MiB + fsync | MiB/s | 1700 (1190–1865) | 651 (606–660) | 226 (225–228) |
| Sequential read, cold | MiB/s | 1742 (1674–1765) | 1289 (1229–1375) | 755 (749–801) |
| Sequential read, warm | MiB/s | 9894 (9839–9922) | 7265 (6657–7501) | 6919 (6623–6935) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 101 / 138 / 224 | 82 / 131 / 287 | 132 / 188 / 260 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 82 / 121 / 244 | 74 / 116 / 232 | 127 / 186 / 317 |
| Launch an executable | µs p50 / p95 / p99 | 298 / 383 / 537 | 333 / 403 / 587 | 334 / 400 / 586 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
