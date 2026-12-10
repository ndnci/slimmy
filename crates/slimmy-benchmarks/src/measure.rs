//! Running a command and measuring what it cost: wall-clock time, CPU time of the whole
//! process tree, and peak memory, all as the kernel accounts them.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Cost {
    pub wall_ms: f64,
    /// User and system CPU time of the command and every process it waited for.
    pub user_ms: f64,
    pub sys_ms: f64,
    /// Largest resident set of any single process in the tree.
    pub max_rss_kib: u64,
    pub success: bool,
}

fn millis(time: libc::timeval) -> f64 {
    time.tv_sec as f64 * 1000.0 + time.tv_usec as f64 / 1000.0
}

/// Wait for `pid` and return its resource usage (children it reaped included).
fn wait_with_usage(pid: u32) -> std::io::Result<(bool, libc::rusage)> {
    let mut status = 0;
    // SAFETY: `status` and `usage` are valid for writes for the duration of the call.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        loop {
            if libc::wait4(pid as libc::pid_t, &mut status, 0, &mut usage) >= 0 {
                return Ok((libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, usage));
            }
            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
    }
}

/// Run a prepared command to completion and measure it.
pub fn run(command: &mut Command) -> std::io::Result<Cost> {
    let started = Instant::now();
    let child = command.spawn()?;
    let (success, usage) = wait_with_usage(child.id())?;
    Ok(Cost {
        wall_ms: started.elapsed().as_secs_f64() * 1000.0,
        user_ms: millis(usage.ru_utime),
        sys_ms: millis(usage.ru_stime),
        max_rss_kib: usage.ru_maxrss as u64,
        success,
    })
}

/// Run a shell line in `dir`, its output appended to `log`.
pub fn shell(line: &str, dir: &Path, env: &[(String, String)], log: &Path) -> std::io::Result<Cost> {
    let open = || std::fs::OpenOptions::new().create(true).append(true).open(log);
    let mut command = Command::new("sh");
    command.arg("-c").arg(line).current_dir(dir).stdin(Stdio::null()).stdout(open()?).stderr(open()?);
    for (key, value) in env {
        command.env(key, value);
    }
    run(&mut command)
}

/// CPU time this process has used so far (user, system), in milliseconds.
pub fn own_cpu_ms() -> (f64, f64) {
    // SAFETY: `usage` is valid for writes; RUSAGE_SELF cannot fail with a valid pointer.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        (millis(usage.ru_utime), millis(usage.ru_stime))
    }
}

/// Peak resident memory of this process, in KiB.
pub fn own_peak_rss_kib() -> u64 {
    // SAFETY: as above.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage.ru_maxrss as u64
    }
}

/// Bytes this process has caused to be sent to the storage layer (`write_bytes` of
/// `/proc/self/io`), or `None` where the kernel does not account it.
pub fn own_written_bytes() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/io").ok()?;
    text.lines().find_map(|line| line.strip_prefix("write_bytes:")?.trim().parse().ok())
}

/// Ask the kernel to forget the cached pages of one file, so the next read is served by the
/// filesystem again. Works without privileges on one's own files. Linux only: the cold-cache
/// measurements that use it need FUSE, which Slimmy supports only there.
pub fn evict(file: &std::fs::File) {
    let _ = file.sync_all();
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: the descriptor is open for the duration of the call.
        unsafe {
            libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
        }
    }
}

/// Allocated bytes and file count below `dir`, each inode once.
pub fn disk_usage(dir: &Path) -> (u64, u64, u64) {
    slimmy_engine::fingerprint(dir, &slimmy_core::progress::CancelToken::new()).map(|f| (f.logical, f.physical, f.files)).unwrap_or((0, 0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_measured_and_its_failure_reported() {
        let dir = tempfile::tempdir().expect("tempdir");
        let log = dir.path().join("log");
        let ok = shell("echo hello; i=0; while [ $i -lt 20000 ]; do i=$((i+1)); done", dir.path(), &[], &log).expect("run");
        assert!(ok.success && ok.wall_ms > 0.0 && ok.user_ms + ok.sys_ms > 0.0 && ok.max_rss_kib > 0);
        assert!(std::fs::read_to_string(&log).expect("log").contains("hello"));
        let failed = shell("exit 3", dir.path(), &[("X".into(), "1".into())], &log).expect("run");
        assert!(!failed.success);
        assert!(own_peak_rss_kib() > 0);
    }
}
