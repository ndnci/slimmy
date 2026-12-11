#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The rescue tool against real stores written by the storage crate, with the index removed.

use slimmy_rescue::{Snapshot, locate};
use slimmy_storage::format::{CHUNK_HEADER, log_path, seg_path};
use slimmy_storage::transfer::import_tree;
use slimmy_storage::{Store, StoreOptions};
use std::collections::BTreeMap;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

fn pattern(len: usize, seed: u32) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2_654_435_761).max(1);
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        })
        .collect()
}

/// A tree exercising what a project directory may contain.
fn source(root: &Path) -> bool {
    std::fs::create_dir_all(root.join("src/deep/er")).unwrap();
    std::fs::create_dir_all(root.join("ro")).unwrap();
    std::fs::write(root.join("src/main.rs"), b"fn main() {}\n").unwrap();
    std::fs::write(root.join("src/deep/er/big.bin"), pattern(700_000, 1)).unwrap();
    // A file with a large run of zeros in the middle, and one that is empty.
    let mut sparse = pattern(10_000, 2);
    sparse.extend(vec![0u8; 400_000]);
    sparse.extend(pattern(10_000, 3));
    std::fs::write(root.join("sparse.dat"), &sparse).unwrap();
    std::fs::write(root.join("empty"), b"").unwrap();
    std::fs::write(root.join("ro/file"), b"read only").unwrap();
    std::os::unix::fs::symlink("src/main.rs", root.join("link")).unwrap();
    std::os::unix::fs::symlink("../nowhere", root.join("src/dangling")).unwrap();
    std::fs::hard_link(root.join("src/main.rs"), root.join("hard")).unwrap();
    let fifo = std::ffi::CString::new(root.join("pipe").as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: the path is NUL-terminated.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o640) }, 0);
    std::fs::set_permissions(root.join("src/main.rs"), std::fs::Permissions::from_mode(0o751)).unwrap();
    std::fs::set_permissions(root.join("ro/file"), std::fs::Permissions::from_mode(0o444)).unwrap();
    std::fs::set_permissions(root.join("ro"), std::fs::Permissions::from_mode(0o555)).unwrap();
    // User attributes are not supported everywhere; only check them where they are.
    set_user_attribute(&root.join("empty"))
}

/// Linux only: the attribute calls and namespaces differ on other systems.
#[cfg(target_os = "linux")]
fn set_user_attribute(path: &Path) -> bool {
    let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let name = std::ffi::CString::new("user.slimmy.test").unwrap();
    // SAFETY: both strings are NUL-terminated and the value is valid for its length.
    unsafe { libc::lsetxattr(path.as_ptr(), name.as_ptr(), b"value".as_ptr().cast(), 5, 0) == 0 }
}

#[cfg(not(target_os = "linux"))]
fn set_user_attribute(_: &Path) -> bool {
    false
}

#[cfg(target_os = "linux")]
fn user_attribute(path: &Path) -> Vec<u8> {
    let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    let name = std::ffi::CString::new("user.slimmy.test").unwrap();
    let mut value = [0u8; 16];
    // SAFETY: both strings are NUL-terminated and the buffer is valid for its length.
    let n = unsafe { libc::lgetxattr(path.as_ptr(), name.as_ptr(), value.as_mut_ptr().cast(), value.len()) };
    value[..n.max(0) as usize].to_vec()
}

#[cfg(not(target_os = "linux"))]
fn user_attribute(_: &Path) -> Vec<u8> {
    Vec::new()
}

/// A container like the engine makes: `ORIGIN.json` plus `store/`, without its index.
fn container(dir: &Path, src: &Path) -> PathBuf {
    let container = dir.join("container");
    let store_dir = container.join("store");
    let mut store = Store::create(&store_dir, StoreOptions::default()).unwrap();
    import_tree(&mut store, src, &mut |_, _| Ok(())).unwrap();
    store.close().unwrap();
    let origin = serde_json::json!({ "version": 1, "id": "abcd", "path": src, "backend": "slimstore-fuse", "created_at": 1, "files": 3 });
    std::fs::write(container.join("ORIGIN.json"), serde_json::to_vec(&origin).unwrap()).unwrap();
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let _ = std::fs::remove_file(store_dir.join(name));
    }
    container
}

#[derive(Debug, PartialEq)]
enum Item {
    File { mode: u32, mtime: (i64, i64), content: Vec<u8> },
    Dir { mode: u32 },
    Link(PathBuf),
    Fifo { mode: u32 },
}

fn describe(root: &Path) -> BTreeMap<PathBuf, Item> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let md = std::fs::symlink_metadata(&path).unwrap();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            let mode = md.mode() & 0o7777;
            let item = if md.is_dir() {
                stack.push(path.clone());
                Item::Dir { mode }
            } else if md.file_type().is_symlink() {
                Item::Link(std::fs::read_link(&path).unwrap())
            } else if md.file_type().is_fifo() {
                Item::Fifo { mode }
            } else {
                Item::File { mode, mtime: (md.mtime(), md.mtime_nsec()), content: std::fs::read(&path).unwrap() }
            };
            out.insert(rel, item);
        }
    }
    out
}

