#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Importing a real directory tree into a store and exporting it back, byte for byte.

use slimmy_storage::format::ROOT_INO;
use slimmy_storage::transfer::{Batch, check_movable, compare_tree, drain_tree, export_tree, import_tree};
use slimmy_storage::{Store, StoreOptions};
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};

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

/// A copy of `src` with everything a store keeps (modes, times, hard links), as the reference
/// a drained store is compared with once the original files are gone.
fn reference(src: &Path, dst: &Path) {
    let status = std::process::Command::new("cp").arg("-a").arg(src).arg(dst).status().unwrap();
    assert!(status.success(), "cp -a");
    // BSD `cp -a` (macOS) copies each name of a hard-linked file apart: link them again.
    let mut first: std::collections::HashMap<(u64, u64), PathBuf> = std::collections::HashMap::new();
    let mut stack = vec![src.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let md = entry.metadata().unwrap();
            if md.is_dir() {
                stack.push(entry.path());
            } else if md.is_file() && md.nlink() > 1 {
                let copy = dst.join(entry.path().strip_prefix(src).unwrap());
                match first.get(&(md.dev(), md.ino())) {
                    Some(target) if std::fs::metadata(target).unwrap().ino() != std::fs::metadata(&copy).unwrap().ino() => {
                        std::fs::remove_file(&copy).unwrap();
                        std::fs::hard_link(target, &copy).unwrap();
                        // Relinking touched the directory: give it its time back.
                        let parent = copy.parent().unwrap();
                        let when = std::fs::metadata(entry.path().parent().unwrap()).unwrap().modified().unwrap();
                        std::fs::File::open(parent).unwrap().set_modified(when).unwrap();
                    }
                    Some(_) => {}
                    None => {
                        first.insert((md.dev(), md.ino()), copy);
                    }
                }
            }
        }
    }
}

fn files_left(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let ft = entry.file_type().unwrap();
            if ft.is_dir() {
                stack.push(entry.path());
            } else if ft.is_file() {
                out.push(entry.path().display().to_string());
            }
        }
    }
    out
}

#[test]
fn a_drained_tree_ends_up_whole_in_the_store_and_gone_from_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    build_tree(&src);
    let original = tmp.path().join("original");
    reference(&src, &original);
    check_movable(&src).unwrap();

    let mut store = Store::create(&tmp.path().join("store"), opts()).unwrap();
    let mut checks = 0;
    // Tiny batches: every file goes through several copy, sync, compare, delete rounds.
    let report = drain_tree(
        &mut store,
        &src,
        &tmp.path().join("times.json"),
        Batch { bytes: 64 << 10, files: 3 },
        &mut |_| {
            checks += 1;
            Ok(())
        },
        &mut |_, _| Ok(()),
    )
    .unwrap();
    assert!(checks > 2, "free space is checked before every batch");
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert!(files_left(&src).is_empty(), "every file left the directory: {:?}", files_left(&src));
    assert_eq!(std::fs::metadata(src.join("readonly")).unwrap().permissions().mode() & 0o777, 0o555, "modes are given back");
    let diffs = compare_tree(&mut store, &original, &mut |_, _| Ok(())).unwrap();
    assert!(diffs.is_empty(), "the store is the original tree: {diffs:?}");
    store.close().unwrap();

    // And it comes back out identical.
    let mut store = Store::open(&tmp.path().join("store"), opts()).unwrap();
    let back = tmp.path().join("back");
    export_tree(&mut store, &back, &mut |_, _| Ok(())).unwrap();
    let diffs = compare_tree(&mut store, &back, &mut |_, _| Ok(())).unwrap();
    assert!(diffs.is_empty(), "{diffs:?}");
    make_writable(&src);
    make_writable(&original);
    make_writable(&back);
}

