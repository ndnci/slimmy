//! Operating-system integration: volumes and their probed capabilities, file identity and
//! physical sizes, activity detection, resource pressure, safe filesystem primitives and
//! service registration.
//!
//! Linux is the reference platform. macOS and Windows implement what can be done safely and
//! report the rest as unavailable instead of guessing.

pub mod activity;
pub mod disk;
pub mod extents;
pub mod fsmeta;
pub mod notify;
pub mod resources;
pub mod safefs;
pub mod service;
pub mod volumes;

pub use fsmeta::{FileId, FileMeta};
pub use volumes::{list_volumes, volume_for};

/// Numeric id of the user running this process (0 on platforms without the concept).
pub fn current_uid() -> u32 {
    #[cfg(unix)]
    {
        rustix::process::getuid().as_raw()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

/// Numeric id of the primary group of the user running this process (0 where there is none).
pub fn current_gid() -> u32 {
    #[cfg(unix)]
    {
        rustix::process::getgid().as_raw()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

/// Seconds since the Unix epoch.
pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Find an executable in `PATH` without running it.
pub fn which(program: &str) -> Option<std::path::PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).find_map(|dir| {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
        let exe = dir.join(format!("{program}.exe"));
        (cfg!(windows) && exe.is_file()).then_some(exe)
    })
}
