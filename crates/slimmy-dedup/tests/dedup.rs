#![allow(clippy::unwrap_used, clippy::expect_used)]

use slimmy_core::progress::{CancelToken, NoProgress};
use slimmy_dedup::{Candidate, FindOptions, SkipReason, find, merge, storage_classes};
use slimmy_platform::fsmeta::FileMeta;
use std::path::{Path, PathBuf};

fn candidate(path: &Path) -> Candidate {
    let md = FileMeta::of(path).unwrap();
    Candidate { path: path.to_path_buf(), id: md.id, size: md.logical, physical: md.physical, uid: md.uid, mtime: md.mtime, domain: 0 }
}

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i as u64).wrapping_mul(2654435761).wrapping_add(seed as u64 * 97) as u8).collect()
}

fn write(dir: &Path, name: &str, data: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, data).unwrap();
    path
}

fn options() -> FindOptions {
    FindOptions { min_size: 1024, partial_bytes: 4096, workers: 3 }
}

fn names(files: &[Candidate]) -> Vec<String> {
    let mut names: Vec<String> = files.iter().map(|c| c.path.file_name().unwrap().to_string_lossy().to_string()).collect();
    names.sort();
    names
}

#[test]
fn identical_files_are_grouped_and_lookalikes_are_not() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let big = bytes(1, 300_000);
    // Same size, same first and last blocks, different middle: only the full hash tells.
    let mut lookalike = big.clone();
    lookalike[150_000] ^= 0xff;
    let paths = [
        write(dir, "a.bin", &big),
        write(dir, "b.bin", &big),
        write(dir, "c.bin", &big),
        write(dir, "lookalike.bin", &lookalike),
        write(dir, "other-size.bin", &bytes(1, 300_001)),
        write(dir, "small-1", &bytes(2, 2000)),
        write(dir, "small-2", &bytes(2, 2000)),
        write(dir, "tiny-1", b"same"),
        write(dir, "tiny-2", b"same"),
        write(dir, "unique", &bytes(3, 50_000)),
    ];
    let report = find(paths.iter().map(|p| candidate(p)).collect(), &options(), &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(report.groups.len(), 2);
    assert_eq!(names(&report.groups[0].files), ["a.bin", "b.bin", "c.bin"], "largest saving first");
    assert_eq!(report.groups[0].size, 300_000);
    assert_eq!(report.groups[0].hash_hex(), blake3::hash(&big).to_hex().to_string());
    assert_eq!(names(&report.groups[1].files), ["small-1", "small-2"]);
    assert_eq!((report.unreadable, report.changed), (0, 0));
    // a, b, c and the lookalike survive the partial hash; the two small files skip it.
    assert_eq!(report.files_hashed, 6);
}

#[cfg(unix)]
#[test]
fn names_of_one_inode_are_not_duplicates() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let original = write(dir, "original", &bytes(4, 100_000));
    std::fs::hard_link(&original, dir.join("hardlink")).unwrap();
    let report = find(vec![candidate(&original), candidate(&dir.join("hardlink"))], &options(), &NoProgress, &CancelToken::new()).unwrap();
    assert!(report.groups.is_empty());
    let copy = write(dir, "copy", &bytes(4, 100_000));
    let report =
        find(vec![candidate(&original), candidate(&dir.join("hardlink")), candidate(&copy)], &options(), &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(report.groups.len(), 1);
    assert_eq!(report.groups[0].files.len(), 2, "the inode appears once");
}

#[test]
fn files_of_different_owners_are_never_grouped() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let mine = candidate(&write(dir, "mine", &bytes(5, 80_000)));
    let mut theirs = candidate(&write(dir, "theirs", &bytes(5, 80_000)));
    theirs.uid = mine.uid + 1;
    let report = find(vec![mine, theirs], &options(), &NoProgress, &CancelToken::new()).unwrap();
    assert!(report.groups.is_empty());
}

#[test]
fn files_that_changed_or_vanished_are_dropped_not_trusted() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let data = bytes(6, 120_000);
    let a = candidate(&write(dir, "a", &data));
    let b = candidate(&write(dir, "b", &data));
    let mut stale = candidate(&write(dir, "stale", &data));
    stale.mtime -= 10; // recorded before a later rewrite
    let gone = candidate(&write(dir, "gone", &data));
    std::fs::remove_file(&gone.path).unwrap();
    let report = find(vec![a, b, stale, gone], &options(), &NoProgress, &CancelToken::new()).unwrap();
    assert_eq!(report.groups.len(), 1);
    assert_eq!(names(&report.groups[0].files), ["a", "b"]);
    assert_eq!(report.changed, 1);
    assert_eq!(report.unreadable, 1);
}

