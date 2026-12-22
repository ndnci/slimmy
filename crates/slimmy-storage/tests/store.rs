#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Behaviour of the store: POSIX semantics, data integrity, deduplication, crash recovery.

use proptest::prelude::*;
use slimmy_compression::{Codec, Settings};
use slimmy_core::Error;
use slimmy_storage::format::{Kind, ROOT_INO, log_path, seg_path};
use slimmy_storage::store::SetAttr;
use slimmy_storage::{FsError, Store, StoreOptions};
use std::collections::HashMap;
use std::path::Path;

const BS: u64 = 64 * 1024;

fn opts() -> StoreOptions {
    StoreOptions { block_size: BS as u32, cache_bytes: 1 << 20, dirty_limit: 1 << 20, ..Default::default() }
}

fn new_store(dir: &Path) -> Store {
    Store::create(&dir.join("store"), opts()).unwrap()
}

fn reopen(dir: &Path) -> Store {
    Store::open(&dir.join("store"), opts()).unwrap()
}

fn file(store: &mut Store, parent: u64, name: &str) -> u64 {
    store.mknod(parent, name.as_bytes(), Kind::File, 0o644, 1000, 1000, 0, None).unwrap().ino
}

fn mkdir(store: &mut Store, parent: u64, name: &str) -> u64 {
    store.mknod(parent, name.as_bytes(), Kind::Dir, 0o755, 1000, 1000, 0, None).unwrap().ino
}

/// Deterministic, compressible but non-repeating content.
fn content(seed: u64, len: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    (0..len)
        .map(|i| {
            if i % 64 == 0 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
            }
            b"abcdefghijklmnop"[((state >> (i % 60)) & 15) as usize]
        })
        .collect()
}

fn read_all(store: &mut Store, ino: u64) -> Vec<u8> {
    let size = store.getattr(ino).unwrap().size;
    store.read(ino, 0, size as usize).unwrap()
}

#[test]
fn write_read_round_trip_across_block_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = file(&mut store, ROOT_INO, "data");
    let data = content(1, 3 * BS as usize + 1234);
    // Written in uneven pieces, out of order.
    store.write(ino, BS + 100, &data[BS as usize + 100..]).unwrap();
    store.write(ino, 0, &data[..BS as usize + 100]).unwrap();
    assert_eq!(read_all(&mut store, ino), data);
    assert_eq!(store.read(ino, BS - 10, 20).unwrap(), &data[BS as usize - 10..BS as usize + 10]);
    assert_eq!(store.read(ino, data.len() as u64 - 5, 100).unwrap(), &data[data.len() - 5..], "reads stop at the end of the file");
    assert!(store.read(ino, data.len() as u64 + 10, 10).unwrap().is_empty());
    store.close().unwrap();
    let mut store = reopen(dir.path());
    assert!(store.recovery().clean);
    assert_eq!(read_all(&mut store, ino), data);
    assert_eq!(store.lookup(ROOT_INO, b"data").unwrap().size, data.len() as u64);
}

#[test]
fn overwrite_in_the_middle_of_a_stored_block() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = file(&mut store, ROOT_INO, "f");
    let mut data = content(2, 2 * BS as usize);
    store.write(ino, 0, &data).unwrap();
    store.fsync(ino).unwrap();
    let patch = b"PATCHED-RANGE";
    let at = BS as usize - 5;
    data[at..at + patch.len()].copy_from_slice(patch);
    store.write(ino, at as u64, patch).unwrap();
    assert_eq!(read_all(&mut store, ino), data, "before flush");
    store.fsync(ino).unwrap();
    assert_eq!(read_all(&mut store, ino), data, "after flush");
}

#[test]
fn truncate_then_extend_reads_zeros() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = file(&mut store, ROOT_INO, "f");
    let data = content(3, 2 * BS as usize + 500);
    store.write(ino, 0, &data).unwrap();
    store.fsync(ino).unwrap();
    let cut = BS + 77;
    store.setattr(ino, SetAttr { size: Some(cut), ..Default::default() }).unwrap();
    assert_eq!(read_all(&mut store, ino), &data[..cut as usize]);
    // Growing again must not bring back the bytes that were cut off.
    store.setattr(ino, SetAttr { size: Some(2 * BS + 500), ..Default::default() }).unwrap();
    let grown = read_all(&mut store, ino);
    assert_eq!(&grown[..cut as usize], &data[..cut as usize]);
    assert!(grown[cut as usize..].iter().all(|b| *b == 0), "the extension is zero-filled");
    store.setattr(ino, SetAttr { size: Some(0), ..Default::default() }).unwrap();
    assert!(read_all(&mut store, ino).is_empty());
    store.close().unwrap();
    let mut store = reopen(dir.path());
    assert_eq!(store.getattr(ino).unwrap().size, 0);
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn sparse_files_store_no_data_for_holes() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = file(&mut store, ROOT_INO, "sparse");
    store.write(ino, 100 * BS, b"end").unwrap();
    store.fsync(ino).unwrap();
    let stats = store.stats().unwrap();
    assert_eq!(stats.logical_bytes, 100 * BS + 3);
    assert_eq!(stats.blocks, 1, "only the block holding data is stored");
    assert!(store.read(ino, 50 * BS, 4096).unwrap().iter().all(|b| *b == 0));
    assert_eq!(store.read(ino, 100 * BS, 3).unwrap(), b"end");
}