#[test]
fn an_interrupted_drain_loses_nothing_and_finishes_when_run_again() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    build_tree(&src);
    let original = tmp.path().join("original");
    reference(&src, &original);
    let dir = tmp.path().join("store");
    let mut store = Store::create(&dir, opts()).unwrap();
    let mut seen = 0;
    let stopped = drain_tree(&mut store, &src, &tmp.path().join("times.json"), Batch { bytes: 1 << 20, files: 2 }, &mut |_| Ok(()), &mut |_, _| {
        seen += 1;
        if seen == 9 { Err(slimmy_core::Error::Cancelled) } else { Ok(()) }
    });
    assert!(matches!(stopped, Err(slimmy_core::Error::Cancelled)));
    let moved_already = files_left(&original).len() - files_left(&src).len();
    assert!(moved_already > 0, "the first batch had already moved");
    // A crash: the store is dropped without being closed, then opened again.
    drop(store);

    // Every file is, at this point, either still on disk or in the store.
    let mut store = Store::open(&dir, opts()).unwrap();
    for name in ["noise.bin", "run.sh", "secret", "sparse.bin", "src/main.rs"] {
        let on_disk = src.join(name).exists();
        let mut ino = ROOT_INO;
        let mut in_store = true;
        for part in name.split('/') {
            match store.lookup(ino, part.as_bytes()) {
                Ok(attr) => ino = attr.ino,
                Err(_) => {
                    in_store = false;
                    break;
                }
            }
        }
        assert!(on_disk || in_store, "{name} is somewhere");
    }

    let report = drain_tree(&mut store, &src, &tmp.path().join("times.json"), Batch::default(), &mut |_| Ok(()), &mut |_, _| Ok(())).unwrap();
    assert!(files_left(&src).is_empty());
    let diffs: Vec<String> = compare_tree(&mut store, &original, &mut |_, _| Ok(()))
        .unwrap()
        .into_iter()
        // Allowed, and announced: hard links split by the interruption.
        .filter(|d| !(d.ends_with("hard-link structure differs") && !report.warnings.is_empty()))
        .collect();
    assert!(diffs.is_empty(), "{diffs:?}");
    make_writable(&src);
    make_writable(&original);
}

#[test]
fn a_tree_that_cannot_be_read_is_refused_before_anything_moves() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    std::fs::create_dir_all(src.join("closed")).unwrap();
    std::fs::write(src.join("closed/file"), b"x").unwrap();
    std::fs::write(src.join("fine"), b"x").unwrap();
    std::fs::set_permissions(src.join("closed"), std::fs::Permissions::from_mode(0o000)).unwrap();
    // Root reads everything: nothing to check then.
    let refused = check_movable(&src);
    std::fs::set_permissions(src.join("closed"), std::fs::Permissions::from_mode(0o755)).unwrap();
    if slimmy_platform::current_uid() != 0 {
        assert!(matches!(refused, Err(slimmy_core::Error::PermissionDenied(_))), "{refused:?}");
    }
    assert!(src.join("fine").exists() && src.join("closed/file").exists(), "nothing was touched");
}

#[test]
fn a_write_protected_directory_of_this_user_can_still_be_moved() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    std::fs::create_dir_all(src.join("locked")).unwrap();
    std::fs::write(src.join("locked/file"), b"x").unwrap();
    std::fs::set_permissions(src.join("locked"), std::fs::Permissions::from_mode(0o555)).unwrap();
    let checked = check_movable(&src);
    std::fs::set_permissions(src.join("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
    checked.unwrap();
}

#[test]
fn a_directory_of_another_user_that_cannot_be_emptied_is_refused() {
    // Needs a directory owned by someone else: /proc/1 style trees are virtual, so look for a
    // real one the system already has, owned by root and closed to writing (`/usr` always is).
    if slimmy_platform::current_uid() == 0 {
        return;
    }
    let usr = std::path::Path::new("/usr/share");
    let Ok(md) = std::fs::symlink_metadata(usr) else { return };
    use std::os::unix::fs::MetadataExt;
    if md.uid() != 0 {
        return;
    }
    // Some hosts (CI runner images among them) open /usr/share to their user: nothing to test there.
    let c = std::ffi::CString::new("/usr/share").unwrap();
    // SAFETY: the path is NUL-terminated.
    if unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0 {
        return;
    }
    // Read only: check_movable never writes.
    match check_movable(usr) {
        Err(slimmy_core::Error::PermissionDenied(message)) => {
            assert!(message.contains("cannot be read") || message.contains("belongs to"), "{message}")
        }
        other => panic!("{other:?}"),
    }
}
