# Deduplication

Developers' machines hold the same files many times: the same package in ten `node_modules`,
the same crate sources in several `target` folders. Slimmy stores identical data once, in two
ways.

## Inside a store

Within one [store](./compression.md#the-store), identical blocks are kept once, whatever file
they belong to. This happens on its own as files are written, needs no configuration and
cannot be turned off. Each store is independent: two managed folders do not share blocks.

## Across files: extent sharing

On filesystems with copy-on-write (Btrfs, XFS with reflink), identical files anywhere in the
scanned folders can share their storage on disk:

1. **Finding.** Files of at least `dedup.min_file_size` (64 KiB) are grouped by size, then by
   a hash of their beginning, then by a full BLAKE3 hash of their content. Files that already
   share their storage are recognized and never counted again.
2. **Merging.** For each duplicate, the kernel itself compares the full content with the
   reference copy and, only if they are identical, makes the duplicate point to the reference's
   data — atomically (`FIDEDUPERANGE`). A file that changed since it was hashed is left alone.
3. **Afterwards**, the files are still independent: writing to one never changes the other
   (copy-on-write), and each keeps its own permissions, owner, timestamps and extended
   attributes.

The saving recorded is the amount the kernel reports as shared, not an estimate.

::: warning Experimental
Extent sharing is implemented and tested, but not yet validated on real workloads. It is only
planned when `compression.experimental_backends` is on, and `dedup.enabled` is true.
:::

## Why never hard links

Some tools deduplicate by replacing copies with hard links. Slimmy never does
([ADR 0004](../adr/0004-deduplication-without-hard-links.md)): two hard links are *the same
file*, so a tool that writes through one name silently changes the file in another project,
and permissions or timestamps can no longer differ. Copy-on-write sharing has none of these
problems.

Hard links that already exist (pnpm's store, for example) are recognized and counted once.

```sh
slimmy dedup status                # what is possible on each volume, estimated savings
```