#[test]
fn identical_content_is_stored_once_and_stays_independent() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let data = content(4, 4 * BS as usize);
    let a = file(&mut store, ROOT_INO, "a");
    let b = file(&mut store, ROOT_INO, "b");
    store.write(a, 0, &data).unwrap();
    store.write(b, 0, &data).unwrap();
    store.sync().unwrap();
    let stats = store.stats().unwrap();
    assert_eq!(stats.blocks, 4);
    assert_eq!(stats.undeduplicated_bytes, stats.stored_bytes * 2);
    // Writing to one copy never changes the other.
    store.write(b, 10, b"changed").unwrap();
    store.sync().unwrap();
    assert_eq!(read_all(&mut store, a), data);
    assert_eq!(&read_all(&mut store, b)[10..17], b"changed");
    // Deleting one copy keeps the shared blocks alive for the other.
    store.unlink(ROOT_INO, b"b").unwrap();
    store.gc().unwrap();
    assert_eq!(read_all(&mut store, a), data);
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn directory_operations_follow_posix() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let d = mkdir(&mut store, ROOT_INO, "dir");
    let f = file(&mut store, d, "file");
    assert!(matches!(store.mknod(d, b"file", Kind::File, 0o644, 0, 0, 0, None), Err(FsError::Exists)));
    assert!(matches!(store.mknod(f, b"x", Kind::File, 0o644, 0, 0, 0, None), Err(FsError::NotDir)));
    assert!(matches!(store.mknod(d, b"a/b", Kind::File, 0o644, 0, 0, 0, None), Err(FsError::Invalid)));
    assert!(matches!(store.mknod(d, &[b'x'; 256], Kind::File, 0o644, 0, 0, 0, None), Err(FsError::NameTooLong)));
    assert!(matches!(store.rmdir(ROOT_INO, b"dir"), Err(FsError::NotEmpty)));
    assert!(matches!(store.unlink(ROOT_INO, b"dir"), Err(FsError::IsDir)));
    assert!(matches!(store.rmdir(d, b"file"), Err(FsError::NotDir)));
    assert!(matches!(store.lookup(d, b"missing"), Err(FsError::NotFound)));

    let link = store.mknod(d, b"link", Kind::Symlink, 0o777, 0, 0, 0, Some(b"../target")).unwrap();
    assert_eq!(store.readlink(link.ino).unwrap(), b"../target");
    assert_eq!(link.size, 9);

    // Hard links share the inode and its content.
    store.write(f, 0, b"shared").unwrap();
    assert_eq!(store.link(f, ROOT_INO, b"hard").unwrap().nlink, 2);
    assert!(matches!(store.link(d, ROOT_INO, b"dirlink"), Err(FsError::IsDir)));
    store.unlink(d, b"file").unwrap();
    assert_eq!(store.getattr(f).unwrap().nlink, 1);
    assert_eq!(read_all(&mut store, f), b"shared");

    let names: Vec<String> = store.list(d).unwrap().into_iter().map(|(n, _, _)| String::from_utf8(n).unwrap()).collect();
    assert_eq!(names, vec!["link"]);
    store.unlink(d, b"link").unwrap();
    store.rmdir(ROOT_INO, b"dir").unwrap();
    assert!(matches!(store.getattr(d), Err(FsError::NotFound)));
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn rename_replaces_atomically_and_exchanges() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let a = file(&mut store, ROOT_INO, "a");
    let b = file(&mut store, ROOT_INO, "b");
    store.write(a, 0, b"new").unwrap();
    store.write(b, 0, b"old").unwrap();
    assert!(matches!(store.rename(ROOT_INO, b"a", ROOT_INO, b"b", true, false), Err(FsError::Exists)));
    store.rename(ROOT_INO, b"a", ROOT_INO, b"b", false, false).unwrap();
    assert_eq!(store.lookup(ROOT_INO, b"b").unwrap().ino, a);
    assert!(matches!(store.lookup(ROOT_INO, b"a"), Err(FsError::NotFound)));
    assert!(matches!(store.getattr(b), Err(FsError::NotFound)), "the replaced file is gone");

    let d1 = mkdir(&mut store, ROOT_INO, "d1");
    let d2 = mkdir(&mut store, ROOT_INO, "d2");
    file(&mut store, d2, "child");
    assert!(matches!(store.rename(ROOT_INO, b"d1", ROOT_INO, b"d2", false, false), Err(FsError::NotEmpty)));
    assert!(matches!(store.rename(ROOT_INO, b"b", ROOT_INO, b"d1", false, false), Err(FsError::IsDir)));
    assert!(matches!(store.rename(ROOT_INO, b"d1", ROOT_INO, b"b", false, false), Err(FsError::NotDir)));
    store.rename(ROOT_INO, b"b", ROOT_INO, b"d1", false, true).unwrap();
    assert_eq!(store.lookup(ROOT_INO, b"d1").unwrap().ino, a);
    assert_eq!(store.lookup(ROOT_INO, b"b").unwrap().ino, d1);
    // Moving into another directory.
    store.rename(ROOT_INO, b"d1", d2, b"moved", false, false).unwrap();
    let moved = store.lookup(d2, b"moved").unwrap().ino;
    assert_eq!(read_all(&mut store, moved), b"new");
    store.close().unwrap();
    let mut store = reopen(dir.path());
    assert_eq!(store.lookup(d2, b"moved").unwrap().ino, a);
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn an_unlinked_open_file_stays_readable_until_released() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = file(&mut store, ROOT_INO, "tmp");
    store.open_file(ino).unwrap();
    store.write(ino, 0, b"still here").unwrap();
    store.unlink(ROOT_INO, b"tmp").unwrap();
    assert_eq!(read_all(&mut store, ino), b"still here");
    store.write(ino, 10, b"!").unwrap();
    assert_eq!(store.getattr(ino).unwrap().nlink, 0);
    store.release(ino).unwrap();
    assert!(matches!(store.getattr(ino), Err(FsError::NotFound)));
}

