//! Inspecting, starting and stopping Slimmy mounts from the outside (daemon, CLI, tests).

use slimmy_core::{Error, Result};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// State of a path that is expected to be a Slimmy mount point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MountState {
    /// A Slimmy filesystem is mounted and answering.
    Mounted,
    /// Nothing is mounted there.
    NotMounted,
    /// The mount is registered but its process died ("transport endpoint is not connected").
    Stale,
}

/// Look the path up in the mount table, then make sure the filesystem actually answers.
pub fn state(mount_point: &Path) -> MountState {
    if !is_registered(mount_point) {
        return MountState::NotMounted;
    }
    if answers(mount_point) { MountState::Mounted } else { MountState::Stale }
}

/// Whether the mount table has a Slimmy filesystem at this path, answering or not. Never asks the
/// filesystem itself, so the process that serves it can call this.
pub(crate) fn is_registered(mount_point: &Path) -> bool {
    slimmy_platform::volumes::all_mount_points()
        .iter()
        .any(|(path, fs_type)| path == mount_point && fs_type == slimmy_platform::volumes::SLIMMY_FUSE_TYPE)
}

/// Ask the filesystem something the kernel never answers from its caches: `statfs` always
/// reaches the serving process, where `stat` may be served from cached attributes for a while
/// after that process died.
fn answers(mount_point: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let Ok(path) = std::ffi::CString::new(mount_point.as_os_str().as_bytes()) else { return false };
        let mut out = std::mem::MaybeUninit::<libc::statvfs>::uninit();
        // SAFETY: `path` is a valid NUL-terminated string and `out` is a writable statvfs buffer.
        unsafe { libc::statvfs(path.as_ptr(), out.as_mut_ptr()) == 0 }
    }
    #[cfg(not(unix))]
    {
        std::fs::metadata(mount_point).is_ok()
    }
}

/// Path of the `slimmy-fs` helper: next to the current executable, else in `PATH`.
pub fn helper_path() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("SLIMMY_FS_BIN") {
        return Some(PathBuf::from(explicit));
    }
    let sibling = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("slimmy-fs")));
    match sibling {
        Some(path) if path.is_file() => Some(path),
        _ => slimmy_platform::which("slimmy-fs"),
    }
}

#[derive(Debug, Clone, Default)]
pub struct MountRequest {
    pub store: PathBuf,
    pub mount_point: PathBuf,
    pub codec: Option<String>,
    pub level: Option<i32>,
    pub cache_mib: Option<u32>,
    /// Keep the directory under the mount sealed (mode 000). Used for every managed directory.
    pub guard: bool,
    pub log_file: Option<PathBuf>,
    /// Explicit helper executable; found next to the current one or in `PATH` when unset.
    pub helper: Option<PathBuf>,
    /// Extra arguments for the helper (used by tests and benchmarks).
    pub extra_args: Vec<String>,
}

/// Size from which the log of mount helpers is set aside for a new one.
const MAX_MOUNT_LOG: u64 = 1 << 20;

/// Send the helper's errors to the log at `path`. One that grew too big becomes `<path>.old`,
/// replacing the previous one, so that repeated failures never fill the disk.
fn mount_log(command: &mut Command, path: Option<&Path>) -> Option<(File, u64)> {
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let path = path?;
    if std::fs::metadata(path).is_ok_and(|md| md.len() >= MAX_MOUNT_LOG) {
        let mut old = path.as_os_str().to_owned();
        old.push(".old");
        let _ = std::fs::rename(path, old);
    }
    let file = OpenOptions::new().read(true).create(true).append(true).open(path).ok()?;
    let offset = file.metadata().ok()?.len();
    command.stderr(Stdio::from(file.try_clone().ok()?));
    Some((file, offset))
}

