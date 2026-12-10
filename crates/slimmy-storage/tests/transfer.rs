#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Importing a real directory tree into a store and exporting it back, byte for byte.

use slimmy_storage::format::ROOT_INO;
use slimmy_storage::transfer::{compare_tree, export_tree, import_tree};
use slimmy_storage::{Store, StoreOptions};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::Path;

fn opts() -> StoreOptions {
    StoreOptions { block_size: 64 * 1024, ..Default::default() }
}

fn build_tree(root: &Path) {
    std::fs::create_dir_all(root.join("src/deep/er")).unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {}\n".repeat(5000)).unwrap();
    std::fs::write(root.join("src/deep/er/empty"), b"").unwrap();
    std::fs::write(root.join("run.sh"), b"#!/bin/sh\necho hi\n").unwrap();
    std::fs::set_permissions(root.join("run.sh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(root.join("secret"), b"k").unwrap();
    std::fs::set_permissions(root.join("secret"), std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::hard_link(root.join("src/main.rs"), root.join("src/deep/hardlink.rs")).unwrap();
    symlink("../run.sh", root.join("src/link")).unwrap();
    symlink("/nonexistent/dangling", root.join("dangling")).unwrap();
    // Non-UTF-8 file name, where the filesystem allows one (APFS and HFS+ require UTF-8).
    if cfg!(not(target_os = "macos")) {
        let odd = std::ffi::OsStr::from_bytes(&[b'n', 0xff, 0xfe]);
        std::fs::write(root.join(odd), b"odd name").unwrap();
    }
    // A sparse file: 1 MiB of nothing, then data.
    let sparse = std::fs::File::create(root.join("sparse.bin")).unwrap();
    sparse.set_len(1 << 20).unwrap();
    std::os::unix::fs::FileExt::write_all_at(&sparse, b"tail", (1 << 20) - 4).unwrap();
    // Binary content that does not compress, spanning several blocks.
    let mut state = 12345u64;
    let noise: Vec<u8> = (0..300_000)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as u8
        })
        .collect();
    std::fs::write(root.join("noise.bin"), &noise).unwrap();
    // A read-only directory with content.
    std::fs::create_dir(root.join("readonly")).unwrap();
    std::fs::write(root.join("readonly/inside"), b"x").unwrap();
    std::fs::set_permissions(root.join("readonly"), std::fs::Permissions::from_mode(0o555)).unwrap();
    // Old timestamps must survive.
    let old = std::fs::File::open(root.join("secret")).unwrap();
    old.set_modified(std::time::UNIX_EPOCH + std::time::Duration::new(1_000_000_000, 123_456_789)).unwrap();
}

use std::os::unix::ffi::OsStrExt;

fn make_writable(root: &Path) {
    let _ = std::fs::set_permissions(root.join("readonly"), std::fs::Permissions::from_mode(0o755));
}

/// Whether the filesystem under `dir` leaves a hole where a file was never written, the way
/// export skips runs of zeros. Not every filesystem does, whatever the program asks.
fn makes_holes(dir: &Path) -> bool {
    let probe = dir.join("hole-probe");
    let file = std::fs::File::create(&probe).unwrap();
    std::os::unix::fs::FileExt::write_all_at(&file, b"end", 1 << 20).unwrap();
    file.sync_all().unwrap();
    let sparse = std::fs::metadata(&probe).unwrap().blocks() * 512 < 1 << 19;
    std::fs::remove_file(&probe).unwrap();
    sparse
}

#[test]
fn import_then_export_reproduces_the_tree_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    build_tree(&source);

    let mut store = Store::create(&dir.path().join("store"), opts()).unwrap();
    let imported = import_tree(&mut store, &source, &mut |_, _| Ok(())).unwrap();
    assert_eq!(imported.hardlinks, 1);
    assert_eq!(imported.symlinks, 2);
    assert!(imported.files >= 7);
    assert_eq!(compare_tree(&mut store, &source, &mut |_, _| Ok(())).unwrap(), Vec::<String>::new());
    let stats = store.stats().unwrap();
    assert!(stats.stored_bytes < stats.logical_bytes / 2, "sparse and repetitive content shrinks: {stats:?}");
    store.close().unwrap();

    let mut store = Store::open(&dir.path().join("store"), opts()).unwrap();
    let restored = dir.path().join("restored");
    let exported = export_tree(&mut store, &restored, &mut |_, _| Ok(())).unwrap();
    assert!(exported.warnings.is_empty(), "{:?}", exported.warnings);
    assert_eq!(compare_tree(&mut store, &restored, &mut |_, _| Ok(())).unwrap(), Vec::<String>::new());

    // Spot checks straight on the restored files, independent of compare_tree.
    assert_eq!(std::fs::read(restored.join("src/main.rs")).unwrap(), std::fs::read(source.join("src/main.rs")).unwrap());
    assert_eq!(std::fs::read(restored.join("noise.bin")).unwrap(), std::fs::read(source.join("noise.bin")).unwrap());
    let a = std::fs::metadata(restored.join("src/main.rs")).unwrap();
    let b = std::fs::metadata(restored.join("src/deep/hardlink.rs")).unwrap();
    assert_eq!(a.ino(), b.ino(), "hard links are restored as hard links");
    assert_eq!(std::fs::read_link(restored.join("dangling")).unwrap(), Path::new("/nonexistent/dangling"));
    assert_eq!(std::fs::metadata(restored.join("run.sh")).unwrap().mode() & 0o7777, 0o755);
    assert_eq!(std::fs::metadata(restored.join("readonly")).unwrap().mode() & 0o7777, 0o555);
    let secret = std::fs::metadata(restored.join("secret")).unwrap();
    assert_eq!((secret.mtime(), secret.mtime_nsec()), (1_000_000_000, 123_456_789));
    let sparse = std::fs::metadata(restored.join("sparse.bin")).unwrap();
    assert_eq!(sparse.len(), 1 << 20);
    if makes_holes(restored.parent().unwrap()) {
        assert!(sparse.blocks() * 512 < 1 << 19, "the hole is still a hole");
    }
    make_writable(&source);
    make_writable(&restored);
}

