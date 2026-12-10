//! Registration of the daemon with the session's service manager: a systemd user unit on
//! Linux, a launchd agent on macOS and a logon task on Windows. The daemon always runs as the
//! user, never as root.

use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result, paths};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const SYSTEMD_UNIT: &str = "slimmy.service";
pub const LAUNCHD_LABEL: &str = "io.github.ndnci.slimmy";
pub const WINDOWS_TASK: &str = "Slimmy";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceState {
    NotInstalled,
    Installed,
    Running,
    /// No supported service manager in this session (containers, minimal servers).
    Unavailable,
}

/// Where the service definition lives for the current platform.
pub fn definition_path() -> Option<PathBuf> {
    let home = paths::home_dir()?;
    if cfg!(target_os = "macos") {
        Some(home.join("Library/LaunchAgents").join(format!("{LAUNCHD_LABEL}.plist")))
    } else if cfg!(target_os = "linux") {
        let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
        Some(base.join("systemd/user").join(SYSTEMD_UNIT))
    } else {
        None
    }
}

/// systemd user unit. `KillMode=process` keeps mount helpers alive when the daemon stops, so
/// stopping automation never cuts access to managed files.
pub fn systemd_unit(daemon: &Path) -> String {
    format!(
        "[Unit]\n\
         Description=Slimmy storage optimization daemon\n\
         Documentation=https://ndnci.github.io/slimmy/\n\
         \n\
         [Service]\n\
         Type=simple\n\
         ExecStart=\"{}\" run\n\
         Restart=on-failure\n\
         RestartSec=5\n\
         KillMode=process\n\
         Nice=10\n\
         IOSchedulingClass=idle\n\
         NoNewPrivileges=yes\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        daemon.display()
    )
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn launchd_plist(daemon: &Path) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         \t<key>Label</key><string>{LAUNCHD_LABEL}</string>\n\
         \t<key>ProgramArguments</key><array><string>{}</string><string>run</string></array>\n\
         \t<key>RunAtLoad</key><true/>\n\
         \t<key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>\n\
         \t<key>ProcessType</key><string>Background</string>\n\
         \t<key>LowPriorityIO</key><true/>\n\
         </dict>\n</plist>\n",
        xml_escape(&daemon.to_string_lossy())
    )
}

fn run(program: &str, args: &[&str]) -> Option<bool> {
    Command::new(program).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().ok().map(|s| s.success())
}

fn systemd_user_available() -> bool {
    crate::which("systemctl").is_some() && run("systemctl", &["--user", "show-environment"]) == Some(true)
}

pub fn state() -> ServiceState {
    if cfg!(target_os = "linux") {
        if !systemd_user_available() {
            return ServiceState::Unavailable;
        }
        if !definition_path().is_some_and(|p| p.exists()) {
            return ServiceState::NotInstalled;
        }
        if run("systemctl", &["--user", "is-active", "--quiet", SYSTEMD_UNIT]) == Some(true) {
            ServiceState::Running
        } else {
            ServiceState::Installed
        }
    } else if cfg!(target_os = "macos") {
        if !definition_path().is_some_and(|p| p.exists()) {
            return ServiceState::NotInstalled;
        }
        let target = format!("gui/{}/{LAUNCHD_LABEL}", crate::current_uid());
        if run("launchctl", &["print", &target]) == Some(true) { ServiceState::Running } else { ServiceState::Installed }
    } else if cfg!(windows) {
        match run("schtasks", &["/Query", "/TN", WINDOWS_TASK]) {
            Some(true) => ServiceState::Installed,
            Some(false) => ServiceState::NotInstalled,
            None => ServiceState::Unavailable,
        }
    } else {
        ServiceState::Unavailable
    }
}

fn check(ok: Option<bool>, what: &str) -> Result<()> {
    match ok {
        Some(true) => Ok(()),
        Some(false) => Err(Error::Unsupported(format!("{what} failed"))),
        None => Err(Error::Unsupported(format!("{what}: command not found"))),
    }
}

/// Whether `daemon` lives inside a running AppImage. An AppImage is served from a temporary
/// mount (`APPDIR`) that disappears when it exits, so a service pointing into it would fail
/// at the next login.
fn inside_appimage(daemon: &Path, appdir: Option<&std::ffi::OsStr>) -> bool {
    appdir.is_some_and(|dir| !dir.is_empty() && daemon.starts_with(dir))
}