/// Whether the store's lock is free. Another test in this process may be starting a program
/// at the moment the store holds its lock: between `fork` and `exec` the child holds a copy
/// of the descriptor, so the lock can look taken for an instant after the store is closed.
fn released(store: &Path) -> bool {
    (0..50).any(|_| {
        let free = !slimmy_rescue::in_use(store);
        if !free {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        free
    })
}

fn make_writable(root: &Path) {
    let _ = std::fs::set_permissions(root.join("ro"), std::fs::Permissions::from_mode(0o755));
}

/// Whether the filesystem under `dir` leaves a hole where a file was never written, the way
/// extraction skips runs of zeros. Not every filesystem does, whatever the program asks.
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
fn extracts_an_identical_tree_without_the_index() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src-tree");
    let xattrs = source(&src);
    let container = container(tmp.path(), &src);

    let located = locate(&container).unwrap();
    assert_eq!(located.store, container.join("store"));
    assert_eq!(locate(&container.join("store")).unwrap(), located, "a store and its container are the same thing");
    assert_eq!(located.origin.as_ref().unwrap().path, src);
    assert!(located.interrupted.is_none());
    assert!(released(&located.store));

    let mut snapshot = Snapshot::open(&located.store).unwrap();
    let summary = snapshot.summary();
    assert_eq!(summary.blocks_missing, 0);
    assert_eq!(summary.symlinks, 2);
    assert_eq!(summary.files, 6, "main.rs, its hard link, big.bin, sparse.dat, empty and ro/file");
    assert!(snapshot.log.damaged.is_none());

    let dest = tmp.path().join("out");
    let report = snapshot.extract(&dest, None, &mut |_, _| {}).unwrap();
    assert!(report.damaged.is_empty(), "{:?}", report.damaged);
    assert_eq!(report.hardlinks, 1);
    assert_eq!(report.special, 1, "the fifo");
    assert_eq!(describe(&dest), describe(&src));
    let a = std::fs::metadata(dest.join("hard")).unwrap();
    let b = std::fs::metadata(dest.join("src/main.rs")).unwrap();
    assert_eq!((a.dev(), a.ino()), (b.dev(), b.ino()), "hard links stay hard links");
    if makes_holes(tmp.path()) {
        assert!(std::fs::metadata(dest.join("sparse.dat")).unwrap().blocks() * 512 < 420_000, "the run of zeros was not written out as data");
    }
    if xattrs {
        assert_eq!(user_attribute(&dest.join("empty")), b"value");
    }
    let verified = snapshot.verify(&mut |_, _| {}).unwrap();
    assert!(verified.damaged.is_empty());
    assert_eq!(verified.files, 5, "each hard-linked file is read once");
    assert!(!dest.join("index.db").exists() && !container.join("store/index.db").exists(), "the tool never recreates the index");

    // Only a part of the tree.
    let part = tmp.path().join("part");
    snapshot.extract(&part, Some(&slimmy_rescue::components(Path::new("src/deep"))), &mut |_, _| {}).unwrap();
    assert_eq!(std::fs::read(part.join("src/deep/er/big.bin")).unwrap(), pattern(700_000, 1));
    assert!(!part.join("src/main.rs").exists() && !part.join("empty").exists());
    assert!(snapshot.extract(&tmp.path().join("none"), Some(&slimmy_rescue::components(Path::new("nope"))), &mut |_, _| {}).is_err());

    make_writable(&src);
    make_writable(&dest);
}