#[test]
fn cancellation_stops_the_search() {
    let tmp = tempfile::tempdir().unwrap();
    let data = bytes(7, 200_000);
    let files = (0..4).map(|i| candidate(&write(tmp.path(), &format!("f{i}"), &data))).collect();
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(find(files, &options(), &NoProgress, &cancel).unwrap_err().is_cancelled());
}

#[test]
fn sharing_domains_bound_what_can_be_merged() {
    let tmp = tempfile::tempdir().unwrap();
    let data = bytes(8, 90_000);
    let mut files: Vec<Candidate> = (0..5).map(|i| candidate(&write(tmp.path(), &format!("f{i}"), &data))).collect();
    files[3].domain = 1;
    files[4].domain = 2;
    let report = find(files, &options(), &NoProgress, &CancelToken::new()).unwrap();
    let domains = report.groups[0].by_domain();
    assert_eq!(domains.len(), 1, "a lone copy in its domain has nothing to merge with");
    assert_eq!(domains[0].len(), 3);
}

/// On a filesystem without extent sharing nothing is modified and every file says why.
/// With `SLIMMY_TEST_REFLINK_DIR` pointing at Btrfs or XFS (CI), the merge really happens.
#[test]
fn merging_shares_storage_without_touching_content_or_metadata() {
    let base = std::env::var_os("SLIMMY_TEST_REFLINK_DIR").map(PathBuf::from);
    let tmp = match &base {
        Some(dir) => tempfile::tempdir_in(dir).unwrap(),
        None => tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap(),
    };
    let dir = tmp.path();
    let data = bytes(9, 1 << 20);
    let a = write(dir, "a", &data);
    let b = write(dir, "b", &data);
    let c = write(dir, "c", &data);
    // Flushed while still writable: Windows refuses to flush a file opened for reading.
    for path in [&a, &b, &c] {
        std::fs::OpenOptions::new().write(true).open(path).unwrap().sync_all().unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&b, std::fs::Permissions::from_mode(0o444)).unwrap();
    }
    let before: Vec<FileMeta> = [&a, &b, &c].iter().map(|p| FileMeta::of(p).unwrap()).collect();
    let report = find(vec![candidate(&a), candidate(&b), candidate(&c)], &options(), &NoProgress, &CancelToken::new()).unwrap();
    let group = &report.groups[0];
    assert_eq!(storage_classes(&group.by_domain()[0]).len(), 3, "three independent copies to start with");

    // A file rewritten after hashing must be left alone, whatever the filesystem.
    let mut stale_group = group.clone();
    std::fs::write(&c, bytes(10, 1 << 20)).unwrap();
    let first = merge(&stale_group, &CancelToken::new()).unwrap();
    // Caught by the metadata check, or (same size, same second) by the kernel's own comparison.
    let reason = first.skipped.iter().find(|s| s.path == c).map(|s| s.reason);
    assert!(matches!(reason, Some(SkipReason::Changed | SkipReason::ContentDiffers | SkipReason::Unsupported)), "{first:?}");
    assert_eq!(std::fs::read(&c).unwrap(), bytes(10, 1 << 20));
    stale_group.files.retain(|f| f.path != c);

    // Where extents can be shared, the first pass already merged b; the second finds it done.
    let outcome = merge(&stale_group, &CancelToken::new()).unwrap();
    let merged = first.merged + outcome.merged;
    assert_eq!(std::fs::read(&a).unwrap(), data);
    assert_eq!(std::fs::read(&b).unwrap(), data);
    for (path, old) in [(&a, &before[0]), (&b, &before[1])] {
        let now = FileMeta::of(path).unwrap();
        assert_eq!(
            (now.id, now.logical, now.mtime, now.nlink, now.uid),
            (old.id, old.logical, old.mtime, old.nlink, old.uid),
            "metadata is untouched"
        );
    }
    if merged == 1 {
        assert_eq!(first.bytes_shared + outcome.bytes_shared, 1 << 20);
        if first.merged == 1 {
            assert_eq!(outcome.skipped.iter().map(|s| s.reason).collect::<Vec<_>>(), vec![SkipReason::AlreadyShared], "{outcome:?}");
        }
        let files = stale_group.by_domain();
        assert_eq!(storage_classes(&files[0]).len(), 1, "both files now sit on the same extents");
        // Copy-on-write: writing to one leaves the other intact.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&b, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        std::fs::write(&b, b"changed").unwrap();
        assert_eq!(std::fs::read(&a).unwrap(), data);
        // A second merge of already-shared files does nothing.
        std::fs::write(&b, &data).unwrap();
    } else {
        assert!(base.is_none(), "SLIMMY_TEST_REFLINK_DIR must support extent sharing: {first:?} then {outcome:?}");
        assert_eq!(merged, 0);
        assert_eq!(outcome.skipped.len(), 1);
        assert_eq!(outcome.skipped[0].reason, SkipReason::Unsupported);
        eprintln!("SKIPPED the sharing half: this filesystem cannot share extents");
    }
}
