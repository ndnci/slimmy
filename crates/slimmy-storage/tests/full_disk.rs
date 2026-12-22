#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Writes cut short by a full disk, in a process of its own: the limit on the size of files that
//! imitates it holds for the whole process.

use slimmy_compression::{Codec, Settings};
use slimmy_storage::format::{Kind, ROOT_INO, log_path, seg_path};
use slimmy_storage::{Store, StoreOptions};

fn limit_files_to(bytes: u64) {
    // SAFETY: `limit` is a valid rlimit structure for both calls, and ignoring SIGXFSZ only
    // turns the signal of a write past the limit into an error.
    unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        let mut limit: libc::rlimit = std::mem::zeroed();
        assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit), 0);
        limit.rlim_cur = bytes.min(limit.rlim_max);
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
    }
}

#[test]
fn a_write_cut_short_is_taken_back_and_done_again_once_there_is_room() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("store");
    let options = StoreOptions { compression: Settings { codec: Codec::None, level: 1, min_gain_percent: 5 }, ..Default::default() };
    let mut store = Store::create(&dir, options).unwrap();
    let create = |store: &mut Store, name: &str| store.mknod(ROOT_INO, name.as_bytes(), Kind::File, 0o644, 1, 1, 0, None).unwrap().ino;
    let content = |seed: usize| -> Vec<u8> { (0..300_000).map(|i| ((i * 31 + seed * 17) % 251) as u8).collect() };
    let mut files = Vec::new();
    for path in [seg_path(&dir, 1), log_path(&dir, 1)] {
        for i in 0..3 {
            let seed = files.len();
            let ino = create(&mut store, &format!("{seed}"));
            store.write(ino, 0, &content(seed)).unwrap();
            files.push(ino);
            // Room for a part of the next write only.
            if i == 1 {
                for name in 0..20 {
                    create(&mut store, &format!("{seed}-{name}"));
                }
                limit_files_to(std::fs::metadata(&path).unwrap().len() + 100);
                assert!(store.sync().is_err());
                assert!(store.sync().is_err());
                limit_files_to(u64::MAX);
            }
            store.sync().unwrap();
        }
    }
    drop(store);
    for lost in [false, true] {
        if lost {
            for name in ["index.db", "index.db-wal", "index.db-shm"] {
                let _ = std::fs::remove_file(dir.join(name));
            }
        }
        let mut store = Store::open(&dir, options).unwrap();
        assert!(!store.recovery().truncated_log && !store.recovery().lost_data(), "{:?}", store.recovery());
        for (seed, ino) in files.iter().enumerate() {
            assert!(store.read(*ino, 0, 300_000).unwrap() == content(seed), "file {seed}");
        }
        assert!(store.verify(&mut |_, _| Ok(())).unwrap().is_ok());
    }
}