#[test]
fn metadata_and_extended_attributes_persist() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let ino = store.mknod(ROOT_INO, b"script.sh", Kind::File, 0o755, 1000, 1001, 0, None).unwrap().ino;
    store
        .setattr(
            ino,
            SetAttr { mode: Some(0o4750), uid: Some(42), gid: Some(43), atime: Some(111), mtime: Some(222_000_000_123), ..Default::default() },
        )
        .unwrap();
    store.setxattr(ino, b"user.comment", b"hello", false, false).unwrap();
    store.setxattr(ino, b"system.posix_acl_access", &[2, 0, 0, 0, 1, 0, 6, 0], false, false).unwrap();
    assert!(matches!(store.setxattr(ino, b"user.comment", b"x", true, false), Err(FsError::Exists)));
    assert!(matches!(store.setxattr(ino, b"user.other", b"x", false, true), Err(FsError::NoAttr)));
    assert!(matches!(store.getxattr(ino, b"user.none"), Err(FsError::NoAttr)));
    let fifo = store.mknod(ROOT_INO, b"pipe", Kind::Fifo, 0o600, 0, 0, 0, None).unwrap().ino;
    let dev = store.mknod(ROOT_INO, b"null", Kind::Char, 0o666, 0, 0, 0x103, None).unwrap().ino;
    store.close().unwrap();

    let mut store = reopen(dir.path());
    let attr = store.getattr(ino).unwrap();
    assert_eq!((attr.mode, attr.uid, attr.gid, attr.atime, attr.mtime), (0o4750, 42, 43, 111, 222_000_000_123));
    assert_eq!(store.getxattr(ino, b"user.comment").unwrap(), b"hello");
    assert_eq!(store.listxattr(ino).unwrap(), vec![b"system.posix_acl_access".to_vec(), b"user.comment".to_vec()]);
    store.removexattr(ino, b"user.comment").unwrap();
    assert!(matches!(store.removexattr(ino, b"user.comment"), Err(FsError::NoAttr)));
    assert_eq!(store.getattr(fifo).unwrap().kind, Kind::Fifo);
    assert_eq!(store.getattr(dev).unwrap().rdev, 0x103);
}

#[test]
fn non_utf8_names_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let name = [0xff, 0xfe, b'x', 0x80];
    let ino = store.mknod(ROOT_INO, &name, Kind::File, 0o644, 0, 0, 0, None).unwrap().ino;
    store.close().unwrap();
    // Force a rebuild from the log to prove the name survives its JSON encoding.
    std::fs::remove_file(dir.path().join("store/index.db")).unwrap();
    let store = reopen(dir.path());
    assert!(store.recovery().rebuilt_index);
    assert_eq!(store.lookup(ROOT_INO, &name).unwrap().ino, ino);
}

// ---------------------------------------------------------------------------------------------
// Crash recovery
// ---------------------------------------------------------------------------------------------

/// Populate a store, sync it, and return `(inode, content)` of its files.
fn populate(store: &mut Store, count: u64) -> Vec<(u64, Vec<u8>)> {
    let mut files = Vec::new();
    for i in 0..count {
        let ino = file(store, ROOT_INO, &format!("file-{i}"));
        let data = content(100 + i, (BS as usize * 3 / 2) + i as usize * 1000);
        store.write(ino, 0, &data).unwrap();
        files.push((ino, data));
    }
    store.sync().unwrap();
    files
}

fn assert_intact(store: &mut Store, files: &[(u64, Vec<u8>)]) {
    for (ino, data) in files {
        assert_eq!(&read_all(store, *ino), data, "inode {ino}");
    }
    let report = store.verify(&mut |_, _| Ok(())).unwrap();
    assert!(report.is_ok(), "{report:?}");
}