fn mount_exit(status: ExitStatus, log: Option<(File, u64)>) -> Error {
    // Read only this attempt's output, and cap the amount read from the append-only log.
    let detail = log.and_then(|(mut file, offset)| {
        let length = file.metadata().ok()?.len();
        let start = offset.max(length.saturating_sub(16 * 1024));
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        file.take(length.saturating_sub(start)).read_to_end(&mut bytes).ok()?;
        String::from_utf8_lossy(&bytes).lines().rev().find_map(|line| line.strip_prefix("slimmy-fs: ").map(str::to_owned))
    });
    let detail = detail.unwrap_or_else(|| format!("slimmy-fs exited before the mount was ready ({status})"));
    match status.code() {
        Some(code) if code == Error::Refused(String::new()).exit_code() => {
            Error::Refused(detail.strip_prefix("refused by a safety rule: ").unwrap_or(&detail).to_owned())
        }
        Some(code) if code == Error::Unsupported(String::new()).exit_code() => Error::Unsupported(detail),
        _ => Error::io("starting slimmy-fs", io::Error::other(detail)),
    }
}

/// Start a detached `slimmy-fs` process and wait until the mount answers. The process is its
/// own session leader: it outlives the caller, which is what keeps files reachable when the
/// daemon or the desktop app stops.
pub fn start(request: &MountRequest) -> Result<u32> {
    if state(&request.mount_point) == MountState::Mounted {
        return Err(Error::Busy(format!("{} is already mounted", request.mount_point.display())));
    }
    let helper = request.helper.clone().or_else(helper_path).ok_or_else(|| Error::NotFound("the slimmy-fs helper".into()))?;
    let mut command = Command::new(helper);
    command.arg("mount").arg(&request.store).arg(&request.mount_point).args(&request.extra_args);
    if let Some(codec) = &request.codec {
        command.args(["--codec", codec]);
    }
    if let Some(level) = request.level {
        command.args(["--level", &level.to_string()]);
    }
    if request.guard {
        command.arg("--guard");
    }
    if let Some(cache) = request.cache_mib {
        command.args(["--cache-mib", &cache.to_string()]);
    }
    let log = mount_log(&mut command, request.log_file.as_deref());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and is the only call made between fork and exec.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    let mut child = command.spawn().map_err(|e| Error::io("starting slimmy-fs", e))?;
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if state(&request.mount_point) == MountState::Mounted {
            // Reap nothing: the child keeps running. Dropping the handle does not kill it.
            return Ok(pid);
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(mount_exit(status, log));
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            return Err(Error::Busy(format!("mounting {} timed out", request.mount_point.display())));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What it takes to start the process serving the members of a shared store.
#[derive(Debug, Clone, Default)]
pub struct GroupRequest {
    pub store: PathBuf,
    /// Members to mount right away, each at its sealed placeholder.
    pub mounts: Vec<(String, PathBuf)>,
    pub codec: Option<String>,
    pub level: Option<i32>,
    pub cache_mib: Option<u32>,
    pub log_file: Option<PathBuf>,
    pub helper: Option<PathBuf>,
}

/// Start a detached `slimmy-fs serve` for a shared store and wait until each requested member
/// is mounted. Like [`start`], the process outlives the caller.
pub fn start_group(request: &GroupRequest) -> Result<u32> {
    if let Some((_, path)) = request.mounts.iter().find(|(_, path)| state(path) == MountState::Mounted) {
        return Err(Error::Busy(format!("{} is already mounted", path.display())));
    }
    let helper = request.helper.clone().or_else(helper_path).ok_or_else(|| Error::NotFound("the slimmy-fs helper".into()))?;
    let mut command = Command::new(helper);
    command.arg("serve").arg(&request.store);
    for (member, path) in &request.mounts {
        let mut pair = std::ffi::OsString::from(format!("{member}="));
        pair.push(path.as_os_str());
        command.arg("--mount").arg(pair);
    }
    if let Some(codec) = &request.codec {
        command.args(["--codec", codec]);
    }
    if let Some(level) = request.level {
        command.args(["--level", &level.to_string()]);
    }
    if let Some(cache) = request.cache_mib {
        command.args(["--cache-mib", &cache.to_string()]);
    }
    let log = mount_log(&mut command, request.log_file.as_deref());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and is the only call made between fork and exec.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    let mut child = command.spawn().map_err(|e| Error::io("starting slimmy-fs", e))?;
    let pid = child.id();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if request.mounts.iter().all(|(_, path)| state(path) == MountState::Mounted) {
            return Ok(pid);
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(mount_exit(status, log));
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            return Err(Error::Busy(format!("mounting the members of {} timed out", request.store.display())));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn fusermount() -> Option<PathBuf> {
    slimmy_platform::which("fusermount3").or_else(|| slimmy_platform::which("fusermount"))
}

/// Unmount cleanly. Fails with `Busy` while files are open inside; nothing is forced.
pub fn stop(mount_point: &Path) -> Result<()> {
    match state(mount_point) {
        MountState::NotMounted => return Ok(()),
        MountState::Stale => return detach_stale(mount_point),
        MountState::Mounted => {}
    }
    let tool = fusermount().ok_or_else(|| Error::NotFound("fusermount3".into()))?;
    // The kernel releases a closed file asynchronously (later still when it was memory-mapped
    // or has pages under writeback), so "busy" right after the last close is often transient.
    let patience = Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new(&tool).arg("-u").arg(mount_point).stdin(Stdio::null()).output().map_err(|e| Error::io("fusermount3", e))?;
        if output.status.success() {
            break;
        }
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if !message.contains("busy") {
            return Err(Error::Unsupported(message));
        }
        if Instant::now() > patience {
            return Err(Error::Busy(format!("{} is in use", mount_point.display())));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // The helper syncs and closes the store after the kernel lets go; wait for it to finish.
    let deadline = Instant::now() + Duration::from_secs(60);
    while state(mount_point) != MountState::NotMounted && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

/// Remove the leftover of a mount whose process died, so it can be mounted again.
pub fn detach_stale(mount_point: &Path) -> Result<()> {
    let tool = fusermount().ok_or_else(|| Error::NotFound("fusermount3".into()))?;
    let status = Command::new(tool).arg("-u").arg("-z").arg(mount_point).stdin(Stdio::null()).stderr(Stdio::null()).status();
    match status {
        Ok(s) if s.success() => Ok(()),
        _ => Err(Error::Busy(format!("could not detach the stale mount at {}", mount_point.display()))),
    }
}

/// Wait until no process holds the store's lock any more (the helper has fully exited).
#[cfg(unix)]
pub fn wait_store_released(store: &Path, timeout: Duration) -> bool {
    use std::os::fd::AsRawFd;
    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(store.join("LOCK")) {
            // SAFETY: `file` is an open descriptor; the lock is released when it is dropped.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return true;
            }
        } else {
            return true;
        }
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Without FUSE there is no helper to wait for.
#[cfg(not(unix))]
pub fn wait_store_released(_: &Path, _: Duration) -> bool {
    true
}

/// Create the sealed placeholder a managed directory is mounted on.
#[cfg(unix)]
pub fn create_placeholder(path: &Path) -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o000).create(path).map_err(|e| Error::io(path.display().to_string(), e))
}

/// True when `path` is a sealed placeholder: a directory of ours, closed to everyone, with
/// nothing mounted on it.
#[cfg(unix)]
pub fn is_placeholder(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    state(path) == MountState::NotMounted
        && std::fs::symlink_metadata(path).is_ok_and(|md| md.is_dir() && md.mode() & 0o777 == 0 && md.uid() == slimmy_platform::current_uid())
}

/// Remove a sealed placeholder. Fails if anything was put inside it: nothing is ever deleted.
#[cfg(unix)]
pub fn remove_placeholder(path: &Path) -> Result<()> {
    if !is_placeholder(path) {
        return Err(Error::Refused(format!("{} is not a Slimmy placeholder", path.display())));
    }
    std::fs::remove_dir(path).map_err(|e| Error::io(path.display().to_string(), e))
}

/// Managed directories need FUSE: there are no placeholders where it is not supported.
#[cfg(not(unix))]
pub fn create_placeholder(path: &Path) -> Result<()> {
    Err(Error::Unsupported(format!("{}: managed directories need FUSE, which this system does not have", path.display())))
}

#[cfg(not(unix))]
pub fn is_placeholder(_: &Path) -> bool {
    false
}

#[cfg(not(unix))]
pub fn remove_placeholder(path: &Path) -> Result<()> {
    Err(Error::Refused(format!("{} is not a Slimmy placeholder", path.display())))
}
