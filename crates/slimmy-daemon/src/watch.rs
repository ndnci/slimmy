//! Noticing new projects without scanning for them: the kernel tells the daemon when a
//! directory appears in an approved location, and the next targeted scan is brought forward.

use std::path::{Path, PathBuf};

/// How many directories are watched at most; beyond that the periodic scan is the only signal.
const MAX_WATCHES: usize = 512;

/// The approved roots and the directories directly inside them.
pub fn watch_list(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut list: Vec<PathBuf> = Vec::new();
    for root in roots.iter().filter(|root| root.is_dir()) {
        list.push(root.clone());
        if let Ok(entries) = std::fs::read_dir(root) {
            let mut children: Vec<PathBuf> = entries
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()) && !entry.file_name().as_encoded_bytes().starts_with(b"."))
                .map(|entry| entry.path())
                .collect();
            children.sort();
            list.extend(children);
        }
    }
    list.truncate(MAX_WATCHES);
    list
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;

    pub struct Watcher {
        fd: OwnedFd,
    }

    impl Watcher {
        pub fn new(dirs: &[PathBuf]) -> Option<Watcher> {
            // SAFETY: plain system calls; the descriptor is owned from here on.
            let fd = unsafe {
                let raw = libc::inotify_init1(libc::IN_CLOEXEC);
                if raw < 0 {
                    return None;
                }
                OwnedFd::from_raw_fd(raw)
            };
            let mut watched = 0;
            for dir in dirs {
                let Ok(path) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else { continue };
                // SAFETY: `path` is a valid C string for the duration of the call.
                if unsafe { libc::inotify_add_watch(fd.as_raw_fd(), path.as_ptr(), libc::IN_CREATE | libc::IN_MOVED_TO | libc::IN_ONLYDIR) } >= 0 {
                    watched += 1;
                }
            }
            (watched > 0).then_some(Watcher { fd })
        }

        /// Wait up to `timeout_ms` for something to appear. `true` when a directory or a
        /// file was created or moved into a watched directory.
        pub fn wait(&self, timeout_ms: i32) -> bool {
            let mut poll = libc::pollfd { fd: self.fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: `poll` is valid for one entry; the buffer below is valid for its length.
            unsafe {
                if libc::poll(&mut poll, 1, timeout_ms) <= 0 || poll.revents & libc::POLLIN == 0 {
                    return false;
                }
                // The events themselves are not needed, only that there were some.
                let mut buffer = [0u8; 16 << 10];
                libc::read(self.fd.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len()) > 0
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;

    /// No change notification on this platform yet: the periodic scan finds new projects.
    pub struct Watcher;

    impl Watcher {
        pub fn new(_dirs: &[PathBuf]) -> Option<Watcher> {
            None
        }

        pub fn wait(&self, _timeout_ms: i32) -> bool {
            false
        }
    }
}

pub use imp::Watcher;

/// Expand `~` and keep what exists.
pub fn existing(paths: &[PathBuf]) -> Vec<PathBuf> {
    paths.iter().map(|path| slimmy_core::paths::expand_tilde(path)).filter(|path: &PathBuf| Path::new(path).is_dir()).collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_new_directory_in_a_watched_place_is_noticed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path().join("code");
        std::fs::create_dir_all(root.join("existing")).expect("mkdir");
        std::fs::create_dir_all(root.join(".hidden")).expect("mkdir");
        let list = watch_list(&[root.clone(), tmp.path().join("missing")]);
        assert_eq!(list, [root.clone(), root.join("existing")]);
        let watcher = Watcher::new(&list).expect("watcher");
        assert!(!watcher.wait(50), "nothing happened yet");
        std::fs::create_dir(root.join("new-project")).expect("mkdir");
        assert!(watcher.wait(2000));
        std::fs::write(root.join("existing/Cargo.toml"), "[package]").expect("write");
        assert!(watcher.wait(2000));
        assert!(Watcher::new(&[tmp.path().join("missing")]).is_none());
    }
}