#[test]
fn a_killed_process_loses_nothing_that_was_synced() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 5);
    // Unsynced work in flight when the process dies.
    let doomed = file(&mut store, ROOT_INO, "in-flight");
    store.write(doomed, 0, &content(999, 5 * BS as usize)).unwrap();
    drop(store); // no close(): buffers and the open index transaction are lost, as with SIGKILL

    let mut store = reopen(dir.path());
    assert!(!store.recovery().clean);
    assert_intact(&mut store, &files);
    // Whatever survived of the in-flight file must be self-consistent.
    if let Ok(attr) = store.lookup(ROOT_INO, b"in-flight") {
        let data = read_all(&mut store, attr.ino);
        assert_eq!(data.len() as u64, attr.size);
    }
    store.close().unwrap();
    assert!(reopen(dir.path()).recovery().clean);
}

#[test]
fn committed_but_unsynced_work_is_replayed_from_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let mut files = populate(&mut store, 2);
    let ino = file(&mut store, ROOT_INO, "later");
    let data = content(7, 2 * BS as usize);
    store.write(ino, 0, &data).unwrap();
    store.flush_inode(ino).unwrap();
    store.commit().unwrap();
    files.push((ino, data));
    drop(store);
    // Roll the index back to before that commit; the log and segments still hold the work.
    let index = dir.path().join("store/index.db");
    let wal = dir.path().join("store/index.db-wal");
    let _ = std::fs::remove_file(&wal);
    let _ = std::fs::remove_file(dir.path().join("store/index.db-shm"));
    let _ = index;
    let mut store = reopen(dir.path());
    assert_intact(&mut store, &files);
}

#[test]
fn a_lost_index_is_rebuilt_from_log_and_segments() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 6);
    let sub = mkdir(&mut store, ROOT_INO, "sub");
    store.rename(ROOT_INO, b"file-0", sub, b"renamed", false, false).unwrap();
    store.unlink(ROOT_INO, b"file-1").unwrap();
    store.close().unwrap();
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let _ = std::fs::remove_file(dir.path().join("store").join(name));
    }
    let mut store = reopen(dir.path());
    assert!(store.recovery().rebuilt_index);
    assert_eq!(store.lookup(sub, b"renamed").unwrap().ino, files[0].0);
    assert!(matches!(store.lookup(ROOT_INO, b"file-1"), Err(FsError::NotFound)));
    let survivors: Vec<_> = files.iter().filter(|(ino, _)| *ino != files[1].0).cloned().collect();
    assert_intact(&mut store, &survivors);
    // New inodes do not collide with rebuilt ones.
    let fresh = file(&mut store, ROOT_INO, "fresh");
    assert!(files.iter().all(|(ino, _)| *ino != fresh) && fresh != sub);
}

#[test]
fn a_corrupted_index_file_is_survivable_through_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 3);
    store.close().unwrap();
    // The index is unusable: recovery tooling removes it and the store rebuilds itself.
    std::fs::write(dir.path().join("store/index.db"), b"this is not a database").unwrap();
    assert!(Store::open(&dir.path().join("store"), opts()).is_err(), "a damaged index is not silently trusted");
    std::fs::remove_file(dir.path().join("store/index.db")).unwrap();
    let mut store = reopen(dir.path());
    assert_intact(&mut store, &files);
}

#[test]
fn torn_writes_at_the_end_of_segment_and_log_are_cut_off() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 4);
    drop(store);
    let seg = seg_path(&dir.path().join("store"), 1);
    let log = log_path(&dir.path().join("store"), 1);
    // Half a block record and half a log record, as a crash mid-write would leave them.
    let mut bytes = std::fs::read(&seg).unwrap();
    bytes.extend_from_slice(b"SLMC\x01\0\0\0garbage-that-is-not-a-full-record");
    std::fs::write(&seg, &bytes).unwrap();
    let mut bytes = std::fs::read(&log).unwrap();
    bytes.extend_from_slice(b"deadbeef 99999 {\"op\":\"rm\",\"in");
    std::fs::write(&log, &bytes).unwrap();

    let mut store = reopen(dir.path());
    assert!(store.recovery().torn_segment_bytes > 0);
    assert!(store.recovery().truncated_log);
    assert_intact(&mut store, &files);
    // The store keeps working and stays consistent after the repair.
    let ino = file(&mut store, ROOT_INO, "after");
    store.write(ino, 0, b"fine").unwrap();
    store.close().unwrap();
    let mut store = reopen(dir.path());
    assert!(store.recovery().clean);
    assert_eq!(read_all(&mut store, ino), b"fine");
    assert_intact(&mut store, &files);
}

#[test]
fn blocks_lost_in_a_power_cut_are_reported_not_served_as_garbage() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 2);
    let seg = seg_path(&dir.path().join("store"), 1);
    let durable = std::fs::metadata(&seg).unwrap().len();
    let ino = file(&mut store, ROOT_INO, "unsynced");
    store.write(ino, 0, &content(55, 2 * BS as usize)).unwrap();
    store.flush_inode(ino).unwrap();
    store.commit().unwrap(); // reached the page cache, never fsynced
    drop(store);
    // The power cut: the segment tail never hit the disk although the index remembers it.
    std::fs::OpenOptions::new().write(true).open(&seg).unwrap().set_len(durable).unwrap();

    let mut store = reopen(dir.path());
    let report = store.recovery().clone();
    assert!(report.lost_data());
    assert_eq!(report.damaged_inodes, vec![ino]);
    assert!(read_all(&mut store, ino).iter().all(|b| *b == 0), "lost ranges read as zeros");
    assert_intact(&mut store, &files);
}