#[test]
fn compare_notices_every_kind_of_difference() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    build_tree(&source);
    let mut store = Store::create(&dir.path().join("store"), opts()).unwrap();
    import_tree(&mut store, &source, &mut |_, _| Ok(())).unwrap();

    // Same size, same mtime, one byte changed: only a content comparison can see it.
    let target = source.join("noise.bin");
    let md = std::fs::metadata(&target).unwrap();
    let mut bytes = std::fs::read(&target).unwrap();
    bytes[150_000] ^= 1;
    std::fs::write(&target, &bytes).unwrap();
    std::fs::File::open(&target).unwrap().set_modified(md.modified().unwrap()).unwrap();
    std::fs::set_permissions(source.join("run.sh"), std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::remove_file(source.join("dangling")).unwrap();
    std::fs::write(source.join("src/extra"), b"new").unwrap();

    let diffs = compare_tree(&mut store, &source, &mut |_, _| Ok(())).unwrap();
    let has = |needle: &str| diffs.iter().any(|d| d.contains(needle));
    assert!(has("noise.bin: content differs"), "{diffs:?}");
    assert!(has("run.sh: mode differs"), "{diffs:?}");
    assert!(has("dangling: missing on disk"), "{diffs:?}");
    assert!(has("src: list of entries differs"), "{diffs:?}");
    make_writable(&source);
}

#[test]
fn import_refuses_a_non_empty_store_and_export_a_non_empty_directory() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("a"), b"a").unwrap();
    let mut store = Store::create(&dir.path().join("store"), opts()).unwrap();
    import_tree(&mut store, &source, &mut |_, _| Ok(())).unwrap();
    assert!(import_tree(&mut store, &source, &mut |_, _| Ok(())).is_err());
    assert!(export_tree(&mut store, &source, &mut |_, _| Ok(())).is_err());
    assert_eq!(store.list(ROOT_INO).unwrap().len(), 1);
}

#[test]
fn a_cancelled_import_stops_and_reports_it() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source");
    std::fs::create_dir(&source).unwrap();
    for i in 0..20 {
        std::fs::write(source.join(format!("f{i}")), vec![i as u8; 10_000]).unwrap();
    }
    let mut store = Store::create(&dir.path().join("store"), opts()).unwrap();
    let mut seen = 0;
    let result = import_tree(&mut store, &source, &mut |_, _| {
        seen += 1;
        if seen == 5 { Err(slimmy_core::Error::Cancelled) } else { Ok(()) }
    });
    assert!(matches!(result, Err(slimmy_core::Error::Cancelled)));
    assert!(source.join("f19").exists(), "the source is never touched");
}
