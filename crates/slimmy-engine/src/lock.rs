//! One writer at a time. Every process that changes managed data (the daemon, the CLI, the
//! desktop app working without a daemon) takes this lock first, so two of them can never
//! migrate, restore or clean at the same moment. Reading needs no lock.

use slimmy_core::{Error, Result};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

/// What the daemon's mount supervision writes in the lock. It is short work, bounded by the time
/// a mount helper takes to start, so others wait for it instead of reporting a busy machine.
pub const MOUNT_CHECK: &str = "checking mounts";

/// Held for the duration of a job; released when dropped, or by the kernel if the process dies.
#[derive(Debug)]
pub struct JobLock {
    file: File,
}

/// An exclusive lock on the whole file, without waiting: `flock` on Unix, `LockFileEx` on
/// Windows. Released when the file is closed, including by the kernel when the process dies.
fn try_lock(file: &File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(error)) => Err(error),
    }
}

impl JobLock {
    /// Take the lock at `path` for a job described by `what`, or fail with [`Error::Busy`]
    /// naming whoever holds it.
    pub fn acquire(path: &Path, what: &str) -> Result<JobLock> {
        let io = |e| Error::io(path.display().to_string(), e);
        if let Some(parent) = path.parent() {
            slimmy_platform::safefs::create_private_dir(parent)?;
        }
        let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(io)?;
        if !try_lock(&file).map_err(io)? {
            let mut holder = String::new();
            let _ = file.read_to_string(&mut holder);
            let holder = holder.trim();
            return Err(Error::Busy(if holder.is_empty() {
                "another Slimmy operation is running".to_string()
            } else {
                format!("another Slimmy operation is running ({holder})")
            }));
        }
        // Who holds it, for the message above. Informative only: the lock is the file lock. (On
        // Windows the lock also keeps others from reading the file, so they get the plain message.)
        file.set_len(0).map_err(io)?;
        file.seek(SeekFrom::Start(0)).map_err(io)?;
        write!(file, "{what}, pid {}", std::process::id()).map_err(io)?;
        file.flush().map_err(io)?;
        Ok(JobLock { file })
    }
}

impl Drop for JobLock {
    fn drop(&mut self) {
        let _ = self.file.set_len(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_job_is_refused_until_the_first_ends() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("data/jobs.lock");
        let first = JobLock::acquire(&path, "optimize").expect("first");
        match JobLock::acquire(&path, "restore") {
            Err(Error::Busy(message)) => {
                assert!(!cfg!(unix) || (message.contains("optimize") && message.contains(&std::process::id().to_string())), "{message}")
            }
            other => panic!("{other:?}"),
        }
        drop(first);
        let second = JobLock::acquire(&path, "restore").expect("second");
        drop(second);
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "");
    }
}
