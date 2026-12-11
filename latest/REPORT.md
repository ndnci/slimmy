# Slimmy benchmark results

Every number below was measured by `slimmy-bench` on the machine described here. Nothing is estimated or extrapolated; what could not be measured is listed as such. Results from different machines are not comparable with each other.

## Storage

Real directories imported into a Slimmy store under each configuration, each in its own process, 3 time(s). Throughput is logical bytes per second of wall-clock time, page cache warm, reading from a newly opened store.

| | |
|---|---|
| Slimmy | 0.5.0 (commit `52eb23337e3a`) |
| Date | 2026-12-11 |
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
| Load average at the end (1, 5, 15 min) | 1.14, 4.08, 3.90 on 4 threads |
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
| none (dedup only) | 128 KiB | 417 MiB | 1.1 MiB | 1.00 | 0.2 % | 245 (243–786) | 2257 (2169–2262) | 2 / 48 / 57 | 461 ms / 184 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 167 MiB | 1.3 MiB | 2.49 | 60.1 % | 402 (397–403) | 1344 (1342–1346) | 2 / 89 / 106 | 1.03 s / 310 ms | 109 MiB | 1.00× |
| zstd 1 | 128 KiB | 117 MiB | 1.3 MiB | 3.56 | 72.1 % | 381 (380–382) | 973 (972–977) | 2 / 125 / 158 | 1.08 s / 428 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 112 MiB | 1.3 MiB | 3.73 | 73.3 % | 322 (322–322) | 961 (957–962) | 2 / 127 / 166 | 1.28 s / 433 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 104 MiB | 1.6 MiB | 3.99 | 75.1 % | 115 (115–116) | 942 (941–945) | 2 / 127 / 174 | 3.60 s / 442 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 103 MiB | 1.9 MiB | 4.06 | 75.5 % | 71 (71–71) | 983 (979–984) | 2 / 122 / 167 | 5.86 s / 423 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 115 MiB | 2.0 MiB | 3.62 | 72.5 % | 311 (310–312) | 896 (895–904) | 2 / 77 / 96 | 1.33 s / 464 ms | 111 MiB | 1.01× |
| zstd 3 | 256 KiB | 108 MiB | 1.0 MiB | 3.86 | 74.3 % | 297 (296–297) | 925 (922–932) | 2 / 227 / 327 | 1.40 s / 450 ms | 111 MiB | 1.00× |

### Rust (two worktrees' target/)

Rust — two Git worktrees of ripgrep built at the same time — `targets` after the build benchmark

696 files, 406 MiB logical, 409 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 252 MiB | 1.4 MiB | 1.61 | 38.4 % | 1050 (458–1099) | 2297 (2268–2339) | 2 / 47 / 51 | 359 ms / 177 ms | 109 MiB | 1.00× |
| lz4 | 128 KiB | 99.2 MiB | 1.4 MiB | 4.09 | 75.8 % | 568 (568–570) | 1327 (1323–1330) | 2 / 87 / 103 | 709 ms / 306 ms | 110 MiB | 1.01× |
| zstd 1 | 128 KiB | 69.2 MiB | 1.4 MiB | 5.87 | 83.1 % | 552 (551–555) | 983 (982–984) | 2 / 128 / 160 | 732 ms / 413 ms | 110 MiB | 1.01× |
| zstd 3 | 128 KiB | 66.4 MiB | 1.4 MiB | 6.11 | 83.8 % | 474 (474–475) | 960 (960–961) | 2 / 128 / 164 | 852 ms / 423 ms | 111 MiB | 1.01× |
| zstd 6 | 128 KiB | 62.2 MiB | 1.5 MiB | 6.53 | 84.8 % | 183 (183–184) | 956 (955–957) | 2 / 131 / 173 | 2.21 s / 425 ms | 111 MiB | 1.01× |
| zstd 9 | 128 KiB | 61.2 MiB | 1.5 MiB | 6.63 | 85.0 % | 114 (113–114) | 988 (987–989) | 2 / 129 / 172 | 3.57 s / 411 ms | 111 MiB | 1.01× |
| zstd 3 | 64 KiB | 67.7 MiB | 2.0 MiB | 6.00 | 83.5 % | 460 (458–462) | 910 (909–912) | 2 / 78 / 98 | 878 ms / 446 ms | 111 MiB | 1.02× |
| zstd 3 | 256 KiB | 64.7 MiB | 1.1 MiB | 6.27 | 84.2 % | 438 (436–439) | 928 (924–929) | 2 / 229 / 331 | 924 ms / 437 ms | 111 MiB | 1.01× |

