# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.2.0 (commit `d719cb377522`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 1.06, 2.73, 3.81 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.5 MiB | 1.00 | 0.2 % | 177 (166–180) | 1937 (1619–1974) | 3 / 54 / 62 | 440 ms / 215 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 201 (199–203) | 1108 (1106–1110) | 3 / 108 / 122 | 1.27 s / 376 ms | 109 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 224 (222–232) | 772 (770–773) | 3 / 159 / 203 | 1.33 s / 539 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 111 MiB | 1.3 MiB | 3.73 | 73.3 % | 198 (197–200) | 753 (748–763) | 3 / 157 / 210 | 1.58 s / 553 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.8 MiB | 3.99 | 75.1 % | 84 (83–84) | 746 (744–746) | 3 / 160 / 223 | 4.53 s / 558 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 2.0 MiB | 4.06 | 75.5 % | 55 (55–55) | 782 (781–783) | 3 / 153 / 212 | 7.21 s / 532 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 199 (198–199) | 715 (694–717) | 3 / 96 / 120 | 1.63 s / 582 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 0.9 MiB | 3.86 | 74.3 % | 194 (193–194) | 726 (716–729) | 3 / 293 / 416 | 1.71 s / 573 ms | 112 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.3 MiB | 1.61 | 38.4 % | 287 (264–288) | 1921 (1686–1973) | 3 / 54 / 57 | 388 ms / 211 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 320 (318–323) | 1104 (1097–1107) | 3 / 107 / 121 | 862 ms / 368 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 339 (329–343) | 770 (741–771) | 3 / 160 / 205 | 899 ms / 527 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 310 (309–311) | 762 (759–763) | 3 / 164 / 210 | 1.04 s / 533 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.4 MiB | 6.53 | 84.8 % | 135 (135–135) | 762 (759–763) | 3 / 165 / 220 | 2.76 s / 532 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.7 MiB | 6.63 | 85.0 % | 88 (87–88) | 787 (783–790) | 3 / 160 / 214 | 4.38 s / 516 ms | 111 MiB | 1.02× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 302 (302–303) | 725 (706–726) | 3 / 97 / 122 | 1.07 s / 560 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 294 (293–295) | 741 (740–746) | 3 / 294 / 417 | 1.11 s / 548 ms | 112 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 14.4 MiB | 0.99 | 5.0 % | 150 (145–154) | 1621 (1608–1642) | 7 / 21 / 62 | 867 ms / 309 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 14.5 MiB | 2.15 | 56.3 % | 163 (162–169) | 991 (950–994) | 7 / 34 / 111 | 1.92 s / 505 ms | 128 MiB | 1.04× |
| zstd 1 | 128 KiB | 173 MiB | 14.4 MiB | 2.89 | 67.5 % | 179 (178–179) | 677 (676–677) | 9 / 48 / 153 | 2.08 s / 739 ms | 132 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.4 MiB | 3.03 | 69.0 % | 159 (157–159) | 664 (661–665) | 9 / 49 / 150 | 2.47 s / 754 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.6 MiB | 3.22 | 70.8 % | 71 (71–71) | 662 (661–664) | 9 / 49 / 150 | 6.39 s / 755 ms | 130 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 16.2 MiB | 3.26 | 71.2 % | 47 (47–47) | 675 (672–676) | 9 / 49 / 145 | 10.1 s / 741 ms | 130 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.7 MiB | 2.95 | 68.2 % | 153 (152–155) | 626 (623–632) | 9 / 48 / 89 | 2.55 s / 799 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.7 MiB | 3.13 | 70.0 % | 149 (148–149) | 646 (646–648) | 10 / 49 / 275 | 2.68 s / 774 ms | 138 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 145 (142–147) | 1313 (1304–1331) | 7 / 31 / 64 | 396 ms / 113 ms | 108 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 145 (145–145) | 834 (834–843) | 9 / 58 / 111 | 733 ms / 179 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.1 MiB | 2.67 | 66.6 % | 144 (144–146) | 574 (571–575) | 12 / 79 / 168 | 794 ms / 259 ms | 109 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 129 (129–129) | 563 (562–570) | 12 / 80 / 170 | 934 ms / 265 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.1 MiB | 2.99 | 70.1 % | 62 (62–62) | 568 (566–569) | 12 / 79 / 170 | 2.18 s / 262 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 41 (41–41) | 582 (573–582) | 12 / 78 / 162 | 3.44 s / 256 ms | 110 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 127 (126–127) | 549 (537–549) | 12 / 75 / 102 | 942 ms / 272 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 6.9 MiB | 2.88 | 69.0 % | 125 (125–126) | 560 (559–563) | 12 / 79 / 266 | 967 ms / 266 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 143 (133–149) | 1344 (1332–1345) | 3 / 10 / 39 | 47 ms / 11 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 146 (145–148) | 961 (961–963) | 3 / 14 / 62 | 68 ms / 15 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 58.0 % | 133 (132–137) | 705 (703–708) | 3 / 20 / 92 | 77 ms / 20 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 134 (132–140) | 696 (692–698) | 3 / 20 / 94 | 85 ms / 20 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 73 (73–74) | 702 (701–703) | 3 / 20 / 88 | 168 ms / 20 ms | 27 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 52 (51–52) | 710 (680–720) | 3 / 19 / 91 | 250 ms / 20 ms | 27 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.08 | 58.2 % | 127 (127–127) | 676 (637–676) | 3 / 22 / 77 | 86 ms / 21 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 126 (125–126) | 697 (696–697) | 3 / 19 / 88 | 87 ms / 20 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.2.0 (commit `d719cb377522`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 3.35, 6.16, 5.01 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 8.88 s (8.80 s–8.98 s) | 9.37 s (9.16 s–11.1 s) [1.06×] | 9.32 s (9.27 s–9.68 s) [1.05×] |
| no-op build | 36 ms (35 ms–39 ms) | 63 ms (62 ms–72 ms) [1.77×] | 67 ms (62 ms–75 ms) [1.87×] |
| incremental build | 1.83 s (1.78 s–1.83 s) | 1.93 s (1.92 s–1.99 s) [1.06×] | 1.92 s (1.91 s–1.93 s) [1.05×] |
| unit tests | 5.18 s (5.12 s–5.19 s) | 5.55 s (5.48 s–6.73 s) [1.07×] | 5.50 s (5.43 s–6.27 s) [1.06×] |
| launch ×100 | 114 ms (113 ms–115 ms) | 128 ms (126 ms–129 ms) [1.12×] | 130 ms (125 ms–131 ms) [1.14×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 608 MiB for 416 MiB logical | 165 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 16.4 s (16.3 s–16.4 s) | 17.1 s (16.9 s–18.3 s) [1.04×] | 17.1 s (16.9 s–17.8 s) [1.05×] |
| no-op build ×2 in parallel | 1.83 s (1.81 s–1.83 s) | 2.02 s (2.00 s–2.04 s) [1.11×] | 2.04 s (2.02 s–2.05 s) [1.12×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 436 MiB for 406 MiB logical | 120 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 5.95 s (5.86 s–5.99 s) | 7.97 s (7.90 s–11.5 s) [1.34×] | 8.13 s (7.86 s–10.6 s) [1.37×] |
| tsc type check | 1.71 s (1.70 s–1.74 s) | 1.74 s (1.72 s–1.80 s) [1.02×] | 1.74 s (1.71 s–1.93 s) [1.02×] |
| vite build | 933 ms (918 ms–936 ms) | 953 ms (945 ms–995 ms) [1.02×] | 932 ms (928 ms–940 ms) [1.00×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 542 MiB for 500 MiB logical | 198 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 8.88 s (8.86 s–8.94 s) | 11.9 s (11.7 s–13.7 s) [1.34×] | 12.1 s (12.0 s–12.5 s) [1.36×] |
| import ×10 | 3.17 s (3.14 s–3.20 s) | 3.70 s (3.69 s–3.70 s) [1.17×] | 3.64 s (3.63 s–3.71 s) [1.15×] |
| compute | 350 ms (348 ms–353 ms) | 408 ms (389 ms–409 ms) [1.17×] | 407 ms (399 ms–409 ms) [1.16×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 263 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 12.1 s (12.1 s–12.2 s) | 12.1 s (12.1 s–12.1 s) [1.00×] | 12.1 s (12.1 s–12.2 s) [1.00×] |
| no-op build | 104 ms (104 ms–105 ms) | 110 ms (108 ms–111 ms) [1.05×] | 110 ms (109 ms–110 ms) [1.05×] |
| incremental build | 2.20 s (2.19 s–2.21 s) | 2.21 s (2.20 s–2.22 s) [1.00×] | 2.21 s (2.21 s–2.22 s) [1.00×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.4 MiB for 2.5 MiB logical | 1.9 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 59.5 s (59.3 s–59.8 s) | 61.9 s (61.1 s–63.5 s) [1.04×] | 60.8 s (60.6 s–62.2 s) [1.02×] |
| no-op build | 187 ms (187 ms–193 ms) | 275 ms (275 ms–276 ms) [1.47×] | 265 ms (260 ms–270 ms) [1.42×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 5.31 s (5.11 s–5.38 s) | 5.73 s (5.05 s–13.3 s) [1.08×] | 5.44 s (5.18 s–5.55 s) [1.02×] |
| no-op build | 4.70 s (4.54 s–4.91 s) | 4.83 s (4.56 s–5.05 s) [1.03×] | 4.70 s (4.68 s–4.97 s) [1.00×] |
| tests | 6.08 s (6.03 s–6.12 s) | 6.40 s (6.13 s–8.23 s) [1.05×] | 6.33 s (6.17 s–6.36 s) [1.04×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.2.0 (commit `d719cb377522`) |
| Date | 2026-12-10 |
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
| Load average at the end (1, 5, 15 min) | 1.27, 2.52, 3.67 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 77670 (76569–77769) | 4413 (4365–4489) | 4037 (4007–4351) |
| Stat 5 000 files | files/s | 788302 (758572–794578) | 34910 (34087–36082) | 36376 (35205–37606) |
| Read 5 000 small files, cold | files/s | 239758 (229304–243749) | 7525 (7508–8184) | 7747 (7461–8278) |
| Read 5 000 small files, 8 threads, cold | files/s | 546061 (538665–584055) | 20382 (19796–20486) | 17618 (17495–17782) |
| Delete 5 000 files | files/s | 120665 (118296–122908) | 9941 (9415–10079) | 10543 (9415–11093) |
| Sequential write, 256 MiB + fsync | MiB/s | 176 (175–183) | 155 (152–167) | 153 (151–154) |
| Sequential read, cold | MiB/s | 239 (239–239) | 1269 (1245–1293) | 694 (687–704) |
| Sequential read, warm | MiB/s | 9539 (9401–9609) | 7161 (6983–7302) | 6828 (6567–6906) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 174 / 224 / 293 | 82 / 135 / 156 | 180 / 221 / 321 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 166 / 203 / 274 | 80 / 141 / 230 | 177 / 217 / 240 |
| Launch an executable | µs p50 / p95 / p99 | 354 / 464 / 634 | 404 / 529 / 676 | 409 / 504 / 712 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
