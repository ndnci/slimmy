# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 1.19, 3.50, 3.74 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Summary (Slimmy defaults: zstd 3, 128 KiB blocks)

| Corpus | Files | Logical | On disk before | In a Slimmy store | Saved |
|---|---:|---:|---:|---:|---:|
| Rust (target/ of ripgrep) | 495 | 416 MiB | 418 MiB | 112 MiB | 73.3 % |
| Rust (two worktrees' target/) | 696 | 406 MiB | 409 MiB | 66.5 MiB | 83.7 % |
| JavaScript (node_modules) | 10342 | 500 MiB | 533 MiB | 166 MiB | 68.9 % |
| Python (.venv with NumPy and pandas) | 6580 | 149 MiB | 167 MiB | 53.4 MiB | 68.0 % |
| C/C++ (zstd sources and objects) | 732 | 14.1 MiB | 16.2 MiB | 6.7 MiB | 58.6 % |
| **Total** | | | **1.51 GiB** | **404 MiB** | **73.8 %** |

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
| none (dedup only) | 128 KiB | 417 MiB | 1.5 MiB | 1.00 | 0.2 % | 198 (194–206) | 4850 (4758–4903) | 2 / 23 / 26 | 275 ms / 86 ms | 110 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.5 MiB | 2.49 | 60.0 % | 295 (291–298) | 2060 (2033–2060) | 2 / 60 / 72 | 754 ms / 202 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 117 MiB | 1.5 MiB | 3.55 | 72.0 % | 331 (328–334) | 1383 (1367–1385) | 2 / 87 / 111 | 840 ms / 301 ms | 111 MiB | 1.01× |
| zstd 3 | 128 KiB | 112 MiB | 1.5 MiB | 3.73 | 73.3 % | 300 (298–300) | 1338 (1336–1349) | 2 / 92 / 116 | 997 ms / 311 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.6 MiB | 3.98 | 75.0 % | 124 (123–126) | 1291 (1275–1321) | 2 / 95 / 128 | 2.98 s / 322 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 2.0 MiB | 4.05 | 75.4 % | 81 (81–82) | 1367 (1360–1376) | 2 / 90 / 122 | 4.77 s / 304 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.3 MiB | 3.61 | 72.5 % | 285 (281–286) | 1227 (1215–1231) | 2 / 58 / 70 | 1.05 s / 339 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 1.1 MiB | 3.86 | 74.2 % | 276 (275–276) | 1276 (1259–1277) | 2 / 172 / 238 | 1.13 s / 326 ms | 112 MiB | 1.01× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.5 MiB | 1.61 | 38.3 % | 329 (305–331) | 4504 (4417–4573) | 2 / 25 / 27 | 253 ms / 90 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.3 MiB | 1.5 MiB | 4.09 | 75.7 % | 463 (460–465) | 1953 (1922–1992) | 2 / 60 / 73 | 528 ms / 208 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.3 MiB | 1.5 MiB | 5.86 | 83.1 % | 489 (484–490) | 1329 (1326–1334) | 2 / 94 / 118 | 586 ms / 305 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.5 MiB | 1.5 MiB | 6.10 | 83.7 % | 447 (436–452) | 1352 (1311–1356) | 2 / 96 / 120 | 669 ms / 300 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.3 MiB | 1.4 MiB | 6.51 | 84.8 % | 197 (195–199) | 1316 (1183–1322) | 2 / 95 / 123 | 1.82 s / 308 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.4 MiB | 1.6 MiB | 6.62 | 85.0 % | 132 (131–134) | 1415 (1399–1450) | 2 / 88 / 117 | 2.85 s / 287 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.9 MiB | 2.2 MiB | 5.98 | 83.4 % | 437 (425–439) | 1231 (1228–1234) | 2 / 58 / 70 | 697 ms / 330 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.8 MiB | 1.2 MiB | 6.27 | 84.2 % | 419 (416–420) | 1285 (1280–1294) | 2 / 171 / 237 | 737 ms / 316 ms | 112 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 507 MiB | 15.3 MiB | 0.99 | 4.9 % | 174 (172–177) | 3083 (3083–3098) | 5 / 13 / 26 | 650 ms / 162 ms | 130 MiB | 1.02× |
| lz4 | 128 KiB | 234 MiB | 15.3 MiB | 2.14 | 56.2 % | 228 (216–229) | 1692 (1686–1720) | 5 / 22 / 63 | 1.30 s / 295 ms | 131 MiB | 1.04× |
| zstd 1 | 128 KiB | 174 MiB | 15.3 MiB | 2.88 | 67.4 % | 234 (230–239) | 1135 (1129–1137) | 7 / 30 / 84 | 1.45 s / 441 ms | 132 MiB | 1.05× |
| zstd 3 | 128 KiB | 166 MiB | 15.3 MiB | 3.02 | 68.9 % | 214 (210–215) | 1136 (1096–1151) | 7 / 30 / 82 | 1.70 s / 440 ms | 133 MiB | 1.06× |
| zstd 6 | 128 KiB | 156 MiB | 15.9 MiB | 3.20 | 70.7 % | 101 (100–102) | 1098 (1073–1106) | 7 / 31 / 85 | 4.37 s / 456 ms | 132 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 16.5 MiB | 3.24 | 71.0 % | 69 (68–69) | 1129 (1119–1146) | 7 / 31 / 82 | 6.68 s / 443 ms | 132 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 16.8 MiB | 2.94 | 68.0 % | 212 (207–214) | 1068 (1057–1076) | 7 / 30 / 51 | 1.73 s / 468 ms | 127 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 14.5 MiB | 3.12 | 69.9 % | 206 (202–206) | 1110 (1109–1129) | 7 / 30 / 158 | 1.84 s / 451 ms | 139 MiB | 1.06× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 154 MiB | 7.5 MiB | 0.97 | 8.0 % | 171 (169–172) | 2240 (2220–2340) | 6 / 16 / 27 | 312 ms / 67 ms | 109 MiB | 1.03× |
| lz4 | 128 KiB | 72.5 MiB | 7.5 MiB | 2.06 | 56.6 % | 191 (191–196) | 1318 (1268–1330) | 7 / 35 / 61 | 518 ms / 113 ms | 110 MiB | 1.05× |
| zstd 1 | 128 KiB | 56.0 MiB | 7.5 MiB | 2.66 | 66.4 % | 190 (186–191) | 896 (721–908) | 9 / 49 / 99 | 584 ms / 166 ms | 111 MiB | 1.07× |
| zstd 3 | 128 KiB | 53.4 MiB | 7.5 MiB | 2.79 | 68.0 % | 173 (170–174) | 915 (909–919) | 9 / 49 / 100 | 664 ms / 163 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 50.2 MiB | 7.5 MiB | 2.97 | 69.9 % | 88 (87–89) | 917 (906–917) | 9 / 49 / 99 | 1.51 s / 163 ms | 111 MiB | 1.08× |
| zstd 9 | 128 KiB | 49.7 MiB | 7.5 MiB | 3.00 | 70.2 % | 60 (60–61) | 916 (914–923) | 9 / 48 / 94 | 2.28 s / 163 ms | 111 MiB | 1.08× |
| zstd 3 | 64 KiB | 54.7 MiB | 7.8 MiB | 2.72 | 67.2 % | 167 (166–167) | 876 (864–878) | 9 / 47 / 61 | 687 ms / 170 ms | 108 MiB | 1.08× |
| zstd 3 | 256 KiB | 52.1 MiB | 7.4 MiB | 2.86 | 68.8 % | 166 (165–166) | 904 (882–912) | 9 / 49 / 152 | 708 ms / 165 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.1 % | 159 (159–159) | 2171 (2169–2176) | 2 / 8 / 19 | 38 ms / 7 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.7 MiB | 1.76 | 50.6 % | 192 (182–193) | 1493 (1480–1493) | 2 / 11 / 39 | 51 ms / 9 ms | 26 MiB | 1.04× |
| zstd 1 | 128 KiB | 6.9 MiB | 0.7 MiB | 2.06 | 57.7 % | 182 (180–186) | 1110 (1105–1126) | 2 / 14 / 56 | 58 ms / 13 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.7 MiB | 2.10 | 58.6 % | 168 (163–171) | 1097 (1097–1098) | 2 / 14 / 58 | 63 ms / 13 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.7 MiB | 2.16 | 59.8 % | 103 (101–104) | 1109 (1091–1113) | 2 / 14 / 57 | 119 ms / 13 ms | 27 MiB | 1.05× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.7 MiB | 2.18 | 60.0 % | 75 (72–75) | 1102 (1095–1116) | 2 / 14 / 57 | 172 ms / 13 ms | 27 MiB | 1.05× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.07 | 58.0 % | 165 (152–167) | 1048 (1020–1056) | 2 / 15 / 48 | 65 ms / 13 ms | 26 MiB | 1.05× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.7 MiB | 2.14 | 59.4 % | 165 (164–166) | 1082 (1079–1096) | 2 / 14 / 55 | 65 ms / 13 ms | 27 MiB | 1.05× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 4.57, 6.34, 4.50 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 6.11 s (6.00 s–6.11 s) | 6.65 s (6.56 s–8.41 s) [1.09×] | 6.31 s (6.30 s–6.90 s) [1.03×] |
| no-op build | 31 ms (29 ms–35 ms) | 42 ms (42 ms–42 ms) [1.36×] | 45 ms (42 ms–45 ms) [1.45×] |
| incremental build | 1.20 s (1.19 s–1.26 s) | 1.35 s (1.33 s–1.36 s) [1.12×] | 1.31 s (1.29 s–1.32 s) [1.09×] |
| unit tests | 3.57 s (3.56 s–3.65 s) | 3.94 s (3.87 s–5.71 s) [1.10×] | 3.93 s (3.91 s–4.46 s) [1.10×] |
| launch ×100 | 112 ms (112 ms–115 ms) | 133 ms (131 ms–138 ms) [1.19×] | 137 ms (136 ms–172 ms) [1.23×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 601 MiB for 416 MiB logical | 162 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 11.6 s (11.4 s–11.9 s) | 12.4 s (11.8 s–13.8 s) [1.06×] | 12.4 s (12.0 s–12.5 s) [1.06×] |
| no-op build ×2 in parallel | 1.23 s (1.22 s–1.25 s) | 1.38 s (1.34 s–1.40 s) [1.13×] | 1.37 s (1.34 s–1.37 s) [1.11×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 436 MiB for 406 MiB logical | 116 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 3.91 s (3.87 s–3.95 s) | 5.31 s (5.29 s–8.74 s) [1.36×] | 5.34 s (5.21 s–7.14 s) [1.37×] |
| tsc type check | 1.19 s (1.19 s–1.22 s) | 1.22 s (1.21 s–1.23 s) [1.02×] | 1.22 s (1.20 s–1.22 s) [1.02×] |
| vite build | 679 ms (661 ms–688 ms) | 706 ms (660 ms–713 ms) [1.04×] | 679 ms (676 ms–690 ms) [1.00×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 200 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 6.08 s (6.00 s–6.10 s) | 8.36 s (8.31 s–9.20 s) [1.38×] | 8.34 s (8.20 s–8.68 s) [1.37×] |
| import ×10 | 2.26 s (2.22 s–2.27 s) | 2.69 s (2.66 s–2.77 s) [1.19×] | 2.70 s (2.67 s–2.71 s) [1.19×] |
| compute | 250 ms (248 ms–251 ms) | 295 ms (290 ms–299 ms) [1.18×] | 307 ms (289 ms–336 ms) [1.23×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 264 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 7.80 s (7.74 s–7.92 s) | 7.84 s (7.84 s–7.88 s) [1.01×] | 7.82 s (7.72 s–7.86 s) [1.00×] |
| no-op build | 85 ms (84 ms–93 ms) | 88 ms (88 ms–89 ms) [1.03×] | 88 ms (88 ms–94 ms) [1.03×] |
| incremental build | 1.57 s (1.52 s–1.58 s) | 1.56 s (1.55 s–1.57 s) [1.00×] | 1.53 s (1.53 s–1.56 s) [0.98×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.2 MiB for 2.5 MiB logical | 1.7 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 51.4 s (43.7 s–51.6 s) | 45.7 s (44.2 s–48.6 s) [0.89×] | 43.4 s (41.8 s–45.7 s) [0.84×] |
| no-op build | 171 ms (163 ms–200 ms) | 218 ms (206 ms–237 ms) [1.27×] | 216 ms (204 ms–254 ms) [1.26×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 742 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 3.62 s (3.55 s–3.70 s) | 4.23 s (3.67 s–18.5 s) [1.17×] | 3.60 s (3.54 s–3.75 s) [1.00×] |
| no-op build | 3.05 s (2.98 s–3.32 s) | 3.54 s (3.23 s–4.31 s) [1.16×] | 3.29 s (3.25 s–3.37 s) [1.08×] |
| tests | 4.06 s (4.05 s–4.21 s) | 4.30 s (4.16 s–7.54 s) [1.06×] | 4.20 s (3.94 s–4.32 s) [1.04×] |
| Directory on disk afterwards | 0.2 MiB for 0.0 MiB logical | 0.5 MiB for 0.0 MiB logical | 0.4 MiB for 0.0 MiB logical |


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 1.35, 3.26, 3.64 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 45794 (44733–46004) | 6623 (6042–6822) | 5903 (5896–5954) |
| Stat 5 000 files | files/s | 503019 (499814–516047) | 52009 (50902–53914) | 52941 (50590–54130) |
| Read 5 000 small files, cold | files/s | 153737 (152704–155553) | 11876 (10577–12102) | 10913 (10878–11188) |
| Read 5 000 small files, 8 threads, cold | files/s | 464994 (428319–533044) | 27262 (26400–27357) | 24135 (23737–24182) |
| Delete 5 000 files | files/s | 72211 (71387–72570) | 15627 (15091–16427) | 15458 (15066–16043) |
| Sequential write, 256 MiB + fsync | MiB/s | 250 (248–253) | 177 (165–190) | 202 (200–203) |
| Sequential read, cold | MiB/s | 543 (542–543) | 2124 (2061–2198) | 1134 (1112–1142) |
| Sequential read, warm | MiB/s | 29184 (28204–29719) | 10824 (10603–12406) | 10410 (9708–11732) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 147 / 175 / 245 | 44 / 90 / 101 | 98 / 145 / 181 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 1 / 2 | 1 / 1 / 1 | 1 / 1 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 131 / 155 / 232 | 44 / 89 / 97 | 99 / 142 / 159 |
| Launch an executable | µs p50 / p95 / p99 | 363 / 423 / 476 | 393 / 440 / 510 | 400 / 461 / 535 |

## Folders nobody uses

Mounted folders that nobody touches, each with a small store and a process of its own, 3 measurement(s) of 30 s. Median (min–max), summed over the processes. The flushes are those of the whole disk, other programs included, and 0 folders shows what the machine does without Slimmy. The last column is another program that writes 4 KiB and calls `fsync` every 50 ms.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 0.11, 0.35, 1.64 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Folders mounted | Written, KiB/s | Wake-ups per second | CPU, % of one core | Memory, MiB | Flushes of the disk per second | `fsync` of another program, µs (p50 / p95 / p99) |
|---|---:|---:|---:|---:|---:|---:|
| 0 | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | 0.00 (0.00–0.00) | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | 423 / 504 / 1025 |
| 1 | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | 0.00 (0.00–0.00) | 5.7 (5.7–5.7) | 0.0 (0.0–0.0) | 423 / 502 / 743 |
| 10 | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | 0.00 (0.00–0.00) | 24.6 (24.6–24.6) | 0.0 (0.0–0.0) | 332 / 437 / 1026 |
| 30 | 0.0 (0.0–0.0) | 0.0 (0.0–0.0) | 0.00 (0.00–0.00) | 65.6 (65.6–65.6) | 0.0 (0.0–0.0) | 345 / 491 / 1068 |

## Rebuilding again and again

The same 400 files (62.5 MiB) written again and again, each time with new content, then `compact`. This is generated text, not a real build, and the worst case: nothing of the previous build can be shared. One series per backend, whatever the repetitions.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 0.63, 0.46, 1.64 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Step | Duration | On disk afterwards | Sent to storage |
|---|---:|---:|---:|
| Original filesystem, rebuild 1 | 27 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 2 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 3 | 200 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 4 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 5 | 199 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 6 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 7 | 271 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 8 | 204 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 9 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 10 | 260 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 11 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 12 | 199 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 13 | 200 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 14 | 208 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 15 | 200 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 16 | 200 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 17 | 202 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 18 | 201 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 19 | 201 ms | 62.5 MiB | 62.5 MiB |
| Original filesystem, rebuild 20 | 201 ms | 62.5 MiB | 62.5 MiB |
| Slimmy FUSE, zstd 3, rebuild 1 | 312 ms | 18.9 MiB | 18.8 MiB |
| Slimmy FUSE, zstd 3, rebuild 2 | 276 ms | 37.6 MiB | 18.8 MiB |
| Slimmy FUSE, zstd 3, rebuild 3 | 275 ms | 56.4 MiB | 18.8 MiB |
| Slimmy FUSE, zstd 3, rebuild 4 | 310 ms | 75.2 MiB | 18.8 MiB |
| Slimmy FUSE, zstd 3, rebuild 5 | 282 ms | 94.1 MiB | 18.9 MiB |
| Slimmy FUSE, zstd 3, rebuild 6 | 295 ms | 113 MiB | 18.9 MiB |
| Slimmy FUSE, zstd 3, rebuild 7 | 344 ms | 132 MiB | 19.0 MiB |
| Slimmy FUSE, zstd 3, rebuild 8 | 279 ms | 151 MiB | 19.0 MiB |
| Slimmy FUSE, zstd 3, rebuild 9 | 287 ms | 170 MiB | 19.1 MiB |
| Slimmy FUSE, zstd 3, rebuild 10 | 293 ms | 190 MiB | 19.6 MiB |
| Slimmy FUSE, zstd 3, rebuild 11 | 309 ms | 209 MiB | 19.2 MiB |
| Slimmy FUSE, zstd 3, rebuild 12 | 277 ms | 228 MiB | 19.2 MiB |
| Slimmy FUSE, zstd 3, rebuild 13 | 281 ms | 247 MiB | 19.2 MiB |
| Slimmy FUSE, zstd 3, rebuild 14 | 335 ms | 267 MiB | 19.3 MiB |
| Slimmy FUSE, zstd 3, rebuild 15 | 274 ms | 286 MiB | 19.3 MiB |
| Slimmy FUSE, zstd 3, rebuild 16 | 273 ms | 305 MiB | 19.4 MiB |
| Slimmy FUSE, zstd 3, rebuild 17 | 271 ms | 325 MiB | 19.4 MiB |
| Slimmy FUSE, zstd 3, rebuild 18 | 319 ms | 344 MiB | 19.5 MiB |
| Slimmy FUSE, zstd 3, rebuild 19 | 283 ms | 364 MiB | 19.5 MiB |
| Slimmy FUSE, zstd 3, rebuild 20 | 270 ms | 383 MiB | 19.6 MiB |
| Slimmy FUSE, zstd 3, `compact` | 198 ms | 20.4 MiB | — |

## Several threads reading

The same 5,000 files of 1 to 8 KiB read by a number of threads, 3 time(s), median (min–max). The folder is mounted again before each first read, so every read reaches the process that serves it. The original filesystem answers from the page cache both times.

| | |
|---|---|
| Slimmy | 0.8.0 (commit `cf3185e7aff3`) |
| Date | 2026-12-23 |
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
| Load average at the end (1, 5, 15 min) | 0.87, 0.52, 1.64 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Backend | Threads | First read, files/s | Same files again, files/s |
|---|---:|---:|---:|
| Original filesystem | 1 | 191756 (150886–192850) | 196300 (185340–196533) |
| Original filesystem | 2 | 368980 (360627–376244) | 374325 (357830–378659) |
| Original filesystem | 4 | 641706 (615151–658352) | 637012 (636937–666699) |
| Original filesystem | 8 | 446439 (422245–466639) | 478700 (424770–498439) |
| Slimmy FUSE, no compression | 1 | 12290 (10805–12292) | 19288 (18657–19300) |
| Slimmy FUSE, no compression | 2 | 22512 (22440–22714) | 39972 (39306–40990) |
| Slimmy FUSE, no compression | 4 | 28481 (27747–28938) | 51262 (50613–54768) |
| Slimmy FUSE, no compression | 8 | 28328 (28265–28579) | 54113 (53738–56227) |
| Slimmy FUSE, zstd 3 | 1 | 11849 (11711–11907) | 20271 (19478–20625) |
| Slimmy FUSE, zstd 3 | 2 | 20590 (20467–20595) | 38304 (37968–41161) |
| Slimmy FUSE, zstd 3 | 4 | 25334 (24722–25819) | 51904 (51876–53719) |
| Slimmy FUSE, zstd 3 | 8 | 25854 (25446–26325) | 54999 (54638–55680) |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