### JavaScript (node_modules)

JavaScript — React 19, Next.js, Vite, TypeScript (npm) — `node_modules` after the build benchmark

10342 files, 500 MiB logical, 533 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 506 MiB | 13.8 MiB | 0.99 | 5.0 % | 249 (248–405) | 1879 (1877–1885) | 5 / 19 / 53 | 825 ms / 266 ms | 129 MiB | 1.02× |
| lz4 | 128 KiB | 233 MiB | 13.8 MiB | 2.15 | 56.3 % | 318 (314–320) | 1201 (1194–1202) | 6 / 27 / 91 | 1.56 s / 417 ms | 129 MiB | 1.03× |
| zstd 1 | 128 KiB | 173 MiB | 13.8 MiB | 2.89 | 67.5 % | 294 (293–294) | 844 (843–844) | 7 / 38 / 116 | 1.70 s / 593 ms | 131 MiB | 1.05× |
| zstd 3 | 128 KiB | 165 MiB | 14.1 MiB | 3.03 | 69.0 % | 248 (247–248) | 840 (836–841) | 7 / 38 / 113 | 2.01 s / 595 ms | 131 MiB | 1.05× |
| zstd 6 | 128 KiB | 156 MiB | 15.0 MiB | 3.22 | 70.8 % | 99 (98–99) | 829 (825–831) | 8 / 39 / 117 | 5.06 s / 604 ms | 131 MiB | 1.06× |
| zstd 9 | 128 KiB | 154 MiB | 15.9 MiB | 3.25 | 71.2 % | 62 (62–62) | 850 (844–852) | 7 / 37 / 108 | 8.10 s / 589 ms | 132 MiB | 1.07× |
| zstd 3 | 64 KiB | 170 MiB | 15.4 MiB | 2.95 | 68.2 % | 243 (242–243) | 794 (780–795) | 7 / 36 / 68 | 2.05 s / 630 ms | 126 MiB | 1.06× |
| zstd 3 | 256 KiB | 160 MiB | 13.8 MiB | 3.13 | 70.0 % | 230 (229–231) | 822 (821–823) | 7 / 38 / 209 | 2.17 s / 609 ms | 137 MiB | 1.05× |

### Python (.venv with NumPy and pandas)

Python — virtualenv with NumPy and pandas — `.venv` after the build benchmark

6580 files, 149 MiB logical, 167 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 153 MiB | 7.1 MiB | 0.97 | 8.2 % | 451 (439–452) | 1574 (1565–1615) | 6 / 27 / 57 | 325 ms / 95 ms | 108 MiB | 1.02× |
| lz4 | 128 KiB | 72.2 MiB | 7.1 MiB | 2.06 | 56.7 % | 254 (254–256) | 1025 (1023–1026) | 7 / 49 / 94 | 581 ms / 145 ms | 109 MiB | 1.05× |
| zstd 1 | 128 KiB | 55.7 MiB | 7.1 MiB | 2.67 | 66.6 % | 233 (233–234) | 725 (722–731) | 9 / 62 / 134 | 635 ms / 206 ms | 111 MiB | 1.06× |
| zstd 3 | 128 KiB | 53.1 MiB | 7.1 MiB | 2.81 | 68.2 % | 200 (200–201) | 716 (715–723) | 10 / 63 / 131 | 740 ms / 208 ms | 110 MiB | 1.07× |
| zstd 6 | 128 KiB | 49.9 MiB | 7.1 MiB | 2.99 | 70.1 % | 87 (87–87) | 726 (723–727) | 9 / 62 / 131 | 1.71 s / 205 ms | 111 MiB | 1.07× |
| zstd 9 | 128 KiB | 49.4 MiB | 7.0 MiB | 3.02 | 70.4 % | 55 (55–55) | 736 (732–742) | 9 / 61 / 127 | 2.71 s / 202 ms | 110 MiB | 1.07× |
| zstd 3 | 64 KiB | 54.4 MiB | 7.3 MiB | 2.74 | 67.4 % | 197 (197–198) | 690 (689–692) | 10 / 59 / 80 | 752 ms / 216 ms | 108 MiB | 1.07× |
| zstd 3 | 256 KiB | 51.8 MiB | 6.9 MiB | 2.88 | 69.0 % | 191 (190–192) | 705 (701–708) | 10 / 63 / 200 | 775 ms / 211 ms | 113 MiB | 1.07× |

