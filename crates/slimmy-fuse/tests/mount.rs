#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! End-to-end tests of the FUSE backend through the kernel: real mounts, real system calls.
//!
//! They are skipped (and say so) where FUSE mounts are not possible, for example in a container
//! without `/dev/fuse`.

use slimmy_fuse::control::{Client, Request};
use slimmy_fuse::mount::{self, MountRequest, MountState};
use slimmy_storage::shared::{self, MemberStats};
use slimmy_storage::{Store, StoreOptions};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const HELPER: &str = env!("CARGO_BIN_EXE_slimmy-fs");

#[test]
fn guarded_mount_reports_why_it_refused_an_occupied_placeholder() {
    let root = tempfile::tempdir().unwrap();
    let mnt = root.path().join("mount");
    let existing = mnt.join("existing");
    fs::create_dir(&mnt).unwrap();
    fs::write(&existing, b"keep me").unwrap();
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o000)).unwrap();
    let log_file = root.path().join("mount.log");
    fs::write(&log_file, b"slimmy-fs: an error from a previous attempt\n").unwrap();
    let request = MountRequest {
        store: root.path().join("store"),
        mount_point: mnt.clone(),
        log_file: Some(log_file),
        helper: Some(PathBuf::from(HELPER)),
        guard: true,
        ..Default::default()
    };

    let error = mount::start(&request).unwrap_err();
    assert!(matches!(error, slimmy_core::Error::Refused(detail) if detail.contains("mounting there would hide its content")));
    assert_eq!(mount::state(&mnt), MountState::NotMounted);
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(fs::read(existing).unwrap(), b"keep me");
    assert!(!request.store.exists());

    // Attempts that keep failing do not grow the log forever.
    let log_file = request.log_file.as_ref().unwrap();
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o000)).unwrap();
    fs::write(log_file, vec![b'x'; 1 << 20]).unwrap();
    assert!(matches!(mount::start(&request), Err(slimmy_core::Error::Refused(_))));
    assert!(fs::metadata(log_file).unwrap().len() < 10_000);
    assert_eq!(fs::metadata(root.path().join("mount.log.old")).unwrap().len(), 1 << 20);
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o700)).unwrap();
}

struct Mounted {
    _root: tempfile::TempDir,
    store: PathBuf,
    mnt: PathBuf,
    pid: u32,
}

impl Mounted {
    fn request(&self) -> MountRequest {
        MountRequest {
            store: self.store.clone(),
            mount_point: self.mnt.clone(),
            helper: Some(PathBuf::from(HELPER)),
            log_file: Some(self.store.with_extension("log")),
            ..Default::default()
        }
    }

    fn unmount(&self) {
        mount::stop(&self.mnt).expect("unmount");
        assert!(mount::wait_store_released(&self.store, Duration::from_secs(30)), "helper did not exit");
    }

    fn remount(&mut self) {
        self.pid = match mount::start(&self.request()) {
            Ok(pid) => pid,
            Err(e) => panic!("remount: {e}\n{}", fs::read_to_string(self.store.with_extension("log")).unwrap_or_default()),
        };
    }

    fn verify(&self) {
        let mut store = Store::open(&self.store, StoreOptions::default()).expect("open store");
        let report = store.verify(&mut |_, _| Ok(())).expect("verify");
        assert!(report.is_ok(), "{report:?}");
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        if mount::state(&self.mnt) != MountState::NotMounted {
            let _ = mount::stop(&self.mnt);
            let _ = mount::detach_stale(&self.mnt);
            mount::wait_store_released(&self.store, Duration::from_secs(10));
        }
    }
}

/// Mount a fresh store, or return `None` when this environment cannot mount FUSE.
fn mounted() -> Option<Mounted> {
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return None;
    }
    // On the real filesystem under target/, not on tmpfs.
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store = root.path().join("store");
    let mnt = root.path().join("mnt");
    fs::create_dir(&mnt).unwrap();
    Store::create(&store, StoreOptions::default()).unwrap().close().unwrap();
    let mut m = Mounted { _root: root, store, mnt, pid: 0 };
    match mount::start(&m.request()) {
        Ok(pid) => m.pid = pid,
        Err(e) => {
            eprintln!("SKIPPED: cannot mount FUSE here: {e}");
            return None;
        }
    }
    Some(m)
}

fn pseudo_random(seed: u64, len: usize) -> Vec<u8> {
    let mut state = seed | 1;
    (0..len)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (state >> 33) as u8
        })
        .collect()
}

fn source_like(seed: u64, len: usize) -> Vec<u8> {
    let words = ["fn ", "let ", "mut ", "struct ", "impl ", "return ", "self.", "value", "result", "{\n", "}\n", "    ", "(", ")", ";\n", " = "];
    let noise = pseudo_random(seed, len / 3 + 16);
    let mut out = Vec::with_capacity(len + 8);
    for b in noise {
        out.extend_from_slice(words[(b & 15) as usize].as_bytes());
        if out.len() >= len {
            break;
        }
    }
    out.truncate(len);
    out
}