#[test]
fn a_flipped_bit_is_detected_and_attributed_to_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 3);
    store.close().unwrap();
    let seg = seg_path(&dir.path().join("store"), 1);
    let mut bytes = std::fs::read(&seg).unwrap();
    bytes[100] ^= 0x01; // inside the first block's payload
    std::fs::write(&seg, &bytes).unwrap();

    let mut store = reopen(dir.path());
    let report = store.verify(&mut |_, _| Ok(())).unwrap();
    assert_eq!(report.damaged_blocks.len(), 1);
    assert_eq!(report.damaged_files.len(), 1, "exactly one file uses the damaged block");
    // Files are flushed in no particular order, so find out which one was hit.
    let hit: usize = report.damaged_files[0].trim_start_matches("file-").parse().unwrap();
    let size = files[hit].1.len();
    assert!(store.read(files[hit].0, 0, size).is_err(), "damaged data is an error, never silently wrong");
    for (i, (ino, data)) in files.iter().enumerate().filter(|(i, _)| *i != hit) {
        assert_eq!(&read_all(&mut store, *ino), data, "file-{i} is unaffected");
    }
}

#[test]
fn garbage_collection_reclaims_space_and_never_loses_live_blocks() {
    let dir = tempfile::tempdir().unwrap();
    let small_segments =
        StoreOptions { segment_size: 256 * 1024, compression: Settings { codec: Codec::None, level: 1, min_gain_percent: 5 }, ..opts() };
    let mut store = Store::create(&dir.path().join("store"), small_segments).unwrap();
    let mut files = populate(&mut store, 12);
    let before = store.stats().unwrap();
    // Delete two files out of three: most segments become mostly garbage.
    let mut kept = Vec::new();
    for (i, entry) in files.drain(..).enumerate() {
        if i % 3 == 0 {
            kept.push(entry);
        } else {
            store.unlink(ROOT_INO, format!("file-{i}").as_bytes()).unwrap();
        }
    }
    let report = store.gc().unwrap();
    assert!(report.segments_removed > 0 && report.bytes_reclaimed > 0, "{report:?}");
    let after = store.stats().unwrap();
    assert!(after.segment_bytes < before.segment_bytes, "{} -> {}", before.segment_bytes, after.segment_bytes);
    // Which segment each file lands in depends on the order files are flushed, so the exact
    // figure varies from run to run. What always holds: only segments still at least half
    // live are kept, so the garbage left is at most the live data plus the segment being
    // written.
    assert!(
        after.garbage_bytes <= after.stored_bytes + small_segments.segment_size,
        "{} bytes of garbage left for {} live bytes",
        after.garbage_bytes,
        after.stored_bytes
    );
    assert_intact(&mut store, &kept);
    // A crash right after collection still finds every live block.
    drop(store);
    let mut store = Store::open(&dir.path().join("store"), small_segments).unwrap();
    assert_intact(&mut store, &kept);
}