### C/C++ (zstd sources and objects)

C — Zstandard 1.5.7 library (make, gcc) — `.` after the build benchmark

732 files, 14.1 MiB logical, 16.2 MiB allocated on the original filesystem.

| Codec | Block | On disk | Metadata | Ratio | Saved | Write MiB/s | Read MiB/s | Random read µs p50 / p95 / p99 | CPU write / read | Peak RSS | Write amp. |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none (dedup only) | 128 KiB | 13.6 MiB | 0.7 MiB | 1.04 | 16.4 % | 351 (351–370) | 1709 (1685–1809) | 2 / 8 / 30 | 38 ms / 8 ms | 25 MiB | 1.02× |
| lz4 | 128 KiB | 8.0 MiB | 0.6 MiB | 1.77 | 50.9 % | 254 (252–255) | 1223 (1190–1229) | 2 / 11 / 49 | 53 ms / 12 ms | 25 MiB | 1.03× |
| zstd 1 | 128 KiB | 6.8 MiB | 0.6 MiB | 2.07 | 57.9 % | 226 (225–227) | 898 (898–899) | 2 / 16 / 71 | 61 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 128 KiB | 6.7 MiB | 0.6 MiB | 2.12 | 58.9 % | 203 (201–205) | 897 (887–898) | 2 / 15 / 70 | 68 ms / 16 ms | 26 MiB | 1.04× |
| zstd 6 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.18 | 60.0 % | 105 (105–106) | 890 (887–890) | 2 / 15 / 70 | 132 ms / 16 ms | 26 MiB | 1.04× |
| zstd 9 | 128 KiB | 6.5 MiB | 0.6 MiB | 2.19 | 60.2 % | 71 (70–71) | 900 (891–910) | 2 / 15 / 69 | 198 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 64 KiB | 6.8 MiB | 0.7 MiB | 2.09 | 58.3 % | 199 (197–202) | 864 (847–865) | 2 / 17 / 60 | 69 ms / 16 ms | 26 MiB | 1.04× |
| zstd 3 | 256 KiB | 6.6 MiB | 0.6 MiB | 2.16 | 59.6 % | 198 (196–200) | 892 (887–901) | 2 / 15 / 69 | 69 ms / 16 ms | 27 MiB | 1.04× |

## Builds

The same project, toolchain and commands; only what serves the managed directory changes. Steps run in the listed order, 3 time(s); a "cold" step starts from an empty managed directory.

| | |
|---|---|
| Slimmy | 0.5.0 (commit `52eb23337e3a`) |
| Date | 2026-12-11 |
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
| Load average at the end (1, 5, 15 min) | 6.64, 7.64, 4.72 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

### Rust CLI — ripgrep 14.1.1