/// Run a program, retrying "text file busy": a sibling test thread that forks while the file
/// is still open for writing keeps a copy of that descriptor until its own exec.
fn run(program: &Path) -> std::io::Result<std::process::Output> {
    let mut attempts = 0;
    loop {
        match std::process::Command::new(program).output() {
            Err(e) if e.raw_os_error() == Some(libc::ETXTBSY) && attempts < 100 => {
                attempts += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

#[test]
fn files_behave_like_files() {
    let Some(mut m) = mounted() else { return };
    let dir = m.mnt.clone();

    // Create, append, read back.
    let path = dir.join("notes.txt");
    fs::write(&path, b"first\n").unwrap();
    OpenOptions::new().append(true).open(&path).unwrap().write_all(b"second\n").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");

    // Overwrite in the middle, truncate, extend.
    let f = OpenOptions::new().read(true).write(true).open(&path).unwrap();
    f.write_all_at(b"FIRST", 0).unwrap();
    f.set_len(8).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"FIRST\nse");
    f.set_len(12).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"FIRST\nse\0\0\0\0");
    drop(f);

    // O_EXCL, O_TRUNC.
    assert!(OpenOptions::new().write(true).create_new(true).open(&path).is_err());
    OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);

    // Atomic replace by rename, the way editors and package managers save files.
    fs::write(dir.join("config.json"), b"old").unwrap();
    fs::write(dir.join("config.json.tmp"), b"new").unwrap();
    fs::rename(dir.join("config.json.tmp"), dir.join("config.json")).unwrap();
    assert_eq!(fs::read(dir.join("config.json")).unwrap(), b"new");
    assert!(!dir.join("config.json.tmp").exists());

    // Links.
    fs::hard_link(dir.join("config.json"), dir.join("hard")).unwrap();
    assert_eq!(fs::metadata(dir.join("hard")).unwrap().nlink(), 2);
    assert_eq!(fs::metadata(dir.join("hard")).unwrap().ino(), fs::metadata(dir.join("config.json")).unwrap().ino());
    std::os::unix::fs::symlink("config.json", dir.join("soft")).unwrap();
    assert_eq!(fs::read_link(dir.join("soft")).unwrap(), Path::new("config.json"));
    assert_eq!(fs::read(dir.join("soft")).unwrap(), b"new");

    // Permissions and timestamps.
    fs::set_permissions(dir.join("hard"), fs::Permissions::from_mode(0o640)).unwrap();
    assert_eq!(fs::metadata(dir.join("config.json")).unwrap().mode() & 0o7777, 0o640);
    let stamp = std::time::UNIX_EPOCH + Duration::new(1_234_567_890, 987_654_321);
    File::open(dir.join("hard")).unwrap().set_modified(stamp).unwrap();
    assert_eq!(fs::metadata(dir.join("hard")).unwrap().modified().unwrap(), stamp);

    // Directories.
    fs::create_dir_all(dir.join("a/b/c")).unwrap();
    assert!(fs::remove_dir(dir.join("a")).is_err(), "a non-empty directory cannot be removed");
    fs::rename(dir.join("a/b"), dir.join("moved")).unwrap();
    assert!(dir.join("moved/c").is_dir());
    fs::remove_dir(dir.join("a")).unwrap();

    // Extended attributes.
    let c = std::ffi::CString::new(dir.join("hard").to_str().unwrap()).unwrap();
    let rc = unsafe { libc::setxattr(c.as_ptr(), c"user.slimmy.test".as_ptr(), b"value".as_ptr().cast(), 5, 0) };
    assert_eq!(rc, 0, "{}", std::io::Error::last_os_error());
    let mut buf = [0u8; 16];
    let n = unsafe { libc::getxattr(c.as_ptr(), c"user.slimmy.test".as_ptr(), buf.as_mut_ptr().cast(), buf.len()) };
    assert_eq!(&buf[..n as usize], b"value");

    // Everything survives a clean unmount and remount.
    m.unmount();
    assert!(fs::read_dir(&m.mnt).unwrap().next().is_none(), "the mount point is empty once unmounted");
    m.remount();
    assert_eq!(fs::read(dir.join("config.json")).unwrap(), b"new");
    assert_eq!(fs::metadata(dir.join("hard")).unwrap().modified().unwrap(), stamp);
    assert_eq!(fs::metadata(dir.join("hard")).unwrap().mode() & 0o7777, 0o640);
    assert!(dir.join("moved/c").is_dir());
    let n = unsafe { libc::getxattr(c.as_ptr(), c"user.slimmy.test".as_ptr(), buf.as_mut_ptr().cast(), buf.len()) };
    assert_eq!(&buf[..n.max(0) as usize], b"value");
    m.unmount();
    m.verify();
}

#[test]
fn executables_run_and_scripts_keep_their_mode() {
    let Some(m) = mounted() else { return };
    let script = m.mnt.join("hello.sh");
    fs::write(&script, "#!/bin/sh\necho from-the-store\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let out = run(&script).unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "from-the-store\n");
    // A real ELF binary, executed (and therefore mapped by the loader) from the mount.
    let binary = m.mnt.join("true-copy");
    fs::copy("/bin/true", &binary).unwrap();
    assert!(run(&binary).unwrap().status.success());
    // Without the execute bit the kernel refuses, as it should.
    fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(std::process::Command::new(&script).output().is_err());
}

#[test]
fn random_access_matches_a_reference_file() {
    let Some(mut m) = mounted() else { return };
    let len = 3 * 1024 * 1024 + 4321;
    let mut reference = source_like(7, len);
    let path = m.mnt.join("big.bin");
    fs::write(&path, &reference).unwrap();
    let f = OpenOptions::new().read(true).write(true).open(&path).unwrap();
    // Scattered overwrites of odd sizes, some crossing block boundaries.
    let positions = pseudo_random(99, 400);
    for (i, chunk) in positions.chunks(4).enumerate() {
        let offset = (u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as usize) % (len - 70_000);
        let patch = pseudo_random(i as u64, 1 + (i * 677) % 70_000);
        f.write_all_at(&patch, offset as u64).unwrap();
        reference[offset..offset + patch.len()].copy_from_slice(&patch);
        if i % 10 == 0 {
            f.sync_data().unwrap();
        }
    }
    // Scattered reads.
    for (i, chunk) in pseudo_random(5, 400).chunks(4).enumerate() {
        let offset = (u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as usize) % (len - 200_000);
        let mut buf = vec![0u8; 1 + (i * 1999) % 200_000];
        f.read_exact_at(&mut buf, offset as u64).unwrap();
        assert!(buf == reference[offset..offset + buf.len()], "read at {offset} differs");
    }
    drop(f);
    assert!(fs::read(&path).unwrap() == reference);
    m.unmount();
    m.remount();
    assert!(fs::read(&path).unwrap() == reference, "content after remount");
}

#[test]
fn memory_mapped_files_read_and_write() {
    let Some(mut m) = mounted() else { return };
    let path = m.mnt.join("mapped.bin");
    let len = 1024 * 1024usize;
    let original = source_like(3, len);
    fs::write(&path, &original).unwrap();
    let f = OpenOptions::new().read(true).write(true).open(&path).unwrap();
    // SAFETY: a fresh shared mapping of a file we own, unmapped before the file is closed.
    unsafe {
        let ptr = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, f.as_raw_fd(), 0);
        assert_ne!(ptr, libc::MAP_FAILED, "{}", std::io::Error::last_os_error());
        let map = std::slice::from_raw_parts_mut(ptr.cast::<u8>(), len);
        assert!(map == &original[..], "mapped read");
        map[500_000..500_010].copy_from_slice(b"MMAP-WRITE");
        map[len - 1] = b'!';
        assert_eq!(libc::msync(ptr, len, libc::MS_SYNC), 0);
        assert_eq!(libc::munmap(ptr, len), 0);
    }
    drop(f);
    let after = fs::read(&path).unwrap();
    assert_eq!(&after[500_000..500_010], b"MMAP-WRITE");
    assert_eq!(after[len - 1], b'!');
    assert_eq!(&after[..500_000], &original[..500_000]);
    m.unmount();
    m.remount();
    assert_eq!(&fs::read(&path).unwrap()[500_000..500_010], b"MMAP-WRITE", "mapped writes are persistent");
}

#[test]
fn concurrent_writers_do_not_corrupt_each_other() {
    let Some(mut m) = mounted() else { return };
    let dir = m.mnt.clone();
    let shared = dir.join("shared.log");
    File::create(&shared).unwrap();
    let mut handles = Vec::new();
    for t in 0..8u64 {
        let dir = dir.clone();
        let shared = shared.clone();
        handles.push(std::thread::spawn(move || {
            // Each thread owns several files and rewrites them repeatedly...
            for round in 0..6u64 {
                for i in 0..10u64 {
                    let data = source_like(t * 1000 + i * 10 + round, 20_000 + (i as usize * 7919) % 150_000);
                    let path = dir.join(format!("t{t}-f{i}"));
                    let tmp = dir.join(format!("t{t}-f{i}.tmp"));
                    fs::write(&tmp, &data).unwrap();
                    fs::rename(&tmp, &path).unwrap();
                    assert!(fs::read(&path).unwrap() == data);
                }
                // ...and all of them append whole lines to one shared file.
                let mut f = OpenOptions::new().append(true).open(&shared).unwrap();
                for line in 0..50 {
                    f.write_all(format!("thread {t} round {round} line {line:04}\n").as_bytes()).unwrap();
                }
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let log = fs::read_to_string(&shared).unwrap();
    assert_eq!(log.lines().count(), 8 * 6 * 50);
    assert!(log.lines().all(|l| l.starts_with("thread ") && l.len() == "thread 0 round 0 line 0000".len()), "no torn or interleaved line");
    for t in 0..8u64 {
        for i in 0..10u64 {
            let expected = source_like(t * 1000 + i * 10 + 5, 20_000 + (i as usize * 7919) % 150_000);
            assert!(fs::read(dir.join(format!("t{t}-f{i}"))).unwrap() == expected);
        }
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 81);
    m.unmount();
    m.verify();
    m.remount();
    assert_eq!(fs::read_to_string(&shared).unwrap(), log);
}

#[test]
fn file_locks_exclude_other_holders() {
    let Some(m) = mounted() else { return };
    let path = m.mnt.join("Cargo.lock");
    fs::write(&path, b"").unwrap();
    let a = File::open(&path).unwrap();
    let b = File::open(&path).unwrap();
    unsafe {
        assert_eq!(libc::flock(a.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB), 0);
        assert_eq!(libc::flock(b.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB), -1, "a second exclusive lock must be refused");
        assert_eq!(libc::flock(a.as_raw_fd(), libc::LOCK_UN), 0);
        assert_eq!(libc::flock(b.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB), 0);
    }
}

#[test]
fn a_deleted_open_file_stays_usable() {
    let Some(m) = mounted() else { return };
    let path = m.mnt.join("scratch");
    let mut f = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path).unwrap();
    f.write_all(b"temporary").unwrap();
    fs::remove_file(&path).unwrap();
    assert!(!path.exists());
    f.write_all(b" data").unwrap();
    f.seek(SeekFrom::Start(0)).unwrap();
    let mut content = String::new();
    f.read_to_string(&mut content).unwrap();
    assert_eq!(content, "temporary data");
}

#[test]
fn large_directories_list_completely() {
    let Some(m) = mounted() else { return };
    let dir = m.mnt.join("many");
    fs::create_dir(&dir).unwrap();
    for i in 0..3000 {
        fs::write(dir.join(format!("file-{i:05}.js")), format!("module.exports = {i};\n")).unwrap();
    }
    let mut names: Vec<String> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!(names.len(), 3000);
    assert_eq!(names[0], "file-00000.js");
    assert_eq!(names[2999], "file-02999.js");
    assert_eq!(fs::read_to_string(dir.join("file-01234.js")).unwrap(), "module.exports = 1234;\n");
    fs::remove_dir_all(&dir).unwrap();
    assert!(!dir.exists());
}

#[test]
fn a_killed_filesystem_process_loses_no_synced_data() {
    let Some(mut m) = mounted() else { return };
    let dir = m.mnt.clone();
    let mut synced = Vec::new();
    for i in 0..20u64 {
        let data = source_like(i, 50_000 + i as usize * 3000);
        let path = dir.join(format!("synced-{i}"));
        let mut f = File::create(&path).unwrap();
        f.write_all(&data).unwrap();
        f.sync_all().unwrap();
        synced.push((path, data));
    }
    // Work in flight, never fsynced, when the process is killed.
    let writer = {
        let dir = dir.clone();
        std::thread::spawn(move || {
            for i in 0..10_000u64 {
                if fs::write(dir.join(format!("inflight-{i}")), source_like(i, 30_000)).is_err() {
                    break;
                }
            }
        })
    };
    std::thread::sleep(Duration::from_millis(300));
    unsafe { libc::kill(m.pid as i32, libc::SIGKILL) };
    writer.join().unwrap();

    assert_eq!(mount::state(&dir), MountState::Stale, "a dead mount is reported as stale, not as an empty directory");
    assert!(fs::read_dir(&dir).is_err());
    mount::stop(&dir).unwrap();
    assert!(mount::wait_store_released(&m.store, Duration::from_secs(10)));
    m.verify();
    m.remount();
    for (path, data) in &synced {
        assert!(&fs::read(path).unwrap() == data, "{} was fsynced before the kill", path.display());
    }
    // Whatever is left of the in-flight files must be readable in full.
    for entry in fs::read_dir(&dir).unwrap() {
        let entry = entry.unwrap();
        let content = fs::read(entry.path()).unwrap();
        assert_eq!(content.len() as u64, entry.metadata().unwrap().len());
    }
}

#[test]
fn a_full_disk_is_an_error_not_a_corruption() {
    let Some(mut m) = mounted() else { return };
    let dir = m.mnt.clone();
    let safe = dir.join("safe");
    let data = source_like(1, 200_000);
    let mut f = File::create(&safe).unwrap();
    f.write_all(&data).unwrap();
    f.sync_all().unwrap();
    drop(f);
    m.unmount();

    // Remount with the helper unable to grow any file past 4 MiB (8192 blocks of 512 bytes),
    // which is what running out of space looks like to the store: appends start failing.
    let script = format!("trap '' XFSZ; ulimit -f 8192; exec '{HELPER}' mount '{}' '{}'", m.store.display(), m.mnt.display());
    let mut child = std::process::Command::new("/bin/sh").args(["-c", &script]).stderr(std::process::Stdio::null()).spawn().unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while mount::state(&dir) != MountState::Mounted {
        assert!(std::time::Instant::now() < deadline, "mount did not come up");
        std::thread::sleep(Duration::from_millis(20));
    }

    // Incompressible data: far more than the limit allows.
    let mut failed = false;
    for i in 0..40u64 {
        let result = File::create(dir.join(format!("fill-{i}"))).and_then(|mut f| {
            f.write_all(&pseudo_random(2 * i, 1 << 20))?;
            f.sync_all()
        });
        if result.is_err() {
            failed = true;
            break;
        }
    }
    assert!(failed, "writes must fail once the store cannot grow");
    assert!(fs::read(&safe).unwrap() == data, "existing data stays readable while the store is full");
    let _ = mount::stop(&dir);
    let _ = child.wait();
    assert!(mount::wait_store_released(&m.store, Duration::from_secs(20)));

    // With space available again the store opens, is consistent, and kept everything synced.
    m.verify();
    m.remount();
    assert!(fs::read(&safe).unwrap() == data);
    for entry in fs::read_dir(&dir).unwrap() {
        let entry = entry.unwrap();
        assert_eq!(fs::read(entry.path()).unwrap().len() as u64, entry.metadata().unwrap().len());
    }
    fs::write(dir.join("after"), b"works again").unwrap();
    assert_eq!(fs::read(dir.join("after")).unwrap(), b"works again");
}

#[test]
fn only_the_owner_reaches_the_mount_and_permissions_are_enforced() {
    let Some(m) = mounted() else { return };
    let secret = m.mnt.join("secret");
    fs::write(&secret, b"x").unwrap();
    let root = unsafe { libc::geteuid() } == 0;
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(File::open(&secret).is_err() || root, "mode 000 is enforced by the kernel");
    fs::set_permissions(&secret, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(OpenOptions::new().write(true).open(&secret).is_err() || root);
    assert!(File::open(&secret).is_ok());
    // O_NOFOLLOW on a symlink fails as on any filesystem.
    std::os::unix::fs::symlink("secret", m.mnt.join("link")).unwrap();
    assert!(OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(m.mnt.join("link")).is_err());
    let table = fs::read_to_string("/proc/self/mountinfo").unwrap();
    // The table escapes spaces, tabs, newlines and backslashes as octal.
    let escaped = m.mnt.to_str().unwrap().replace('\\', "\\134").replace(' ', "\\040").replace('\t', "\\011").replace('\n', "\\012");
    let line = table.lines().find(|l| l.contains(&escaped)).unwrap();
    assert!(line.contains("nosuid") && line.contains("nodev"), "{line}");
    assert!(!line.contains("allow_other"), "other users cannot enter the mount");
}

#[test]
fn a_guarded_mount_point_never_looks_like_an_empty_directory() {
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return;
    }
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store = root.path().join("store");
    let mnt = root.path().join("target");
    Store::create(&store, StoreOptions::default()).unwrap().close().unwrap();
    mount::create_placeholder(&mnt).unwrap();
    assert!(mount::is_placeholder(&mnt));
    let is_root = unsafe { libc::geteuid() } == 0;
    assert!(fs::read_dir(&mnt).is_err() || is_root, "a sealed placeholder cannot even be listed");
    assert!(fs::write(mnt.join("stray"), b"x").is_err() || is_root, "nor written into");

    let request =
        MountRequest { store: store.clone(), mount_point: mnt.clone(), helper: Some(PathBuf::from(HELPER)), guard: true, ..Default::default() };
    let pid = match mount::start(&request) {
        Ok(pid) => pid,
        Err(e) => {
            eprintln!("SKIPPED: cannot mount FUSE here: {e}");
            return;
        }
    };
    assert!(!mount::is_placeholder(&mnt));
    fs::write(mnt.join("data"), b"kept").unwrap();
    File::open(mnt.join("data")).unwrap().sync_all().unwrap();

    // The process dies: first a stale mount, then, once detached, the sealed placeholder again.
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while mount::state(&mnt) == MountState::Mounted && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(mount::state(&mnt), MountState::Stale);
    mount::stop(&mnt).unwrap();
    assert!(mount::wait_store_released(&store, Duration::from_secs(10)));
    assert!(mount::is_placeholder(&mnt), "the directory under the mount stayed sealed");
    assert!(fs::read_dir(&mnt).is_err() || is_root, "no empty directory is exposed in place of the data");

    // Mounting again brings the data back; a clean unmount seals the placeholder too.
    mount::start(&request).unwrap();
    assert_eq!(fs::read(mnt.join("data")).unwrap(), b"kept");
    mount::stop(&mnt).unwrap();
    assert!(mount::wait_store_released(&store, Duration::from_secs(30)));
    assert!(mount::is_placeholder(&mnt));

    // A placeholder that somehow received content is refused, and never deleted.
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(mnt.join("unexpected"), b"x").unwrap();
    assert!(mount::start(&request).is_err(), "mounting over content would hide it");
    assert!(mount::wait_store_released(&store, Duration::from_secs(10)));
    assert!(mnt.join("unexpected").exists() || !is_root);
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(mount::remove_placeholder(&mnt).is_err(), "not sealed, so not a placeholder");
    fs::remove_file(mnt.join("unexpected")).unwrap();
    fs::set_permissions(&mnt, fs::Permissions::from_mode(0o000)).unwrap();
    mount::remove_placeholder(&mnt).unwrap();
    assert!(!mnt.exists());
}

/// A member's mount point: a sealed placeholder, as the engine makes them.
fn placeholder(path: &Path) {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o000).create(path).unwrap();
}

#[test]
fn a_member_can_leave_its_store_as_soon_as_it_is_unmounted() {
    use slimmy_fuse::control::{Client, Request};
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return;
    }
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store_dir = root.path().join("store");
    let (uid, gid) = (slimmy_platform::current_uid(), fs::metadata(root.path()).unwrap().gid());
    {
        let mut store = Store::create(&store_dir, StoreOptions::default()).unwrap();
        slimmy_storage::shared::create_member(&mut store, "aa01", uid, gid).unwrap();
        store.close().unwrap();
    }
    let kept = root.path().join("kept");
    let left = root.path().join("left");
    placeholder(&kept);
    placeholder(&left);
    let request = mount::GroupRequest {
        store: store_dir.clone(),
        mounts: vec![("aa01".into(), kept.clone())],
        helper: Some(PathBuf::from(HELPER)),
        log_file: Some(root.path().join("serve.log")),
        ..Default::default()
    };
    let pid = mount::start_group(&request).unwrap();
    let signal = |name: &str| assert!(Command::new("kill").args([name, &pid.to_string()]).status().unwrap().success());
    let mut client = Client::connect(&store_dir).unwrap().expect("the process answers");
    let mut call = |request: Request| client.call::<serde_json::Value>(&request, &mut |_, _| Ok(()));

    // The kernel lets go of the folder first, then the process notices. It is suspended in
    // between, as on a busy machine, and wakes up with the next request already waiting.
    let mut right_after_unmounting = |request: Request| {
        signal("-STOP");
        assert!(Command::new("fusermount3").arg("-u").arg(&left).status().unwrap().success());
        assert_eq!(mount::state(&left), MountState::NotMounted);
        std::thread::scope(|scope| {
            let answer = scope.spawn(|| call(request));
            std::thread::sleep(Duration::from_millis(20));
            signal("-CONT");
            answer.join().unwrap()
        })
    };
    let bb02 = || "bb02".to_string();
    let mut other = Client::connect(&store_dir).unwrap().expect("the process answers");
    let mut other = |request: Request| other.call::<serde_json::Value>(&request, &mut |_, _| Ok(()));
    for round in 0..20 {
        other(Request::Create { member: bb02(), uid, gid }).unwrap();
        other(Request::Mount { member: bb02(), path: left.clone() }).unwrap();
        right_after_unmounting(Request::Mount { member: bb02(), path: left.clone() })
            .unwrap_or_else(|e| panic!("mounting again, round {round}: {e}"));
        assert_eq!(mount::state(&left), MountState::Mounted);
        right_after_unmounting(Request::Remove { member: bb02() }).unwrap_or_else(|e| panic!("removing, round {round}: {e}"));
    }

    // Still refused, and at once, for a folder in use.
    let asked = std::time::Instant::now();
    assert_eq!(other(Request::Remove { member: "aa01".into() }).unwrap_err().code(), "busy");
    assert_eq!(other(Request::Mount { member: "aa01".into(), path: left.clone() }).unwrap_err().code(), "busy");
    assert!(asked.elapsed() < Duration::from_secs(5), "{:?}", asked.elapsed());
    drop(client);
    mount::stop(&kept).unwrap();
}

#[test]
fn one_process_serves_several_members_and_moves_folders_in_while_they_are_used() {
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return;
    }
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store_dir = root.path().join("store");
    let (uid, gid) = (slimmy_platform::current_uid(), fs::metadata(root.path()).unwrap().gid());
    // Two folders with much in common: the second one's blocks are shared with the first's.
    let source = |name: &str, extra: &[u8]| {
        let dir = root.path().join(name);
        fs::create_dir_all(dir.join("deps")).unwrap();
        for i in 0..6u64 {
            fs::write(dir.join(format!("deps/lib{i}.rlib")), source_like(i, 512 << 10)).unwrap();
        }
        fs::write(dir.join("own.bin"), extra).unwrap();
        dir
    };
    let first = source("first-src", b"first");
    {
        let mut store = Store::create(&store_dir, StoreOptions::default()).unwrap();
        let member = shared::create_member(&mut store, "aa01", uid, gid).unwrap();
        slimmy_storage::transfer::import_tree_into(&mut store, member, &first, &mut |_, _| Ok(())).unwrap();
        store.close().unwrap();
    }
    let a = root.path().join("a");
    let b = root.path().join("b");
    placeholder(&a);
    placeholder(&b);
    let request = mount::GroupRequest {
        store: store_dir.clone(),
        mounts: vec![("aa01".into(), a.clone())],
        helper: Some(PathBuf::from(HELPER)),
        log_file: Some(root.path().join("serve.log")),
        ..Default::default()
    };
    if let Err(e) = mount::start_group(&request) {
        panic!("serve: {e}\n{}", fs::read_to_string(root.path().join("serve.log")).unwrap_or_default());
    }
    assert_eq!(mount::state(&a), MountState::Mounted);
    assert_eq!(fs::read(a.join("own.bin")).unwrap(), b"first");
    // The mount shows the member, never the store's root or the other members.
    let names: Vec<_> = fs::read_dir(&a).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(fs::canonicalize(a.join("..")).unwrap(), root.path().canonicalize().unwrap());

    // Another folder moves in while the first member is being written to.
    let second = source("second-src", b"second");
    let mut client = Client::connect(&store_dir).unwrap().expect("the process answers");
    let _: u64 = client.call(&Request::Create { member: "bb02".into(), uid, gid }, &mut |_, _| Ok(())).unwrap();
    let writer = {
        let a = a.clone();
        std::thread::spawn(move || {
            for i in 0..50 {
                fs::write(a.join(format!("new-{i}.o")), vec![i as u8; 64 << 10]).unwrap();
            }
        })
    };
    let mut ticks = 0;
    let _: serde_json::Value = client
        .call(&Request::Import { member: "bb02".into(), src: second.clone() }, &mut |_, _| {
            ticks += 1;
            Ok(())
        })
        .unwrap();
    writer.join().unwrap();
    assert!(ticks > 0, "progress is reported");
    let differences: Vec<String> = client.call(&Request::Compare { member: "bb02".into(), dir: second.clone() }, &mut |_, _| Ok(())).unwrap();
    assert!(differences.is_empty(), "{differences:?}");
    // A mounted member is not exported, removed or compared from under its users.
    let refused = client.call::<serde_json::Value>(&Request::Remove { member: "aa01".into() }, &mut |_, _| Ok(()));
    assert_eq!(refused.unwrap_err().code(), "busy");
    let () = client.call(&Request::Mount { member: "bb02".into(), path: b.clone() }, &mut |_, _| Ok(())).unwrap();
    assert_eq!(fs::read(b.join("own.bin")).unwrap(), b"second");
    assert_eq!(fs::read(b.join("deps/lib3.rlib")).unwrap(), source_like(3, 512 << 10));
    assert_eq!(fs::read(a.join("new-49.o")).unwrap(), vec![49u8; 64 << 10]);
    let stats: MemberStats = client.call(&Request::MemberStats { member: "bb02".into() }, &mut |_, _| Ok(())).unwrap();
    assert_eq!((stats.files, stats.logical_bytes), (7, 6 * (512 << 10) + 6));
    // The shared blocks are stored once.
    let whole: slimmy_storage::store::Stats = client.call(&Request::Stats, &mut |_, _| Ok(())).unwrap();
    assert!(whole.unique_uncompressed_bytes < 2 * 6 * (512 << 10), "{whole:?}");
    drop(client);

    // Unmounting one member leaves the other served; the process leaves with the last one.
    mount::stop(&a).unwrap();
    assert_eq!(mount::state(&b), MountState::Mounted);
    assert_eq!(fs::read(b.join("own.bin")).unwrap(), b"second");
    let mut client = Client::connect(&store_dir).unwrap().expect("still serving b");
    let exported = root.path().join("a-out");
    let _: serde_json::Value = client.call(&Request::Export { member: "aa01".into(), dst: exported.clone() }, &mut |_, _| Ok(())).unwrap();
    assert_eq!(fs::read(exported.join("new-0.o")).unwrap(), vec![0u8; 64 << 10]);
    let _: serde_json::Value = client.call(&Request::Remove { member: "aa01".into() }, &mut |_, _| Ok(())).unwrap();
    let members: Vec<String> = client.call(&Request::Members, &mut |_, _| Ok(())).unwrap();
    assert_eq!(members, ["bb02"]);
    drop(client);
    mount::stop(&b).unwrap();
    assert!(mount::wait_store_released(&store_dir, Duration::from_secs(30)), "the process exits once nothing is mounted");
    assert!(Client::connect(&store_dir).unwrap().is_none());
    let mut store = Store::open(&store_dir, StoreOptions::default()).unwrap();
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
    store.close().unwrap();
    // Sealed again underneath.
    assert_eq!(fs::read_dir(&a).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
}

/// `(bytes written to disk, bytes in the store's files, times a thread of the process slept)`.
fn activity(m: &Mounted) -> (u64, u64, u64) {
    let number = |text: String, key: &str| -> u64 {
        text.lines().find_map(|l| l.strip_prefix(key)).and_then(|v| v.trim().parse().ok()).unwrap_or_else(|| panic!("no {key} in {text}"))
    };
    let written = number(fs::read_to_string(format!("/proc/{}/io", m.pid)).unwrap(), "write_bytes:");
    let mut stored = 0;
    let mut dirs = vec![m.store.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let meta = entry.metadata().unwrap();
            if meta.is_dir() { dirs.push(entry.path()) } else { stored += meta.len() }
        }
    }
    let tasks = fs::read_dir(format!("/proc/{}/task", m.pid)).unwrap();
    let slept = tasks.map(|t| number(fs::read_to_string(t.unwrap().path().join("status")).unwrap(), "voluntary_ctxt_switches:")).sum();
    (written, stored, slept)
}

#[test]
fn an_idle_mount_writes_nothing_and_a_change_is_still_made_durable() {
    let Some(m) = mounted() else { return };
    fs::write(m.mnt.join("file"), source_like(1, 300_000)).unwrap();
    // Longer than the interval between a change and its sync.
    std::thread::sleep(Duration::from_secs(8));
    let before = activity(&m);
    std::thread::sleep(Duration::from_secs(30));
    let after = activity(&m);
    assert_eq!((after.0, after.1), (before.0, before.1), "bytes written while idle");
    assert!(after.2 - before.2 < 30, "woke up {} times in 30 idle seconds", after.2 - before.2);

    // Nobody calls fsync: the sync thread must notice the change by itself.
    fs::write(m.mnt.join("later"), source_like(2, 300_000)).unwrap();
    std::thread::sleep(Duration::from_secs(8));
    assert!(activity(&m).0 > after.0, "a change after an idle period was not synced");
    unsafe { libc::kill(m.pid as i32, libc::SIGKILL) };
    mount::stop(&m.mnt).unwrap();
    assert!(mount::wait_store_released(&m.store, Duration::from_secs(10)));
    let mut store = Store::open(&m.store, StoreOptions::default()).unwrap();
    let ino = store.lookup(slimmy_storage::format::ROOT_INO, b"later").unwrap().ino;
    assert!(store.read(ino, 0, 300_000).unwrap() == source_like(2, 300_000));
}

fn segment_bytes(store: &Path) -> u64 {
    fs::read_dir(store.join("seg")).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum()
}

/// Fill `mnt` with 96 different files of 1 MiB and delete three out of four. Returns those that
/// stay. (Seeds are even: an odd one gives the same data as the one before it.)
fn mostly_deleted(mnt: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut kept = Vec::new();
    for i in 0..96u64 {
        let (path, data) = (mnt.join(format!("f{i}")), pseudo_random(2 * i, 1 << 20));
        fs::write(&path, &data).unwrap();
        if i % 4 == 0 {
            kept.push((path, data));
        }
    }
    File::open(mnt.join("f0")).unwrap().sync_all().unwrap();
    for i in (0..96).filter(|i| i % 4 != 0) {
        fs::remove_file(mnt.join(format!("f{i}"))).unwrap();
    }
    kept
}

fn assert_content(files: &[(PathBuf, Vec<u8>)]) {
    for (path, data) in files {
        assert!(&fs::read(path).unwrap() == data, "{} changed", path.display());
    }
}

/// Compact the store served at `mnt` while it is written to and read, first to the end, then
/// with the process killed in the middle.
fn compacts_while_in_use(mnt: &Path, store: &Path, pid: u32, mount_again: impl Fn()) {
    let mut kept = mostly_deleted(mnt);
    let full = segment_bytes(store);
    let stop = std::sync::atomic::AtomicBool::new(false);
    let compact = |progress: &mut dyn FnMut(u64)| {
        let mut client = Client::connect(store).unwrap().expect("the process answers");
        client.compact(50, &mut |p| {
            progress(p.done_bytes);
            Ok(())
        })
    };
    let mut written = std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            let mut written = Vec::new();
            for i in 0.. {
                if stop.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                let (path, data) = (mnt.join(format!("during-{}", i % 20)), pseudo_random(2 * (1000 + i), 100_000));
                fs::write(&path, &data).unwrap();
                assert!(fs::read(&path).unwrap() == data);
                written.retain(|(p, _)| *p != path);
                written.push((path, data));
            }
            written
        });
        let mut steps = Vec::new();
        let report = compact(&mut |done| steps.push(done));
        // Before anything can fail: the writer would never end.
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let written = writer.join().unwrap();
        let report = report.unwrap();
        assert!(report.segments_removed > 0 && report.bytes_reclaimed > 60 << 20, "{report:?}");
        assert!(steps.len() > 2 && steps.is_sorted(), "{steps:?}");
        written
    });
    assert!(segment_bytes(store) < full / 2);
    kept.append(&mut written);
    assert_content(&kept);

    for (path, _) in &kept {
        fs::remove_file(path).unwrap();
    }
    let kept = mostly_deleted(mnt);
    let killed = compact(&mut |done| {
        if done > 0 {
            unsafe { libc::kill(pid as i32, libc::SIGKILL) };
        }
    });
    assert!(killed.is_err());
    mount::stop(mnt).unwrap();
    assert!(mount::wait_store_released(store, Duration::from_secs(10)));
    mount_again();
    assert_content(&kept);
    compact(&mut |_| {}).unwrap();
    assert_content(&kept);
    assert!(segment_bytes(store) < full / 2, "the next compaction finishes the work");
}

