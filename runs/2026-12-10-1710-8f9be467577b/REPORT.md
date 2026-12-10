# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.3.0 (commit `8f9be467577b`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk | ssd |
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
| Load average at the end (1, 5, 15 min) | 1.06, 3.43, 3.63 on 4 threads |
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
| C/C++ (zstd sources and objects) | 14.1 MiB | 6.6 MiB | 12.9 MiB | 6.1 MiB |

### Rust (target/ of ripgrep)

Rust CLI — ripgrep 14.1.1 — `target` after the build benchmark

495 files, 416 MiB logical, 418 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 417 MiB | 1.1 MiB | 1.00 | 0.2 % | 245 (244–607) | 2228 (2203–2237) | 2 / 48 / 52 | 465 ms / 187 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.4 MiB | 2.49 | 60.1 % | 399 (389–401) | 1331 (1327–1341) | 2 / 89 / 103 | 1.04 s / 313 ms | 110 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 381 (381–382) | 969 (969–970) | 2 / 126 / 159 | 1.09 s / 430 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 111 MiB | 1.3 MiB | 3.73 | 73.3 % | 322 (320–323) | 954 (953–955) | 2 / 125 / 167 | 1.29 s / 436 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.6 MiB | 3.99 | 75.1 % | 115 (115–115) | 942 (932–942) | 2 / 128 / 176 | 3.61 s / 442 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 1.9 MiB | 4.06 | 75.5 % | 70 (70–71) | 969 (967–970) | 2 / 121 / 169 | 5.90 s / 429 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 310 (310–310) | 895 (893–897) | 2 / 75 / 99 | 1.34 s / 465 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 295 (293–295) | 918 (916–921) | 2 / 230 / 333 | 1.41 s / 453 ms | 111 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 1095 (462–1096) | 2229 (2211–2278) | 2 / 48 / 55 | 359 ms / 182 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 572 (570–574) | 1315 (1307–1316) | 2 / 89 / 105 | 703 ms / 309 ms | 109 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 542 (541–544) | 969 (966–970) | 2 / 128 / 161 | 743 ms / 419 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 475 (473–476) | 957 (937–968) | 2 / 130 / 167 | 850 ms / 424 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.5 MiB | 6.53 | 84.8 % | 183 (182–183) | 958 (952–964) | 2 / 131 / 174 | 2.22 s / 424 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.6 MiB | 6.63 | 85.0 % | 113 (113–113) | 987 (986–990) | 2 / 127 / 171 | 3.59 s / 411 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 458 (456–463) | 908 (907–908) | 2 / 78 / 98 | 881 ms / 447 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 433 (433–438) | 926 (926–927) | 2 / 231 / 333 | 930 ms / 438 ms | 111 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 13.8 MiB | 0.99 | 5.0 % | 249 (248–402) | 1879 (1864–1884) | 5 / 19 / 57 | 813 ms / 266 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 13.8 MiB | 2.15 | 56.3 % | 315 (313–319) | 1190 (1188–1194) | 6 / 29 / 92 | 1.57 s / 421 ms | 129 MiB | 1.03× |
| zstd 1 | 128 KiB | 173 MiB | 13.8 MiB | 2.89 | 67.5 % | 291 (291–293) | 843 (842–853) | 7 / 37 / 115 | 1.71 s / 593 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.1 MiB | 3.03 | 69.0 % | 247 (247–248) | 832 (831–838) | 7 / 38 / 115 | 2.01 s / 601 ms | 132 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.0 MiB | 3.22 | 70.8 % | 98 (98–99) | 829 (829–832) | 8 / 38 / 112 | 5.08 s / 603 ms | 130 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 15.9 MiB | 3.26 | 71.2 % | 62 (61–62) | 850 (848–854) | 8 / 37 / 109 | 8.12 s / 589 ms | 130 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.4 MiB | 2.95 | 68.2 % | 243 (242–244) | 796 (790–797) | 7 / 37 / 68 | 2.05 s / 628 ms | 125 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 231 (230–231) | 822 (822–824) | 7 / 37 / 209 | 2.16 s / 608 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 444 (443–450) | 1597 (1593–1599) | 6 / 27 / 58 | 324 ms / 93 ms | 110 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 257 (257–258) | 1042 (1027–1044) | 7 / 46 / 92 | 574 ms / 143 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.8 MiB | 7.1 MiB | 2.67 | 66.6 % | 234 (233–235) | 730 (727–732) | 10 / 61 / 133 | 632 ms / 204 ms | 109 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 201 (199–201) | 711 (710–716) | 10 / 61 / 133 | 737 ms / 209 ms | 109 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.1 MiB | 2.99 | 70.1 % | 87 (86–87) | 724 (722–728) | 9 / 63 / 132 | 1.71 s / 206 ms | 110 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 55 (55–55) | 734 (732–740) | 9 / 60 / 128 | 2.72 s / 203 ms | 110 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 197 (197–198) | 694 (690–695) | 10 / 59 / 80 | 753 ms / 215 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 6.9 MiB | 2.88 | 69.0 % | 192 (192–192) | 709 (704–710) | 10 / 63 / 202 | 773 ms / 210 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 355 (353–365) | 1706 (1666–1706) | 2 / 8 / 31 | 37 ms / 8 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 254 (253–254) | 1209 (1204–1220) | 2 / 11 / 50 | 54 ms / 12 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 57.9 % | 229 (229–229) | 899 (897–905) | 2 / 15 / 71 | 60 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 203 (203–204) | 896 (893–899) | 2 / 15 / 71 | 67 ms / 16 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 105 (105–106) | 897 (894–898) | 2 / 15 / 70 | 132 ms / 16 ms | 26 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 71 (71–71) | 899 (896–914) | 2 / 15 / 68 | 198 ms / 16 ms | 27 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.09 | 58.3 % | 202 (202–203) | 864 (864–866) | 2 / 17 / 60 | 68 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 199 (198–203) | 891 (887–900) | 2 / 15 / 70 | 68 ms / 16 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.3.0 (commit `8f9be467577b`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk | ssd |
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
| Load average at the end (1, 5, 15 min) | 3.74, 6.25, 4.38 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 6.83 s (6.74 s–6.89 s) | 7.18 s (6.92 s–8.51 s) [1.05×] | 7.14 s (6.99 s–7.35 s) [1.05×] |
| no-op build | 28 ms (28 ms–28 ms) | 46 ms (41 ms–47 ms) [1.62×] | 43 ms (41 ms–50 ms) [1.54×] |
| incremental build | 1.40 s (1.38 s–1.40 s) | 1.48 s (1.48 s–1.50 s) [1.06×] | 1.46 s (1.46 s–1.49 s) [1.05×] |
| unit tests | 3.97 s (3.93 s–4.01 s) | 4.16 s (4.12 s–4.34 s) [1.05×] | 4.17 s (4.14 s–4.53 s) [1.05×] |
| launch ×100 | 95 ms (95 ms–96 ms) | 103 ms (103 ms–104 ms) [1.09×] | 102 ms (102 ms–103 ms) [1.08×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 606 MiB for 416 MiB logical | 163 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 12.3 s (12.2 s–12.3 s) | 12.4 s (12.4 s–12.8 s) [1.02×] | 12.9 s (12.8 s–13.1 s) [1.05×] |
| no-op build ×2 in parallel | 1.39 s (1.39 s–1.42 s) | 1.49 s (1.48 s–1.50 s) [1.07×] | 1.55 s (1.55 s–1.57 s) [1.12×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 433 MiB for 406 MiB logical | 117 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 4.10 s (4.09 s–4.11 s) | 5.44 s (5.38 s–7.20 s) [1.33×] | 5.53 s (5.46 s–6.68 s) [1.35×] |
| tsc type check | 1.33 s (1.31 s–1.35 s) | 1.33 s (1.32 s–1.37 s) [1.01×] | 1.35 s (1.35 s–1.51 s) [1.01×] |
| vite build | 725 ms (710 ms–731 ms) | 730 ms (690 ms–1.01 s) [1.01×] | 737 ms (727 ms–758 ms) [1.02×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 198 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 6.74 s (6.71 s–6.75 s) | 8.87 s (8.86 s–9.13 s) [1.32×] | 8.85 s (8.55 s–9.30 s) [1.31×] |
| import ×10 | 2.38 s (2.37 s–2.38 s) | 2.84 s (2.83 s–2.87 s) [1.19×] | 2.85 s (2.79 s–2.87 s) [1.20×] |
| compute | 267 ms (264 ms–268 ms) | 301 ms (299 ms–324 ms) [1.13×] | 314 ms (309 ms–322 ms) [1.18×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 263 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 8.95 s (8.95 s–8.98 s) | 8.98 s (8.91 s–9.01 s) [1.00×] | 8.98 s (8.98 s–9.00 s) [1.00×] |
| no-op build | 79 ms (79 ms–80 ms) | 82 ms (81 ms–84 ms) [1.04×] | 84 ms (82 ms–86 ms) [1.06×] |
| incremental build | 1.69 s (1.69 s–1.70 s) | 1.70 s (1.69 s–1.70 s) [1.01×] | 1.72 s (1.71 s–1.73 s) [1.01×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.2 MiB for 2.5 MiB logical | 1.7 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 43.3 s (43.0 s–43.5 s) | 44.7 s (44.5 s–48.1 s) [1.03×] | 44.1 s (43.3 s–45.6 s) [1.02×] |
| no-op build | 143 ms (142 ms–145 ms) | 183 ms (176 ms–189 ms) [1.28×] | 181 ms (175 ms–185 ms) [1.26×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 4.24 s (3.97 s–4.36 s) | 4.25 s (4.20 s–10.1 s) [1.00×] | 4.20 s (4.03 s–4.24 s) [0.99×] |
| no-op build | 4.00 s (3.63 s–4.01 s) | 3.73 s (3.55 s–4.06 s) [0.93×] | 4.03 s (3.63 s–4.04 s) [1.01×] |
| tests | 4.95 s (4.87 s–5.13 s) | 5.05 s (4.70 s–6.33 s) [1.02×] | 4.93 s (4.88 s–5.17 s) [1.00×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.3.0 (commit `8f9be467577b`) |
| Date | 2026-12-10 |
| OS | Ubuntu 24.04.5 LTS |
| Kernel | 7.0.0-1018-aws |
| CPU | Intel(R) Xeon(R) 6975P-C (4 threads, x86_64) |
| RAM | 15.3 GiB |
| Disk | ssd |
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
| Load average at the end (1, 5, 15 min) | 0.97, 3.18, 3.54 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 103393 (102118–104182) | 11681 (9607–13001) | 7009 (6499–9099) |
| Stat 5 000 files | files/s | 920898 (905310–925614) | 152257 (142238–162172) | 140204 (137101–160697) |
| Read 5 000 small files, cold | files/s | 294120 (291182–304360) | 12722 (11298–18844) | 18504 (9410–19310) |
| Read 5 000 small files, 8 threads, cold | files/s | 728372 (636406–760747) | 41987 (41987–42216) | 33924 (33342–34006) |
| Delete 5 000 files | files/s | 164971 (159862–166288) | 20691 (15535–21035) | 18082 (16079–18458) |
| Sequential write, 256 MiB + fsync | MiB/s | 1153 (1086–1899) | 648 (608–653) | 229 (227–230) |
| Sequential read, cold | MiB/s | 1583 (1560–1590) | 1349 (1332–1366) | 843 (744–852) |
| Sequential read, warm | MiB/s | 10286 (10272–10330) | 7344 (6833–7592) | 6646 (6620–7125) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 101 / 108 / 145 | 82 / 120 / 158 | 122 / 212 / 331 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 1 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 97 / 102 / 120 | 80 / 112 / 143 | 118 / 239 / 333 |
| Launch an executable | µs p50 / p95 / p99 | 298 / 374 / 511 | 330 / 393 / 525 | 330 / 399 / 584 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