Managed directory: `target`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 6.70 s (6.64 s–6.70 s) | 6.85 s (6.83 s–7.72 s) [1.02×] | 7.09 s (6.95 s–7.37 s) [1.06×] |
| no-op build | 28 ms (28 ms–29 ms) | 39 ms (34 ms–42 ms) [1.38×] | 32 ms (32 ms–41 ms) [1.14×] |
| incremental build | 1.37 s (1.36 s–1.38 s) | 1.45 s (1.44 s–1.51 s) [1.05×] | 1.44 s (1.43 s–1.47 s) [1.05×] |
| unit tests | 3.96 s (3.92 s–3.97 s) | 4.16 s (4.13 s–4.39 s) [1.05×] | 4.12 s (4.11 s–4.59 s) [1.04×] |
| launch ×100 | 96 ms (95 ms–96 ms) | 106 ms (105 ms–106 ms) [1.10×] | 104 ms (104 ms–105 ms) [1.08×] |
| Directory on disk afterwards | 418 MiB for 416 MiB logical | 606 MiB for 416 MiB logical | 162 MiB for 416 MiB logical |

### Rust — two Git worktrees of ripgrep built at the same time

Managed directory: `targets`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build ×2 in parallel | 12.4 s (12.2 s–12.4 s) | 12.9 s (12.8 s–13.3 s) [1.04×] | 13.0 s (12.9 s–13.3 s) [1.05×] |
| no-op build ×2 in parallel | 1.39 s (1.36 s–1.40 s) | 1.50 s (1.49 s–1.53 s) [1.08×] | 1.53 s (1.53 s–1.54 s) [1.10×] |
| Directory on disk afterwards | 409 MiB for 406 MiB logical | 437 MiB for 406 MiB logical | 116 MiB for 406 MiB logical |

### JavaScript — React 19, Next.js, Vite, TypeScript (npm)

Managed directory: `node_modules`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| npm ci | 4.03 s (4.00 s–4.03 s) | 5.37 s (5.36 s–6.82 s) [1.33×] | 5.43 s (5.40 s–6.95 s) [1.35×] |
| tsc type check | 1.30 s (1.28 s–1.30 s) | 1.29 s (1.29 s–1.35 s) [0.99×] | 1.29 s (1.29 s–1.33 s) [1.00×] |
| vite build | 688 ms (688 ms–712 ms) | 707 ms (698 ms–719 ms) [1.03×] | 702 ms (696 ms–710 ms) [1.02×] |
| Directory on disk afterwards | 533 MiB for 500 MiB logical | 543 MiB for 500 MiB logical | 199 MiB for 500 MiB logical |

### JavaScript — pnpm monorepo (3 packages)

Not measured — failed to prepare: invalid argument: `pnpm install --lockfile-only --silent` failed for js-pnpm-monorepo; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Python — virtualenv with NumPy and pandas

Managed directory: `.venv`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| create venv and install | 6.67 s (6.66 s–6.68 s) | 8.79 s (8.42 s–8.86 s) [1.32×] | 8.94 s (8.70 s–9.20 s) [1.34×] |
| import ×10 | 2.34 s (2.33 s–2.34 s) | 2.76 s (2.72 s–2.83 s) [1.18×] | 2.79 s (2.72 s–2.80 s) [1.19×] |
| compute | 263 ms (263 ms–268 ms) | 317 ms (305 ms–324 ms) [1.20×] | 303 ms (290 ms–321 ms) [1.15×] |
| Directory on disk afterwards | 167 MiB for 149 MiB logical | 264 MiB for 149 MiB logical | 113 MiB for 149 MiB logical |

### C — Zstandard 1.5.7 library (make, gcc)

Managed directory: `build-out`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 8.93 s (8.89 s–8.98 s) | 8.84 s (8.83 s–8.97 s) [0.99×] | 8.86 s (8.84 s–8.89 s) [0.99×] |
| no-op build | 79 ms (79 ms–80 ms) | 81 ms (79 ms–82 ms) [1.02×] | 81 ms (79 ms–84 ms) [1.01×] |
| incremental build | 1.68 s (1.68 s–1.69 s) | 1.68 s (1.67 s–1.69 s) [0.99×] | 1.68 s (1.67 s–1.69 s) [1.00×] |
| Directory on disk afterwards | 2.6 MiB for 2.5 MiB logical | 3.2 MiB for 2.5 MiB logical | 1.7 MiB for 2.5 MiB logical |

### PHP — Symfony 7.3 components (Composer)

Not measured — failed to prepare: invalid argument: `composer update --no-install --no-interaction --no-progress --quiet` failed for php-symfony; see /home/runner/work/slimmy/slimmy/target/bench/results/commands.log.