#[test]
fn a_shared_store_is_compacted_while_it_is_used_and_survives_a_kill_in_the_middle() {
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return;
    }
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store = root.path().join("store");
    let mnt = root.path().join("a");
    let gid = fs::metadata(root.path()).unwrap().gid();
    let mut fresh = Store::create(&store, StoreOptions::default()).unwrap();
    shared::create_member(&mut fresh, "aa01", slimmy_platform::current_uid(), gid).unwrap();
    fresh.close().unwrap();
    placeholder(&mnt);
    let request = mount::GroupRequest {
        store: store.clone(),
        mounts: vec![("aa01".into(), mnt.clone())],
        helper: Some(PathBuf::from(HELPER)),
        ..Default::default()
    };
    let pid = mount::start_group(&request).unwrap();
    compacts_while_in_use(&mnt, &store, pid, || {
        mount::start_group(&request).unwrap();
    });
    mount::stop(&mnt).unwrap();
    assert!(mount::wait_store_released(&store, Duration::from_secs(30)));
    let mut store = Store::open(&store, StoreOptions::default()).unwrap();
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}

#[test]
fn a_folder_with_its_own_store_is_compacted_while_it_is_used_and_survives_a_kill_in_the_middle() {
    if !slimmy_platform::volumes::fuse_available() {
        eprintln!("SKIPPED: FUSE is not available here");
        return;
    }
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let store = root.path().join("store");
    let mnt = root.path().join("a");
    Store::create(&store, StoreOptions::default()).unwrap().close().unwrap();
    placeholder(&mnt);
    let request =
        MountRequest { store: store.clone(), mount_point: mnt.clone(), guard: true, helper: Some(PathBuf::from(HELPER)), ..Default::default() };
    let pid = mount::start(&request).unwrap();
    // The process takes requests an instant after the mount is there.
    let connected = (0..100).find_map(|_| {
        std::thread::sleep(Duration::from_millis(20));
        Client::connect(&store).unwrap()
    });
    let mut client = connected.expect("the process answers");
    // What only makes sense for a store shared by several folders is refused.
    assert!(client.call::<()>(&Request::Remove { member: "a".into() }, &mut |_, _| Ok(())).is_err());
    fs::write(mnt.join("x"), vec![7; 300_000]).unwrap();
    let stats: slimmy_storage::store::Stats = client.call(&Request::Stats, &mut |_, _| Ok(())).unwrap();
    assert_eq!((stats.files, stats.logical_bytes), (1, 300_000));
    fs::remove_file(mnt.join("x")).unwrap();

    compacts_while_in_use(&mnt, &store, pid, || {
        mount::start(&request).unwrap();
        for _ in 0..100 {
            if Client::connect(&store).unwrap().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    // Somebody connected does not keep the folder mounted.
    let _idle = Client::connect(&store).unwrap();
    mount::stop(&mnt).unwrap();
    assert!(mount::wait_store_released(&store, Duration::from_secs(10)));
    let mut store = Store::open(&store, StoreOptions::default()).unwrap();
    assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
}