#[test]
fn a_compaction_given_up_half_way_loses_nothing_and_goes_on_later() {
    let dir = tempfile::tempdir().unwrap();
    let options = StoreOptions { segment_size: 1, compression: Settings { codec: Codec::None, level: 1, min_gain_percent: 5 }, ..opts() };
    let mut store = Store::create(&dir.path().join("store"), options).unwrap();
    // One block per segment: more segments than one step takes.
    let mut kept = HashMap::new();
    for i in 0..300u64 {
        let ino = file(&mut store, ROOT_INO, &format!("f{i}"));
        let data = content(i, 3000);
        store.write(ino, 0, &data).unwrap();
        store.flush_inode(ino).unwrap();
        if i % 3 == 0 {
            kept.insert(ino, data);
        } else {
            store.unlink(ROOT_INO, format!("f{i}").as_bytes()).unwrap();
        }
    }
    let segments = |store: &mut Store| store.stats().unwrap().segment_bytes;
    let full = segments(&mut store);
    let mut calls = Vec::new();
    let stopped = store.gc_with(50, &mut |progress| {
        calls.push(*progress);
        if calls.len() == 2 { Err(Error::Cancelled) } else { Ok(()) }
    });
    assert!(matches!(stopped, Err(Error::Cancelled)));
    assert!(calls[0].done_bytes == 0 && calls[1].done_bytes > 0 && calls[1].done_bytes < calls[1].total_bytes, "{calls:?}");
    let part = segments(&mut store);
    assert!(part < full);
    // Killed there, then used, then compacted again.
    drop(store);
    let mut store = Store::open(&dir.path().join("store"), options).unwrap();
    assert!(!store.recovery().lost_data(), "{:?}", store.recovery());
    for (ino, data) in &kept {
        assert_eq!(&read_all(&mut store, *ino), data);
    }
    let mut pass = store.gc_start(50).unwrap();
    assert!(store.gc_step(&mut pass).unwrap());
    // A block given up as garbage comes back to life between two steps.
    let again = file(&mut store, ROOT_INO, "again");
    store.write(again, 0, &content(299, 3000)).unwrap();
    store.flush_inode(again).unwrap();
    kept.insert(again, content(299, 3000));
    while store.gc_step(&mut pass).unwrap() {}
    assert!(store.gc_finish(pass).unwrap().segments_removed > 0);
    for (ino, data) in &kept {
        assert_eq!(&read_all(&mut store, *ino), data);
    }
    let stats = store.stats().unwrap();
    assert!(stats.garbage_bytes == 0 && stats.segment_bytes == stats.stored_bytes, "{stats:?}");
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn a_damaged_block_does_not_stop_a_compaction_nor_disappear() {
    let dir = tempfile::tempdir().unwrap();
    let options = StoreOptions { segment_size: 8000, compression: Settings { codec: Codec::None, level: 1, min_gain_percent: 5 }, ..opts() };
    let mut store = Store::create(&dir.path().join("store"), options).unwrap();
    let mut inos = Vec::new();
    for i in 0..30u64 {
        let ino = file(&mut store, ROOT_INO, &format!("f{i}"));
        store.write(ino, 0, &content(i, 3000)).unwrap();
        store.flush_inode(ino).unwrap();
        inos.push(ino);
    }
    // Three blocks a segment, of which one stays.
    for i in (0..30).filter(|i| i % 3 != 0) {
        store.unlink(ROOT_INO, format!("f{i}").as_bytes()).unwrap();
    }
    store.sync().unwrap();
    let path = seg_path(&dir.path().join("store"), 2);
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[500] ^= 0xff;
    std::fs::write(&path, bytes).unwrap();
    assert!(matches!(store.gc(), Err(Error::Integrity(_))));
    assert!(path.exists(), "the damaged block is still there to be reported");
    let stats = store.stats().unwrap();
    assert!(stats.garbage_bytes < 10_000, "the other segments were compacted: {stats:?}");
    assert_eq!(store.verify(&mut |_, _| Ok(())).unwrap().damaged_files, ["f3"]);
    for i in (0..30).step_by(3).filter(|i| *i != 3) {
        assert_eq!(read_all(&mut store, inos[i]), content(i as u64, 3000));
    }
}

/// Forget the index, as a damaged one is: only the log and the segments are left.
fn lose_index(dir: &Path) {
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let _ = std::fs::remove_file(dir.join("store").join(name));
    }
}

