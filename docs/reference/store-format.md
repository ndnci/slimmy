# Store format, version 1

This is the normative description of a Slimmy store (`slimstore`, version 1). It is written so
that anyone can get files out of a store with no Slimmy code at all; `slimmy-rescue` is an
implementation of this page and nothing more. The reference code is
`crates/slimmy-storage/src/format.rs`, `log.rs`, `segment.rs` and `tree.rs`.

## Layout

```text
<store>/FORMAT              parameters (JSON)
<store>/log/00000001.log    metadata log: the file tree (source of truth)
<store>/seg/00000001.seg    segments: compressed, content-addressed blocks (source of truth)
<store>/index.db            SQLite index, derived from log/ and seg/, rebuildable
```

Numbered files use eight decimal digits and are read in ascending order. A store managed by
Slimmy sits in a *container* folder next to `ORIGIN.json` (where the store is served) and,
during an operation, `JOURNAL.json`. Neither is needed to read the store.

`index.db` is a cache. A reader that only wants the files must ignore it.

## `FORMAT`

```json
{"format":"slimstore","version":1,"id":"4f0c…","block_size":131072,"created_at":1765000000}
```

| Field | Meaning |
|---|---|
| `format` | Always `slimstore`. Anything else is not a store. |
| `version` | `1`. A reader must refuse a version it does not know. |
| `id` | Random identifier, hexadecimal. |
| `block_size` | Size of file blocks in bytes: 65536, 131072 or 262144. |
| `created_at` | Seconds since the Unix epoch. |

## Segments

A segment is a sequence of records, with nothing between them:

```text
offset  size  field
0       4     magic "SLMC"
4       1     codec: 0 = none, 1 = zstd (frame), 2 = lz4 (raw block, no size prefix)
5       3     reserved, zero
8       4     ulen: uncompressed length, u32 little-endian, at most 1 MiB
12      4     clen: payload length, u32 little-endian
16      32    BLAKE3 hash of the uncompressed block
48      4     first 4 bytes of the BLAKE3 hash of bytes 0..48 (header check)
52      clen  payload
```

Example: the header of the 5-byte block `hello` stored uncompressed.

```text
53 4c 4d 43 00 00 00 00 05 00 00 00 05 00 00 00 ea 8f 16 3d b3 86 82 92 5e 44 91 c5 e5 8d 4b b3
50 6e f8 c1 4e b7 8a 86 e9 08 c5 62 4a 67 20 0f f4 51 81 ee
```

Rules:

* A block is identified by its hash. The same hash may appear in more than one record (after a
  compaction, for example); any intact copy will do.
* A reader **must** check the header check, decompress the payload and compare the BLAKE3 hash
  of the result with the header's before using the data.
* A segment may end with an incomplete or damaged record (a torn write). Everything before the
  first such record is valid; a reader scanning a segment stops there.
* Segments are append-only; Slimmy starts a new one at 64 MiB. Compaction copies live records
  to the newest segment, then deletes old segments.
* The log may name blocks that no segment holds any more: compaction removes a block once no
  file uses it, and records of past states can remain. Only a block that the *final* state of a
  file refers to must exist; a reader never stops at an earlier mention of a missing one.

## Metadata log

Each log file is UTF-8 text, one record per line:

```text
<check> <seq> <json>\n
```

* `seq` is a decimal sequence number, increasing by one per record across files.
* `check` is the first 4 bytes, in lowercase hexadecimal, of the BLAKE3 hash of `<seq> <json>`.
* `json` is one operation, an object with an `op` field.

Replaying starts at the **newest file whose first record is `cp`** (a checkpoint), or at the
first file if none is, and applies records in order. Replay stops at the first line that is
incomplete, fails its check, does not parse, or cannot be applied: the tree as it was just
before that line is the store's content.

### Operations

Times are nanoseconds since the Unix epoch. Inode `1` is the root directory.

| `op` | Fields | Effect |
|---|---|---|
| `mk` | `ino`, `kind`, `mode`, `uid`, `gid`, `rdev` (absent = 0), `t`, `target` (symbolic links) | Create an inode with no name. `t` sets its three times. |
| `ln` | `p`, `n`, `ino` | Add the name `n` in directory `p` for `ino`. |
| `ul` | `p`, `n` | Remove the name `n` from directory `p`. |
| `rm` | `ino` | Free an inode that has no name left, with its content. |
| `mv` | `p`, `n`, `np`, `nn` | Rename `p/n` to `np/nn`, replacing `np/nn` if it exists. |
| `xc` | `p`, `n`, `np`, `nn` | Exchange the two names atomically. |
| `sa` | `ino`, any of `mode`, `uid`, `gid`, `size`, `at`, `mt`, `ct` | Change attributes. A smaller `size` drops the blocks past the new end. |
| `xs` | `ino`, `k`, `v` | Set the extended attribute `k` to `v`. |
| `xr` | `ino`, `k` | Remove the extended attribute `k`. |
| `ex` | `ino`, `size`, `mt`, `b` | Map blocks: `b` is a list of `[index, hash]`; the hash is 64 hex digits, or empty for a hole. Then set the size (dropping blocks past it) and both `mt` and `ct` to `mt`. |
| `cp` | — | First record of a checkpoint file: the records that follow recreate the whole tree. Older files are obsolete. |
| `sp` | `seg`, `off` | Sync point: everything before this record, and segment `seg` up to `off`, reached stable storage. |

`kind` is `f` (file), `d` (directory), `l` (symbolic link), `c` (character device), `b`
(block device), `p` (FIFO) or `s` (socket).

Names, link targets and attribute keys and values are written as JSON strings when they are
valid UTF-8, and as `{"x": "<hex>"}` otherwise, so that any name the kernel accepts survives.

### Example

```text
25a3d795 1 {"op":"mk","ino":1,"kind":"d","mode":493,"uid":1000,"gid":1000,"t":1765000000000000000}
3a44d347 2 {"op":"mk","ino":2,"kind":"f","mode":420,"uid":1000,"gid":1000,"t":1765000000000000000}
827a392b 3 {"op":"ln","p":1,"n":"index.js","ino":2}
13b92b21 4 {"op":"ex","ino":2,"size":5,"mt":1765000000000000000,"b":[[0,"ea8f163db38682925e4491c5e58d4bb3506ef8c14eb78a86e908c5624a67200f"]]}
676790f2 5 {"op":"ln","p":1,"n":{"x":"66ff"},"ino":2}
80d93515 6 {"op":"sp","seg":1,"off":57}
```

A root directory with one 5-byte file, `index.js`, which also has a second name made of the
bytes `66 ff` (not valid UTF-8). Its single block is the `hello` block shown above.

## Reading a file

1. Replay the log to get the tree: names, attributes and, for each file, a map from block index
   to hash.
2. Scan every segment from the start and note where each hash is stored (the index normally
   holds this, but a reader must not depend on it).
3. For a file of size `S`, block `i` covers bytes `i × block_size` up to
   `min((i + 1) × block_size, S)`. A missing index is a hole (zeros). Each block is decompressed
   and checked as described above. The last block may be shorter than `block_size`.

## Compatibility

A change that an existing reader would misread gets a new version number, never a silent
reinterpretation, and a reader refuses a version it does not know. Later versions of Slimmy
and `slimmy-rescue` are meant to keep reading version 1, so that a store written today can
always be read back.
