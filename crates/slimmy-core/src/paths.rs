//! Locations of Slimmy's own files. Every location can be redirected with an environment
//! variable so tests and containers never touch the real user profile.

use std::path::{Path, PathBuf};

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn home_dir() -> Option<PathBuf> {
    env_path("SLIMMY_HOME_OVERRIDE").or_else(|| env_path("HOME")).or_else(|| env_path("USERPROFILE"))
}

fn base(slimmy_var: &str, xdg_var: &str, unix_fallback: &str, mac: &str, windows_var: &str) -> PathBuf {
    if let Some(p) = env_path(slimmy_var) {
        return p;
    }
    let home = home_dir().unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        home.join(mac).join("Slimmy")
    } else if cfg!(windows) {
        env_path(windows_var).unwrap_or(home).join("Slimmy")
    } else {
        env_path(xdg_var).unwrap_or_else(|| home.join(unix_fallback)).join("slimmy")
    }
}

/// `config.toml` and user rule files.
pub fn config_dir() -> PathBuf {
    base("SLIMMY_CONFIG_DIR", "XDG_CONFIG_HOME", ".config", "Library/Application Support", "APPDATA")
}

/// State database, journals and managed stores.
pub fn data_dir() -> PathBuf {
    base("SLIMMY_DATA_DIR", "XDG_DATA_HOME", ".local/share", "Library/Application Support", "LOCALAPPDATA")
}

/// Sockets and pid files. Private to the user.
pub fn runtime_dir() -> PathBuf {
    if let Some(p) = env_path("SLIMMY_RUNTIME_DIR") {
        return p;
    }
    if cfg!(all(unix, not(target_os = "macos")))
        && let Some(p) = env_path("XDG_RUNTIME_DIR")
    {
        return p.join("slimmy");
    }
    data_dir().join("run")
}

pub fn config_file() -> PathBuf {
    config_dir().join("config.toml")
}

pub fn rules_dir() -> PathBuf {
    config_dir().join("rules")
}

pub fn state_db() -> PathBuf {
    data_dir().join("state.db")
}

pub fn stores_dir() -> PathBuf {
    data_dir().join("stores")
}

pub fn log_dir() -> PathBuf {
    data_dir().join("logs")
}

pub fn socket_path() -> PathBuf {
    runtime_dir().join("daemon.sock")
}

/// Expand a leading `~` to the home directory.
pub fn expand_tilde(path: &Path) -> PathBuf {
    let Ok(rest) = path.strip_prefix("~") else { return path.to_path_buf() };
    match home_dir() {
        Some(home) => home.join(rest),
        None => path.to_path_buf(),
    }
}

/// Lexically normalize a path (no filesystem access): resolves `.` and `..` components.
pub fn normalize(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                // Above the root there is only the root; a relative path keeps its `..`.
                if !out.pop() && !out.has_root() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The absolute path without symbolic links, like [`std::fs::canonicalize`], but in the form
/// people write: on Windows, without the `\\?\` prefix when the path means the same without it.
pub fn canonical(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path).map(plain)
}

/// `\\?\C:\dir` becomes `C:\dir` when that is the same path: short enough, and no component
/// that Windows would read differently without the prefix (a device name such as `CON`, or a
/// trailing dot or space). Anything else, and every path elsewhere, is returned as it is.
#[cfg(windows)]
pub fn plain(path: PathBuf) -> PathBuf {
    use std::path::{Component, Prefix};
    let Some(text) = path.to_str() else { return path };
    let Some(Component::Prefix(prefix)) = path.components().next() else { return path };
    if !matches!(prefix.kind(), Prefix::VerbatimDisk(_)) {
        return path;
    }
    let Some(rest) = text.strip_prefix(r"\\?\") else { return path };
    const DEVICES: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5",
        "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let unusual = rest.split('\\').skip(1).any(|part| {
        let stem = part.split('.').next().unwrap_or(part).trim_end();
        part.ends_with('.') || part.ends_with(' ') || DEVICES.iter().any(|d| d.eq_ignore_ascii_case(stem)) || part.contains('/')
    });
    if rest.len() >= 260 || unusual { path } else { PathBuf::from(rest) }
}

#[cfg(not(windows))]
pub fn plain(path: PathBuf) -> PathBuf {
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_lexically() {
        assert_eq!(normalize(Path::new("/a/b/../c/./d")), PathBuf::from("/a/c/d"));
        assert_eq!(normalize(Path::new("/a/../..")), PathBuf::from("/"));
    }

    #[test]
    fn canonical_paths_exist_and_are_absolute() {
        let here = canonical(Path::new(".")).expect("current directory");
        assert!(here.is_absolute());
        assert!(here.is_dir());
        assert!(!here.to_string_lossy().starts_with(r"\\?\"));
    }

    #[cfg(windows)]
    #[test]
    fn verbatim_prefixes_go_when_they_change_nothing() {
        assert_eq!(plain(PathBuf::from(r"\\?\C:\Users\me\code")), PathBuf::from(r"C:\Users\me\code"));
        assert_eq!(plain(PathBuf::from(r"\\?\C:\dir\con.txt")), PathBuf::from(r"\\?\C:\dir\con.txt"));
        assert_eq!(plain(PathBuf::from(r"\\?\C:\dir\trailing.")), PathBuf::from(r"\\?\C:\dir\trailing."));
        assert_eq!(plain(PathBuf::from(r"\\?\UNC\server\share")), PathBuf::from(r"\\?\UNC\server\share"));
        assert_eq!(plain(PathBuf::from(r"C:\plain")), PathBuf::from(r"C:\plain"));
    }
}
