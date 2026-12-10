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
    Snapshot::take().holders_of(dir)
}

/// Everything the current user's processes hold, read once. Checking many directories against
/// one snapshot costs one pass over the process table instead of one per directory.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    processes: Vec<Process>,
    /// Processes of other users exist; their open files cannot be read.
    foreign: bool,
    /// The platform offers a way to list open files at all.
    supported: bool,
}

#[derive(Debug, Clone)]
struct Process {
    pid: u32,
    name: String,
    paths: Vec<PathBuf>,
}

impl Snapshot {
    pub fn take() -> Snapshot {
        imp::snapshot()
    }

    /// Holders of `dir` according to this snapshot.
    pub fn holders_of(&self, dir: &Path) -> Activity {
        if !self.supported {
            return Activity { holders: Vec::new(), complete: false };
        }
        let Ok(dir) = slimmy_core::paths::canonical(dir) else { return Activity { holders: Vec::new(), complete: true } };
        let holders = self
            .processes
            .iter()
            .filter_map(|p| {
                p.paths.iter().find(|path| path.starts_with(&dir)).map(|path| Holder { pid: p.pid, name: p.name.clone(), path: path.clone() })
            })
            .collect();
        // Another user's process could hold files here, and its descriptors are unreadable to
        // us: the answer is incomplete only if such a process could actually enter the directory.
        let complete = !self.foreign || !imp::other_users_can_enter(&dir);
        Activity { holders, complete }
    }

    /// True when some process holds something below `dir`. Cheaper than [`Self::holders_of`]
    /// for a path that is already canonical.
    pub fn is_held(&self, canonical_dir: &Path) -> bool {
        self.processes.iter().any(|p| p.paths.iter().any(|path| path.starts_with(canonical_dir)))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    pub fn snapshot() -> Snapshot {
        let me = crate::current_uid();
        let own_pid = std::process::id();
        let mut snapshot = Snapshot { processes: Vec::new(), foreign: false, supported: true };
        let Ok(entries) = std::fs::read_dir("/proc") else { return Snapshot::default() };
        for entry in entries.flatten() {
            let Some(pid) = entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if pid == own_pid {
                continue;
            }
            let proc_dir = entry.path();
            let Ok(md) = std::fs::metadata(&proc_dir) else { continue };
            if md.uid() != me {
                snapshot.foreign |= me != 0;
                continue;
            }
            let paths = held_paths(&proc_dir);
            if !paths.is_empty() {
                let name = std::fs::read_to_string(proc_dir.join("comm")).map(|s| s.trim().to_string()).unwrap_or_default();
                snapshot.processes.push(Process { pid, name, paths });
            }
        }
        snapshot
    }

    pub fn other_users_can_enter(dir: &Path) -> bool {
        // Walk up: one ancestor closed to group and others is enough to keep everyone else out.
        let mut current = Some(dir);
        while let Some(p) = current {
            if let Ok(md) = std::fs::metadata(p)
                && md.mode() & 0o011 == 0
            {
                return false;
            }
            current = p.parent();
        }
        true
    }

    /// Working directory, open files, and files mapped into memory (a binary run from
    /// `target/`, a library loaded from `node_modules`).
    fn held_paths(proc_dir: &Path) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = Vec::new();
        if let Ok(cwd) = std::fs::read_link(proc_dir.join("cwd")) {
            paths.push(cwd);
        }
        if let Ok(fds) = std::fs::read_dir(proc_dir.join("fd")) {
            paths.extend(fds.flatten().filter_map(|fd| std::fs::read_link(fd.path()).ok()).filter(|target| target.is_absolute()));
        }
        if let Ok(maps) = std::fs::read_to_string(proc_dir.join("maps")) {
            let mut last = "";
            for path in maps.lines().filter_map(|l| l.find('/').map(|i| &l[i..])) {
                // Consecutive mappings of one file are the rule; skip the repeats.
                if path != last {
                    paths.push(PathBuf::from(path));
                    last = path;
                }
            }
        }
        paths.sort();
        paths.dedup();
        paths
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;

    /// There is no unprivileged, reliable way to list open files here, so the answer is always
    /// incomplete and callers must obtain an explicit confirmation that the directory is idle.
    pub fn snapshot() -> Snapshot {
        Snapshot::default()
    }

    pub fn other_users_can_enter(_dir: &Path) -> bool {
        true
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

    #[test]
    fn one_snapshot_answers_for_many_directories() {
        let busy = tempfile::tempdir().expect("tempdir");
        let idle = tempfile::tempdir().expect("tempdir");
        let file = std::fs::File::create(busy.path().join("open.log")).expect("create");
        let mut child = std::process::Command::new("sleep").arg("30").stdout(file).spawn().expect("spawn sleep");
        let snapshot = Snapshot::take();
        let _ = child.kill();
        let _ = child.wait();
        let holders = snapshot.holders_of(busy.path()).holders;
        assert_eq!(holders.len(), 1, "an open file below the directory counts");
        assert!(holders[0].path.ends_with("open.log"));
        assert!(snapshot.is_held(&std::fs::canonicalize(busy.path()).expect("canonical")));
        assert!(snapshot.holders_of(idle.path()).holders.is_empty());
        assert!(!snapshot.is_held(&std::fs::canonicalize(idle.path()).expect("canonical")));
    }
}