#[test]
fn an_index_lost_after_a_compaction_is_rebuilt_whole() {
    let dir = tempfile::tempdir().unwrap();
    let options = StoreOptions { segment_size: 256 * 1024, compression: Settings { codec: Codec::None, level: 1, min_gain_percent: 5 }, ..opts() };
    let mut store = Store::create(&dir.path().join("store"), options).unwrap();
    let gone = populate(&mut store, 8);
    for i in 0..gone.len() {
        store.unlink(ROOT_INO, format!("file-{i}").as_bytes()).unwrap();
    }
    // Written after the files whose blocks go away: later in the log than their records.
    let late = file(&mut store, ROOT_INO, "late");
    let data = content(77, 5 * BS as usize);
    store.write(late, 0, &data).unwrap();
    assert!(store.gc().unwrap().segments_removed > 0);
    store.close().unwrap();
    lose_index(dir.path());
    let mut store = Store::open(&dir.path().join("store"), options).unwrap();
    assert_eq!(store.recovery().lost_blocks, 0, "{:?}", store.recovery());
    assert!(!store.recovery().truncated_log, "{:?}", store.recovery());
    assert_eq!(store.lookup(ROOT_INO, b"late").expect("the late file").ino, late);
    assert_eq!(read_all(&mut store, late), data);
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

/// Slimmy 0.7.0 and older compacted without rewriting the log, which then names blocks that no
/// segment holds. Those stores must come back whole too.
#[test]
fn a_log_naming_removed_blocks_is_replayed_to_its_end() {
    let dir = tempfile::tempdir().unwrap();
    let options = StoreOptions { segment_size: 1, ..opts() };
    let mut store = Store::create(&dir.path().join("store"), options).unwrap();
    let old = file(&mut store, ROOT_INO, "old");
    store.write(old, 0, &content(1, 1000)).unwrap();
    store.sync().unwrap();
    store.unlink(ROOT_INO, b"old").unwrap();
    let kept = file(&mut store, ROOT_INO, "kept");
    store.write(kept, 0, &content(2, 1000)).unwrap();
    store.sync().unwrap();
    let hurt = file(&mut store, ROOT_INO, "hurt");
    store.write(hurt, 0, &content(3, 1000)).unwrap();
    store.close().unwrap();
    lose_index(dir.path());
    // One block per segment, in the order written.
    std::fs::remove_file(seg_path(&dir.path().join("store"), 1)).unwrap();
    let mut store = Store::open(&dir.path().join("store"), options).unwrap();
    assert!(!store.recovery().truncated_log && !store.recovery().lost_data(), "{:?}", store.recovery());
    assert_eq!(read_all(&mut store, kept), content(2, 1000));
    assert_eq!(read_all(&mut store, hurt), content(3, 1000));
    store.close().unwrap();

    // A block that a file still uses is reported, and costs that file only.
    lose_index(dir.path());
    std::fs::remove_file(seg_path(&dir.path().join("store"), 2)).unwrap();
    let mut store = Store::open(&dir.path().join("store"), options).unwrap();
    assert_eq!((store.recovery().lost_blocks, store.recovery().damaged_inodes.as_slice()), (1, &[kept][..]));
    assert_eq!(read_all(&mut store, kept), vec![0; 1000]);
    assert_eq!(read_all(&mut store, hurt), content(3, 1000));
}

/// Total size of the store's metadata log.
fn log_bytes(dir: &Path) -> u64 {
    std::fs::read_dir(dir.join("store").join("log")).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum()
}

#[test]
fn a_store_that_did_not_change_is_not_written_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let (a, b) = (file(&mut store, ROOT_INO, "a"), file(&mut store, ROOT_INO, "b"));
    store.sync().unwrap();
    let wakes = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    let counter = wakes.clone();
    store.on_change(Box::new(move || {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }));
    let woken = || wakes.load(std::sync::atomic::Ordering::Relaxed);

    let size = log_bytes(dir.path());
    store.sync().unwrap();
    store.fsync(a).unwrap();
    store.read(a, 0, 10).unwrap();
    store.tick().unwrap();
    assert_eq!((log_bytes(dir.path()), woken()), (size, 0));

    // A write that only sits in memory counts, once, until everything is durable.
    store.open_file(a).unwrap();
    store.open_file(b).unwrap();
    store.write(a, 0, b"in a").unwrap();
    store.write(b, 0, b"in b").unwrap();
    assert_eq!(woken(), 1);
    store.fsync(a).unwrap();
    let after_a = log_bytes(dir.path());
    assert!(after_a > size);
    store.sync().unwrap();
    assert!(log_bytes(dir.path()) > after_a, "b was still in memory only");
    assert_eq!(woken(), 1);
    store.unlink(ROOT_INO, b"a").unwrap();
    assert_eq!(woken(), 2);
}

#[test]
fn a_log_checkpoint_preserves_the_tree() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = new_store(dir.path());
    let files = populate(&mut store, 4);
    let ino = files[0].0;
    store.setxattr(ino, b"user.k", b"v", false, false).unwrap();
    store.link(ino, ROOT_INO, b"alias").unwrap();
    store.checkpoint_log().unwrap();
    let after = file(&mut store, ROOT_INO, "after-checkpoint");
    store.write(after, 0, b"tail").unwrap();
    store.close().unwrap();
    // Rebuild purely from the checkpointed log.
    let _ = std::fs::remove_file(dir.path().join("store/index.db"));
    let _ = std::fs::remove_file(dir.path().join("store/index.db-wal"));
    let mut store = reopen(dir.path());
    assert_intact(&mut store, &files);
    assert_eq!(store.getattr(ino).unwrap().nlink, 2);
    assert_eq!(store.lookup(ROOT_INO, b"alias").unwrap().ino, ino);
    assert_eq!(store.getxattr(ino, b"user.k").unwrap(), b"v");
    assert_eq!(read_all(&mut store, after), b"tail");
}

#[test]
fn a_store_cannot_be_opened_twice() {
    let dir = tempfile::tempdir().unwrap();
    let store = new_store(dir.path());
    assert!(matches!(Store::open(&dir.path().join("store"), opts()), Err(slimmy_core::Error::Busy(_))));
    drop(store);
    assert!(Store::open(&dir.path().join("store"), opts()).is_ok());
}

// ---------------------------------------------------------------------------------------------
// Model-based testing: random operation sequences against a plain in-memory model
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Action {
    Write { file: usize, offset: u64, len: usize, seed: u64 },
    Truncate { file: usize, size: u64 },
    Flush { file: usize },
    Sync,
    Compact,
    LoseIndex,
    Crash,
    Reopen,
    Rename { from: usize, to: usize },
    Delete { file: usize },
}