### Go — Hugo 0.151.0 (module and build caches)

Managed directory: `gocache`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| cold build | 44.5 s (44.1 s–44.5 s) | 45.5 s (45.4 s–49.0 s) [1.02×] | 45.7 s (45.7 s–46.1 s) [1.03×] |
| no-op build | 145 ms (141 ms–148 ms) | 187 ms (187 ms–190 ms) [1.29×] | 185 ms (184 ms–193 ms) [1.27×] |
| Directory on disk afterwards | 724 MiB for 707 MiB logical | 741 MiB for 707 MiB logical | 201 MiB for 707 MiB logical |

### Java — Gradle build of a library project

Managed directory: `build`. Wall-clock time, median (min–max); in brackets, relative to the original filesystem.

| Step | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---:|---:|---:|
| Directory on disk afterwards | 0.0 MiB for 0.0 MiB logical | 0.1 MiB for 0.0 MiB logical | 0.1 MiB for 0.0 MiB logical |

Original filesystem: step "cold build" failed (`gradle --quiet --no-daemon build -x test`); see the log

Slimmy FUSE, no compression: step "cold build" failed (`gradle --quiet --no-daemon build -x test`); see the log

Slimmy FUSE, zstd 3: step "cold build" failed (`gradle --quiet --no-daemon build -x test`); see the log


## Filesystem operations

Primitive operations on a directory served by each backend, 3 round(s). Rates are median (min–max); latencies are percentiles over every operation of every round. "Cold" means the file's pages were evicted and the FUSE helper restarted just before.

| | |
|---|---|
| Slimmy | 0.5.0 (commit `52eb23337e3a`) |
| Date | 2026-12-11 |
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
| Load average at the end (1, 5, 15 min) | 1.16, 3.80, 3.81 on 4 threads |
| Cache conditions | Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says "cold cache", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them. |

| Operation | Unit | Original filesystem | Slimmy FUSE, no compression | Slimmy FUSE, zstd 3 |
|---|---|---:|---:|---:|
| Create 5 000 small files | files/s | 103188 (101830–104661) | 8205 (8014–10178) | 7189 (6298–9109) |
| Stat 5 000 files | files/s | 912084 (908232–917552) | 159364 (155996–161016) | 160396 (139732–161114) |
| Read 5 000 small files, cold | files/s | 288469 (287013–296886) | 16432 (15206–22387) | 10802 (9255–18322) |
| Read 5 000 small files, 8 threads, cold | files/s | 706765 (647419–730008) | 41353 (40562–42203) | 33711 (33418–33963) |
| Delete 5 000 files | files/s | 168944 (167196–170733) | 17356 (16364–22979) | 16498 (12565–17808) |
| Sequential write, 256 MiB + fsync | MiB/s | 1151 (1127–1862) | 616 (589–623) | 228 (226–231) |
| Sequential read, cold | MiB/s | 1556 (1544–1576) | 1283 (1182–1303) | 815 (766–817) |
| Sequential read, warm | MiB/s | 10196 (9825–10416) | 6892 (6879–7205) | 7257 (6681–7639) |
| Random 4 KiB read, cold | µs p50 / p95 / p99 | 101 / 117 / 276 | 84 / 126 / 243 | 120 / 196 / 305 |
| Random 4 KiB read, warm | µs p50 / p95 / p99 | 1 / 2 / 2 | 1 / 2 / 2 | 1 / 2 / 2 |
| mmap random page touch, cold | µs p50 / p95 / p99 | 97 / 108 / 269 | 56 / 114 / 135 | 131 / 235 / 325 |
| Launch an executable | µs p50 / p95 / p99 | 300 / 372 / 536 | 331 / 401 / 580 | 334 / 411 / 594 |

## Not measured

- Native filesystem compression (Btrfs, ZFS, NTFS, APFS): no such volume was available to this run.
- Docker and BuildKit builds: the runner does not write to a Docker daemon's storage.
- IDE start-up and file watching.
- Workloads listed above as skipped.
