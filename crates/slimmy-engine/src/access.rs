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

/// Runs the only two privileged commands Slimmy ever needs. Replaced in tests: nothing privileged
/// runs there.
pub trait Elevate: Send + Sync {
    /// Make `uid:gid` the owner of everything below each of `paths`, without following links,
    /// in one privileged command: the administrator is asked once for all of them.
    fn chown_trees(&self, paths: &[PathBuf], uid: u32, gid: u32) -> Result<()>;

    /// Run the system's TRIM service, and wait for it. With `ask` off, the administrator is not
    /// asked for.
    fn trim(&self, ask: bool) -> Result<()>;
}

/// The system's own way to ask for the administrator.
pub struct SystemElevate;

impl Elevate for SystemElevate {
    fn trim(&self, ask: bool) -> Result<()> {
        slimmy_platform::disk::trim_now(ask)
    }

    #[cfg(target_os = "linux")]
    fn chown_trees(&self, paths: &[PathBuf], uid: u32, gid: u32) -> Result<()> {
        let chown =
            ["/usr/bin/chown", "/bin/chown"].into_iter().map(Path::new).find(|p| p.exists()).ok_or_else(|| Error::NotFound("chown".into()))?;
        // A fixed command, no shell: polkit shows it in its dialog as it will run.
        let status = std::process::Command::new("pkexec")
            .args(chown_args(chown, paths, uid, gid))
            .stdin(std::process::Stdio::null())
            .status()
            .map_err(|e| Error::io("pkexec", e))?;
        match status.code() {
            Some(0) => Ok(()),
            // pkexec: 126 dismissed or not authorized, 127 authentication failed.
            Some(126 | 127) => Err(Error::Refused("the administrator password was not given".into())),
            _ => Err(Error::PermissionDenied(format!("could not give {} back to its user ({status})", list(paths)))),
        }
    }

    #[cfg(target_os = "macos")]
    fn chown_trees(&self, paths: &[PathBuf], uid: u32, gid: u32) -> Result<()> {
        // The arguments travel as argv and are quoted by AppleScript itself: nothing of a path
        // is ever read as a command.
        let status = std::process::Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "set command to \"/usr/sbin/chown -R -h \" & quoted form of item 1 of argv",
                "-e",
                "repeat with i from 2 to count of argv",
                "-e",
                "set command to command & \" \" & quoted form of item i of argv",
                "-e",
                "end repeat",
                "-e",
                "do shell script command with administrator privileges",
                "-e",
                "end run",
                &format!("{uid}:{gid}"),
            ])
            .args(paths)
            .stdin(std::process::Stdio::null())
            .status()
            .map_err(|e| Error::io("osascript", e))?;
        if status.success() { Ok(()) } else { Err(Error::Refused("the administrator password was not given".into())) }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn chown_trees(&self, paths: &[PathBuf], _: u32, _: u32) -> Result<()> {
        Err(Error::Unsupported(format!("{}: changing owners is not supported here", list(paths))))
    }
}

/// The arguments of pkexec: one chown for every directory, which is one password.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn chown_args(chown: &Path, paths: &[PathBuf], uid: u32, gid: u32) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = vec![chown.into()];
    args.extend(["-R", "-P", "--no-dereference"].map(Into::into));
    args.push(format!("{uid}:{gid}").into());
    args.push("--".into());
    args.extend(paths.iter().map(|p| p.as_os_str().to_owned()));
    args
}

/// The paths of a message, one after the other.
fn list(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
}

/// The error of one command, for each of the directories it was run for.
fn same(e: &Error) -> Error {
    match e {
        Error::Refused(m) => Error::Refused(m.clone()),
        Error::Unsupported(m) => Error::Unsupported(m.clone()),
        Error::NotFound(m) => Error::NotFound(m.clone()),
        other => Error::PermissionDenied(other.to_string()),
    }
}

/// What giving one directory back took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixed {
    /// Only directories of the user's had to be opened again.
    Opened,
    /// Part of it belonged to another user: the administrator made the user its owner.
    WithPassword,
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
    /// Give the content of the regenerable directories `paths` back to this user: open their
    /// closed directories, then, if other users own part of them, ask the system once to make
    /// the user their owner. Each is checked again right before anything is changed; the
    /// result comes per directory, in the same order.
    pub(crate) fn fix_access(&self, paths: &[&Path], cancel: &CancelToken) -> Vec<Result<Fixed>> {
        let mut out: Vec<Result<Fixed>> = Vec::with_capacity(paths.len());
        let mut foreign: Vec<usize> = Vec::new();
        for (i, path) in paths.iter().enumerate() {
            match self.check_fixable(path).and_then(|()| self.open_closed(path, cancel)) {
                Ok(true) => {
                    foreign.push(i);
                    out.push(Ok(Fixed::WithPassword));
                }
                Ok(false) => out.push(Ok(Fixed::Opened)),
                Err(e) => out.push(Err(e)),
            }
        }
        if !foreign.is_empty() {
            let owned: Vec<PathBuf> = foreign.iter().map(|&i| paths[i].to_path_buf()).collect();
            if let Err(e) = self.elevate.chown_trees(&owned, self.uid, slimmy_platform::current_gid()) {
                for &i in &foreign {
                    out[i] = Err(same(&e));
                }
            }
        }
        for (i, path) in paths.iter().enumerate() {
            if out[i].is_ok() {
                #[cfg(unix)]
                if let Err(e) = slimmy_storage::transfer::check_movable(path) {
                    out[i] = Err(e);
                }
            }
        }
        out
    }

    fn check_fixable(&self, path: &Path) -> Result<()> {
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
        Ok(())
    }

    /// Open the closed directories of the user's below `path`; whether other users own part
    /// of it.
    #[cfg(unix)]
    fn open_closed(&self, path: &Path, cancel: &CancelToken) -> Result<bool> {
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
        Ok(obstacles(path, self.uid, cancel)?.foreign > 0)
    }

    #[cfg(not(unix))]
    fn open_closed(&self, path: &Path, _: &CancelToken) -> Result<bool> {
        Err(Error::Unsupported(format!("{}: not needed on this system", path.display())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_directory_goes_into_one_command() {
        let paths = [PathBuf::from("/home/u/a/node_modules"), PathBuf::from("/home/u/b/-n .next")];
        let args = chown_args(Path::new("/usr/bin/chown"), &paths, 1000, 1000);
        let args: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["/usr/bin/chown", "-R", "-P", "--no-dereference", "1000:1000", "--", "/home/u/a/node_modules", "/home/u/b/-n .next"]);
    }
}
