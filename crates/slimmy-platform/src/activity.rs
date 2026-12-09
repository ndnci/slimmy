//! Detects whether processes are using a directory, so that nothing is migrated or deleted
//! underneath a running build, an editor or a file watcher.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub pid: u32,
    pub name: String,
    /// One path the process holds below the inspected directory.
    pub path: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activity {
    pub holders: Vec<Holder>,
    /// False when some processes could not be inspected (other users, or an unsupported
    /// platform). An incomplete, empty answer is *not* proof that the directory is idle.
    pub complete: bool,
}

impl Activity {
    pub fn is_idle(&self) -> bool {
        self.complete && self.holders.is_empty()
    }
}

/// Processes with a working directory, an open file or a mapped file below `dir`.
pub fn holders_of(dir: &Path) -> Activity {
    imp::holders_of(dir)
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    pub fn holders_of(dir: &Path) -> Activity {
        let Ok(dir) = std::fs::canonicalize(dir) else { return Activity { holders: Vec::new(), complete: true } };
        let me = crate::current_uid();
        let own_pid = std::process::id();
        let mut activity = Activity { holders: Vec::new(), complete: true };
        let Ok(entries) = std::fs::read_dir("/proc") else { return Activity::default() };
        for entry in entries.flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if pid == own_pid {
                continue;
            }
            let proc_dir = entry.path();
            let Ok(md) = std::fs::metadata(&proc_dir) else { continue };
            if md.uid() != me {
                // Another user's process could hold files here; its descriptors are unreadable
                // to us, so only what the directory's permissions allow them matters. Report
                // the answer as incomplete only if they could actually traverse it.
                if me != 0 && other_users_can_enter(&dir) {
                    activity.complete = false;
                }
                continue;
            }
            if let Some(path) = held_path(&proc_dir, &dir) {
                let name = std::fs::read_to_string(proc_dir.join("comm")).map(|s| s.trim().to_string()).unwrap_or_default();
                activity.holders.push(Holder { pid, name, path });
            }
        }
        activity
    }

    fn other_users_can_enter(dir: &Path) -> bool {
        // Walk up: one ancestor closed to group and others is enough to keep everyone else out.
        let mut current = Some(dir);
        while let Some(p) = current {
            if let Ok(md) = std::fs::metadata(p) {
                if md.mode() & 0o011 == 0 {
                    return false;
                }
            }
            current = p.parent();
        }
        true
    }

    fn held_path(proc_dir: &Path, dir: &Path) -> Option<PathBuf> {
        if let Ok(cwd) = std::fs::read_link(proc_dir.join("cwd")) {
            if cwd.starts_with(dir) {
                return Some(cwd);
            }
        }
        if let Ok(fds) = std::fs::read_dir(proc_dir.join("fd")) {
            for fd in fds.flatten() {
                if let Ok(target) = std::fs::read_link(fd.path()) {
                    if target.starts_with(dir) {
                        return Some(target);
                    }
                }
            }
        }
        // Executables and libraries mapped from the directory (a binary run from `target/`).
        let maps = std::fs::read_to_string(proc_dir.join("maps")).ok()?;
        let prefix = dir.to_str()?;
        maps.lines().filter_map(|l| l.find('/').map(|i| &l[i..])).find(|p| Path::new(p).starts_with(prefix)).map(PathBuf::from)
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;

    /// There is no unprivileged, reliable way to list open files here, so the answer is always
    /// incomplete and callers must obtain an explicit confirmation that the directory is idle.
    pub fn holders_of(_dir: &Path) -> Activity {
        Activity { holders: Vec::new(), complete: false }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn sees_a_process_working_in_the_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(holders_of(dir.path()).holders.is_empty());
        let mut child = std::process::Command::new("sleep").arg("30").current_dir(dir.path()).spawn().expect("spawn sleep");
        // The child needs a moment to chdir after fork.
        let mut found = Vec::new();
        for _ in 0..50 {
            found = holders_of(dir.path()).holders;
            if !found.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pid, child.id());
        assert_eq!(found[0].name, "sleep");
    }
}