#[test]
fn damaged_blocks_spoil_only_their_file() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src-tree");
    source(&src);
    let container = container(tmp.path(), &src);
    let store = container.join("store");

    // Find the first block of big.bin and flip a byte of its compressed payload.
    let snapshot = Snapshot::open(&store).unwrap();
    let (_, ino) = snapshot.entries().into_iter().find(|(p, _)| p.last().is_some_and(|n| n == b"big.bin")).unwrap();
    let hash = *snapshot.node(ino).unwrap().blocks.get(&0).unwrap();
    let segment = seg_path(&store, 1);
    let scan = slimmy_storage::segment::scan(&segment, 0, false).unwrap();
    let (offset, _) = scan.records.iter().find(|(_, h)| h.hash == hash).unwrap();
    let mut bytes = std::fs::read(&segment).unwrap();
    bytes[*offset as usize + CHUNK_HEADER + 4] ^= 0x55;
    std::fs::write(&segment, &bytes).unwrap();

    let mut snapshot = Snapshot::open(&store).unwrap();
    let verified = snapshot.verify(&mut |_, _| {}).unwrap();
    assert_eq!(verified.damaged.len(), 1);
    assert_eq!(verified.damaged[0].path, Path::new("src/deep/er/big.bin"));
    assert_eq!(verified.damaged[0].bad_blocks, 1);

    let dest = tmp.path().join("out");
    let report = snapshot.extract(&dest, None, &mut |_, _| {}).unwrap();
    assert_eq!(report.damaged, verified.damaged);
    let big = std::fs::read(dest.join("src/deep/er/big.bin")).unwrap();
    let expected = pattern(700_000, 1);
    assert_eq!(big.len(), expected.len(), "the size is kept");
    let bs = snapshot.block_size() as usize;
    assert!(big[..bs].iter().all(|b| *b == 0), "the unreadable block is zeros");
    assert_eq!(&big[bs..], &expected[bs..], "the rest of the file is intact");
    assert_eq!(std::fs::read(dest.join("sparse.dat")).unwrap().len(), 420_000);

    // The command line reports the damage with the integrity exit status.
    let output = Command::new(env!("CARGO_BIN_EXE_slimmy-rescue")).args(["--lang", "en", "verify"]).arg(&container).output().unwrap();
    assert_eq!(output.status.code(), Some(7), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("big.bin"));
    make_writable(&src);
    make_writable(&dest);
}

#[test]
fn a_damaged_log_gives_the_state_before_the_damage() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src-tree");
    source(&src);
    let container = container(tmp.path(), &src);
    let store = container.join("store");
    let log_ids = slimmy_storage::format::numbered(&slimmy_storage::format::log_dir(&store), "log").unwrap();
    let log = log_path(&store, *log_ids.last().unwrap());
    let mut text = std::fs::read(&log).unwrap();
    text.extend_from_slice(b"0000dead 999999 {\"op\":\"rm\",\"ino\":2}\n");
    std::fs::write(&log, &text).unwrap();

    let mut snapshot = Snapshot::open(&store).unwrap();
    assert!(snapshot.log.damaged.is_some());
    let dest = tmp.path().join("out");
    let report = snapshot.extract(&dest, None, &mut |_, _| {}).unwrap();
    assert!(report.damaged.is_empty());
    assert_eq!(describe(&dest), describe(&src));
    make_writable(&src);
    make_writable(&dest);
}

#[test]
fn refuses_to_overwrite_to_write_into_the_store_or_to_read_a_store_in_use() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src-tree");
    source(&src);
    let container = container(tmp.path(), &src);
    let located = locate(&container).unwrap();
    let mut snapshot = Snapshot::open(&located.store).unwrap();

    let busy = tmp.path().join("busy");
    std::fs::create_dir(&busy).unwrap();
    std::fs::write(busy.join("keep"), b"mine").unwrap();
    assert!(matches!(snapshot.extract(&busy, None, &mut |_, _| {}), Err(slimmy_core::Error::Invalid(_))));
    assert_eq!(std::fs::read(busy.join("keep")).unwrap(), b"mine");

    for inside in [container.join("x"), container.join("store/log/x"), container.join("store/../y/z")] {
        assert!(matches!(slimmy_rescue::check_destination(&located, &inside), Err(slimmy_core::Error::Refused(_))), "{}", inside.display());
    }
    slimmy_rescue::check_destination(&located, &tmp.path().join("elsewhere")).unwrap();

    let open = Store::open(&located.store, StoreOptions::default()).unwrap();
    assert!(slimmy_rescue::in_use(&located.store));
    let output = Command::new(env!("CARGO_BIN_EXE_slimmy-rescue"))
        .args(["--lang", "en", "extract"])
        .arg(&container)
        .arg(tmp.path().join("copy"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(5));
    assert!(!tmp.path().join("copy").exists(), "nothing written while the store is in use");
    drop(open);
    assert!(released(&located.store));
    make_writable(&src);
}