fn action() -> impl Strategy<Value = Action> {
    let file = 0usize..4;
    prop_oneof![
        6 => (file.clone(), 0u64..300_000, 1usize..90_000, any::<u64>()).prop_map(|(file, offset, len, seed)| Action::Write { file, offset, len, seed }),
        2 => (file.clone(), 0u64..300_000).prop_map(|(file, size)| Action::Truncate { file, size }),
        2 => file.clone().prop_map(|file| Action::Flush { file }),
        1 => Just(Action::Sync),
        1 => Just(Action::Compact),
        1 => Just(Action::LoseIndex),
        1 => Just(Action::Crash),
        1 => Just(Action::Reopen),
        1 => (file.clone(), 0usize..4).prop_map(|(from, to)| Action::Rename { from, to }),
        1 => file.prop_map(|file| Action::Delete { file }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    /// Whatever the sequence, synced state always survives, and the live view always matches
    /// the model.
    #[test]
    fn random_operations_match_the_model(actions in proptest::collection::vec(action(), 1..40)) {
        let dir = tempfile::tempdir().unwrap();
        // Small segments, so that compaction has some to remove.
        let options = StoreOptions { segment_size: 32 * 1024, ..opts() };
        let reopen = |dir: &Path| Store::open(&dir.join("store"), options).unwrap();
        let mut store = Store::create(&dir.path().join("store"), options).unwrap();
        // name index -> content, as currently visible and as of the last sync.
        let mut live: HashMap<usize, Vec<u8>> = HashMap::new();
        let mut durable: HashMap<usize, Vec<u8>> = HashMap::new();
        let name = |i: usize| format!("f{i}").into_bytes();

        for action in actions {
            match action {
                Action::Write { file, offset, len, seed } => {
                    let ino = match store.lookup(ROOT_INO, &name(file)) {
                        Ok(attr) => attr.ino,
                        Err(_) => store.mknod(ROOT_INO, &name(file), Kind::File, 0o644, 0, 0, 0, None).unwrap().ino,
                    };
                    let data = content(seed, len);
                    store.write(ino, offset, &data).unwrap();
                    let model = live.entry(file).or_default();
                    if model.len() < offset as usize + len {
                        model.resize(offset as usize + len, 0);
                    }
                    model[offset as usize..offset as usize + len].copy_from_slice(&data);
                }
                Action::Truncate { file, size } => {
                    if let Ok(attr) = store.lookup(ROOT_INO, &name(file)) {
                        store.setattr(attr.ino, SetAttr { size: Some(size), ..Default::default() }).unwrap();
                        live.entry(file).or_default().resize(size as usize, 0);
                    }
                }
                Action::Flush { file } => {
                    if let Ok(attr) = store.lookup(ROOT_INO, &name(file)) {
                        store.flush_inode(attr.ino).unwrap();
                    }
                }
                Action::Sync => {
                    store.sync().unwrap();
                    durable = live.clone();
                }
                Action::Compact => {
                    store.gc().unwrap();
                    durable = live.clone();
                }
                Action::LoseIndex => {
                    store.close().unwrap();
                    lose_index(dir.path());
                    store = reopen(dir.path());
                    prop_assert!(!store.recovery().truncated_log && !store.recovery().lost_data(), "{:?}", store.recovery());
                    durable = live.clone();
                }
                Action::Crash => {
                    drop(store);
                    store = reopen(dir.path());
                    // Everything synced is there; unsynced changes may or may not be, but every
                    // file must be readable and structurally sound.
                    let report = store.verify(&mut |_, _| Ok(())).unwrap();
                    prop_assert!(report.is_ok(), "{:?}", report);
                    let mut recovered = HashMap::new();
                    for i in 0..4 {
                        if let Ok(attr) = store.lookup(ROOT_INO, &name(i)) {
                            let data = read_all(&mut store, attr.ino);
                            prop_assert_eq!(data.len() as u64, attr.size);
                            recovered.insert(i, data);
                        }
                    }
                    for (i, data) in &durable {
                        if live.get(i) == Some(data) {
                            prop_assert_eq!(recovered.get(i), Some(data), "synced and untouched since: file {}", i);
                        }
                    }
                    live = recovered;
                    store.sync().unwrap();
                    durable = live.clone();
                }
                Action::Reopen => {
                    store.close().unwrap();
                    store = reopen(dir.path());
                    prop_assert!(store.recovery().clean);
                    durable = live.clone();
                }
                Action::Rename { from, to } => {
                    if from != to && store.lookup(ROOT_INO, &name(from)).is_ok() {
                        store.rename(ROOT_INO, &name(from), ROOT_INO, &name(to), false, false).unwrap();
                        let moved = live.remove(&from).unwrap_or_default();
                        live.insert(to, moved);
                    }
                }
                Action::Delete { file } => {
                    if store.lookup(ROOT_INO, &name(file)).is_ok() {
                        store.unlink(ROOT_INO, &name(file)).unwrap();
                        live.remove(&file);
                    }
                }
            }
            for (i, expected) in &live {
                let attr = store.lookup(ROOT_INO, &name(*i)).unwrap();
                prop_assert_eq!(attr.size, expected.len() as u64, "size of file {}", i);
                let actual = read_all(&mut store, attr.ino);
                prop_assert!(actual == *expected, "content of file {} differs", i);
            }
        }
        store.close().unwrap();
        let mut store = reopen(dir.path());
        for (i, expected) in &live {
            let attr = store.lookup(ROOT_INO, &name(*i)).unwrap();
            prop_assert!(read_all(&mut store, attr.ino) == *expected, "content of file {} after reopen", i);
        }
        let report = store.verify(&mut |_, _| Ok(())).unwrap();
        prop_assert!(report.is_ok(), "{:?}", report);
    }
}
