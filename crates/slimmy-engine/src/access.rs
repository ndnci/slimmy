//! Giving a directory's content back to its user, so that it can be moved or deleted.
//!
//! Two things stop a move halfway: a directory of the user's that is closed (mode 000, often
//! left by an interrupted program), and a directory that belongs to another user, usually root
//! because a container wrote into a bind mount. The first is opened again by the user; the
//! second needs the administrator, asked through the system's own dialog (polkit on Linux, the
//! authorization dialog on macOS). Slimmy never sees the password.

use crate::Engine;
use crate::managed;
use slimmy_core::error::IoContext;
use slimmy_core::progress::CancelToken;
use slimmy_core::{Error, Result};
use std::path::{Path, PathBuf};

/// Runs the one privileged command Slimmy ever needs. Replaced in tests: nothing privileged
/// runs there.
pub trait Elevate: Send + Sync {
    /// Make `uid:gid` the owner of everything below `path`, without following links.
    fn chown_tree(&self, path: &Path, uid: u32, gid: u32) -> Result<()>;
}

/// The system's own way to ask for the administrator.
pub struct SystemElevate;

impl Elevate for SystemElevate {
    #[cfg(target_os = "linux")]
    fn chown_tree(&self, path: &Path, uid: u32, gid: u32) -> Result<()> {
        let chown =
            ["/usr/bin/chown", "/bin/chown"].into_iter().map(Path::new).find(|p| p.exists()).ok_or_else(|| Error::NotFound("chown".into()))?;
        // A fixed command, no shell: polkit shows it in its dialog as it will run.
        let status = std::process::Command::new("pkexec")
            .arg(chown)
            .args(["-R", "-P", "--no-dereference", &format!("{uid}:{gid}"), "--"])
            .arg(path)
            .stdin(std::process::Stdio::null())
            .status()
            .map_err(|e| Error::io("pkexec", e))?;
        match status.code() {
            Some(0) => Ok(()),
            // pkexec: 126 dismissed or not authorized, 127 authentication failed.
            Some(126 | 127) => Err(Error::Refused("the administrator password was not given".into())),
            _ => Err(Error::PermissionDenied(format!("could not give {} back to its user ({status})", path.display()))),
        }
    }

    #[cfg(target_os = "macos")]
    fn chown_tree(&self, path: &Path, uid: u32, gid: u32) -> Result<()> {
        // The arguments travel as argv and are quoted by AppleScript itself: nothing of the
        // path is ever read as a command.
        let status = std::process::Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "do shell script \"/usr/sbin/chown -R -h \" & quoted form of item 1 of argv & \" \" & quoted form of item 2 of argv with administrator privileges",
                "-e",
                "end run",
                &format!("{uid}:{gid}"),
            ])
            .arg(path)
            .stdin(std::process::Stdio::null())
            .status()
            .map_err(|e| Error::io("osascript", e))?;
        if status.success() { Ok(()) } else { Err(Error::Refused("the administrator password was not given".into())) }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn chown_tree(&self, path: &Path, _: u32, _: u32) -> Result<()> {
        Err(Error::Unsupported(format!("{}: changing owners is not supported here", path.display())))
    }
}

/// What stops a tree from being moved, found by walking it without following links or
/// leaving its filesystem.
#[derive(Debug, Default)]
pub(crate) struct Obstacles {
    /// Directories of this user that it cannot enter or empty, with their mode.
    pub closed: Vec<(PathBuf, u32)>,
    /// Entries of other users.
    pub foreign: usize,
}

#[cfg(unix)]
pub(crate) fn obstacles(root: &Path, uid: u32, cancel: &CancelToken) -> Result<Obstacles> {
    use std::os::unix::fs::MetadataExt;
    let mut out = Obstacles::default();
    let root_md = std::fs::symlink_metadata(root).at(root)?;
    let device = root_md.dev();
    let mut stack = vec![(root.to_path_buf(), root_md)];
    while let Some((dir, md)) = stack.pop() {
        cancel.checkpoint()?;
        let mode = md.mode() & 0o7777;
        if md.uid() != uid {
            out.foreign += 1;
        } else if mode & 0o700 != 0o700 {
            out.closed.push((dir.clone(), mode));
        }
        // What cannot be listed now is listed again once opened (or once it is the user's).
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(child) = std::fs::symlink_metadata(&path) else { continue };
            if child.is_dir() {
                if child.dev() == device {
                    stack.push((path, child));
                }
            } else if child.uid() != uid {
                out.foreign += 1;
            }
        }
    }
    Ok(out)
}

impl Engine {
    /// Give the content of the regenerable directory `path` back to this user: open its closed
    /// directories, then, if other users own part of it, ask the system to make the user their
    /// owner. Checked again right before anything is changed.
    pub(crate) fn fix_access(&self, path: &Path, cancel: &CancelToken) -> Result<()> {
        let refuse = |why: &str| Err(Error::Refused(format!("{}: {why}", path.display())));
        let home = &self.env.home;
        if !path.is_absolute() || !path.starts_with(home) || path == home.as_path() {
            return refuse("only directories inside the home folder are given back");
        }
        if slimmy_core::paths::canonical(path).at(path)? != path {
            return refuse("give the real path (no symbolic link on the way)");
        }
        if std::fs::symlink_metadata(path).at(path)?.file_type().is_symlink() {
            return refuse("a symbolic link");
        }
        let Some(candidate) = self.recognize(path).or_else(|| self.recognize_cache(path)) else {
            return refuse("not recognized by any adapter as a cache, dependency or build directory");
        };
        if !candidate.regenerable {
            return refuse("its content cannot be regenerated by the project's tools");
        }
        let volumes = self.volumes();
        if managed::find(&self.layout, &volumes, self.uid, path).is_some() {
            return refuse("it is managed by Slimmy");
        }
        self.fix_access_unchecked(path, cancel)
    }

    #[cfg(unix)]
    fn fix_access_unchecked(&self, path: &Path, cancel: &CancelToken) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        // A sealed placeholder a failed move may still have to come back to is left to repair.
        let waiting = self.state().failed_paths("adopt-into-store").unwrap_or_default();
        // Opening a directory may reveal closed ones inside: a few rounds at most.
        for _ in 0..8 {
            let found = obstacles(path, self.uid, cancel)?;
            if found.closed.is_empty() {
                break;
            }
            for (dir, mode) in found.closed {
                if slimmy_fuse::mount::is_placeholder(&dir) && waiting.iter().any(|w| Path::new(w) == dir) {
                    return Err(Error::Busy(format!("{} waits for a repair; run the repair first", dir.display())));
                }
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode | 0o700)).at(&dir)?;
            }
        }
        if obstacles(path, self.uid, cancel)?.foreign > 0 {
            self.elevate.chown_tree(path, self.uid, slimmy_platform::current_gid())?;
        }
        slimmy_storage::transfer::check_movable(path)
    }

    #[cfg(not(unix))]
    fn fix_access_unchecked(&self, path: &Path, _: &CancelToken) -> Result<()> {
        Err(Error::Unsupported(format!("{}: not needed on this system", path.display())))
    }
}