/// Register the daemon to start with the user's session and start it now.
pub fn install(daemon: &Path) -> Result<()> {
    if !daemon.is_file() {
        return Err(Error::NotFound(format!("daemon executable {}", daemon.display())));
    }
    if inside_appimage(daemon, std::env::var_os("APPDIR").as_deref()) {
        return Err(Error::Unsupported(
            "the daemon runs from an AppImage, which disappears when it closes; install a package or the archive to start it with your session"
                .into(),
        ));
    }
    if cfg!(windows) {
        let command = format!("\"{}\" run", daemon.display());
        return check(
            run("schtasks", &["/Create", "/F", "/SC", "ONLOGON", "/RL", "LIMITED", "/TN", WINDOWS_TASK, "/TR", &command]),
            "schtasks /Create",
        );
    }
    let path = definition_path().ok_or_else(|| Error::Unsupported("no service manager on this platform".into()))?;
    if cfg!(target_os = "linux") && !systemd_user_available() {
        return Err(Error::Unsupported("no systemd user session; run `slimmyd run` from your own supervisor".into()));
    }
    let parent = path.parent().ok_or_else(|| Error::Invalid("service path has no parent".into()))?;
    std::fs::create_dir_all(parent).at(parent)?;
    let body = if cfg!(target_os = "macos") { launchd_plist(daemon) } else { systemd_unit(daemon) };
    std::fs::write(&path, body).at(&path)?;
    if cfg!(target_os = "macos") {
        let domain = format!("gui/{}", crate::current_uid());
        let _ = run("launchctl", &["bootout", &format!("{domain}/{LAUNCHD_LABEL}")]);
        check(run("launchctl", &["bootstrap", &domain, &path.to_string_lossy()]), "launchctl bootstrap")
    } else {
        check(run("systemctl", &["--user", "daemon-reload"]), "systemctl daemon-reload")?;
        check(run("systemctl", &["--user", "enable", "--now", SYSTEMD_UNIT]), "systemctl enable")
    }
}

/// Remove the registration. The caller is responsible for checking that no managed mount would
/// be left without supervision first.
pub fn uninstall() -> Result<()> {
    if cfg!(windows) {
        let _ = run("schtasks", &["/Delete", "/F", "/TN", WINDOWS_TASK]);
        return Ok(());
    }
    let Some(path) = definition_path() else { return Ok(()) };
    if cfg!(target_os = "macos") {
        let _ = run("launchctl", &["bootout", &format!("gui/{}/{LAUNCHD_LABEL}", crate::current_uid())]);
    } else if systemd_user_available() {
        let _ = run("systemctl", &["--user", "disable", "--now", SYSTEMD_UNIT]);
    }
    match std::fs::remove_file(&path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(Error::io(path.display().to_string(), e)),
    }
    if cfg!(target_os = "linux") && systemd_user_available() {
        let _ = run("systemctl", &["--user", "daemon-reload"]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_keeps_mount_helpers_alive_and_runs_unprivileged() {
        let unit = systemd_unit(Path::new("/usr/bin/slimmyd"));
        assert!(unit.contains("ExecStart=\"/usr/bin/slimmyd\" run"));
        assert!(unit.contains("KillMode=process"));
        assert!(unit.contains("NoNewPrivileges=yes"));
        assert!(unit.contains("WantedBy=default.target"), "a user unit, not a system one");
    }

    #[test]
    fn plist_escapes_paths() {
        let plist = launchd_plist(Path::new("/Apps/A&B/slimmyd"));
        assert!(plist.contains("<string>/Apps/A&amp;B/slimmyd</string>"));
    }

    #[test]
    fn a_daemon_inside_a_running_appimage_is_not_registered() {
        let appdir = std::ffi::OsStr::new("/tmp/.mount_SlimmyAb12");
        assert!(inside_appimage(Path::new("/tmp/.mount_SlimmyAb12/usr/bin/slimmyd"), Some(appdir)));
        assert!(!inside_appimage(Path::new("/usr/bin/slimmyd"), Some(appdir)));
        assert!(!inside_appimage(Path::new("/usr/bin/slimmyd"), None));
        assert!(!inside_appimage(Path::new("/usr/bin/slimmyd"), Some(std::ffi::OsStr::new(""))));
    }
}