#[test]
fn command_line_finds_describes_and_extracts() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src-tree");
    source(&src);
    let container = container(tmp.path(), &src);
    let bin = env!("CARGO_BIN_EXE_slimmy-rescue");
    let run = |args: &[&std::ffi::OsStr]| {
        let output = Command::new(bin).env_clear().env("HOME", tmp.path()).args(args).output().unwrap();
        (output.status.code(), String::from_utf8_lossy(&output.stdout).into_owned(), String::from_utf8_lossy(&output.stderr).into_owned())
    };
    let os = |s: &str| std::ffi::OsString::from(s);

    let (code, out, _) = run(&[&os("find"), tmp.path().as_os_str()]);
    assert_eq!(code, Some(0));
    assert!(out.contains("abcd") && out.contains(&src.display().to_string()), "{out}");

    let (code, out, _) = run(&[&os("--json"), &os("find"), tmp.path().as_os_str()]);
    assert_eq!(code, Some(0));
    let found: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(found["stores"][0]["origin"]["id"], "abcd");

    let (code, english, _) = run(&[&os("--lang"), &os("en"), &os("info"), container.as_os_str()]);
    assert_eq!(code, Some(0), "{english}");
    let (_, french, _) = run(&[&os("--lang"), &os("fr"), &os("info"), container.as_os_str()]);
    assert_ne!(english, french, "messages are translated");

    let (code, listing, _) = run(&[&os("list"), container.as_os_str()]);
    assert_eq!(code, Some(0));
    assert!(listing.lines().any(|l| l.starts_with("l ") && l.ends_with(" link")), "{listing}");

    let dest = tmp.path().join("restored");
    let (code, out, err) = run(&[&os("--lang"), &os("en"), &os("extract"), container.as_os_str(), dest.as_os_str()]);
    assert_eq!(code, Some(0), "{out}{err}");
    assert!(out.contains("nothing in it changed"), "{out}");
    assert_eq!(describe(&dest), describe(&src));

    let (code, _, err) = run(&[&os("--json"), &os("extract"), container.as_os_str(), dest.as_os_str()]);
    assert_eq!(code, Some(2), "a non-empty destination is an invalid argument");
    assert!(err.contains("\"invalid\""), "{err}");

    let (code, _, _) = run(&[&os("info"), tmp.path().join("nothing").as_os_str()]);
    assert_eq!(code, Some(3));

    let (code, _, _) = run(&[&os("--help")]);
    assert_eq!(code, Some(0));
    make_writable(&src);
    make_writable(&dest);
}

#[test]
fn a_shared_store_lists_its_folders_and_extracts_one_directory_each() {
    let tmp = tempfile::tempdir().unwrap();
    let (one, two) = (tmp.path().join("repo/target"), tmp.path().join("repo-wt/target"));
    for (dir, seed) in [(&one, 1), (&two, 2)] {
        std::fs::create_dir_all(dir.join("debug/deps")).unwrap();
        std::fs::write(dir.join("debug/deps/common.rlib"), pattern(300_000, 7)).unwrap();
        std::fs::write(dir.join("debug/own.bin"), pattern(50_000, seed)).unwrap();
    }
    let group = tmp.path().join("group");
    let store_dir = group.join("store");
    let mut store = Store::create(&store_dir, StoreOptions::default()).unwrap();
    for (id, dir) in [("aaaa", &one), ("bbbb", &two)] {
        let root = slimmy_storage::shared::create_member(&mut store, id, 0, 0).unwrap();
        slimmy_storage::transfer::import_tree_into(&mut store, root, dir, &mut |_, _| Ok(())).unwrap();
        std::fs::create_dir_all(group.join("members").join(id)).unwrap();
        let origin = serde_json::json!({ "version": 1, "id": id, "path": dir, "group": "gggg", "created_at": 1 });
        std::fs::write(group.join("members").join(id).join("ORIGIN.json"), serde_json::to_vec(&origin).unwrap()).unwrap();
    }
    store.close().unwrap();
    for name in ["index.db", "index.db-wal", "index.db-shm"] {
        let _ = std::fs::remove_file(store_dir.join(name));
    }

    let located = locate(&group).unwrap();
    assert_eq!(locate(&store_dir).unwrap(), located);
    assert!(located.origin.is_none());
    assert_eq!(located.members.iter().map(|m| (m.id.as_str(), m.path.clone())).collect::<Vec<_>>(), [("aaaa", one.clone()), ("bbbb", two.clone())]);

    let mut snapshot = Snapshot::open(&located.store).unwrap();
    let dest = tmp.path().join("out");
    let report = snapshot.extract(&dest, None, &mut |_, _| {}).unwrap();
    assert!(report.damaged.is_empty(), "{:?}", report.damaged);
    assert_eq!(describe(&dest.join("aaaa")), describe(&one));
    assert_eq!(describe(&dest.join("bbbb")), describe(&two));
    let only = tmp.path().join("only");
    snapshot.extract(&only, Some(&slimmy_rescue::components(Path::new("bbbb"))), &mut |_, _| {}).unwrap();
    assert_eq!(describe(&only.join("bbbb")), describe(&two));
    assert!(!only.join("aaaa").exists());
}

#[test]
fn every_rescue_message_exists() {
    let source = include_str!("../src/main.rs");
    let i18n = slimmy_i18n::I18n::new("en");
    let mut checked = 0;
    for piece in source.split('"').skip(1).step_by(2) {
        if (piece.starts_with("rescue-") || piece.starts_with("count-") || piece.starts_with("label-") || piece.starts_with("hint-"))
            && !piece.ends_with('-')
            && piece.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        {
            assert!(i18n.has(piece), "missing message {piece}");
            checked += 1;
        }
    }
    assert!(checked > 20);
}
