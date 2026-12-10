//! New versions: finding them, and installing them where Slimmy can do it itself.
//!
//! Releases are listed through GitHub's public API with `curl`, which every supported system
//! ships, so Slimmy links no networking code. The request carries nothing about the machine,
//! and it is made only when the user asks or has turned automatic checks on.
//!
//! Only installations made by `scripts/install.sh` update themselves, by running the installer
//! of the new release, which checks the archive against the release's `SHA256SUMS` before
//! replacing anything. Packages (deb, rpm), the AppImage, the macOS application and the
//! Windows installer are updated the way they were installed: [`Installation::how_to`] gives
//! the command or the page.

use semver::Version;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const REPOSITORY: &str = "ndnci/slimmy";
pub const RELEASES_PAGE: &str = "https://github.com/ndnci/slimmy/releases";
const DAY: i64 = 24 * 3600;

/// The version of the running program.
pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub tag: String,
    /// The release page, with its notes and every package.
    pub url: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub current: String,
    /// The newest release of the channel, whether or not it is newer than `current`.
    pub latest: Option<Release>,
    pub update_available: bool,
    /// Unix time of the check.
    pub checked_at: i64,
}

/// The fields of GitHub's release objects that are used.
#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
}

fn parse(version: &str) -> Option<Version> {
    Version::parse(version.trim_start_matches('v')).ok()
}

/// A pre-release by the project's convention: a version with a suffix (`1.0.0-rc.1`).
pub fn is_prerelease(version: &str) -> bool {
    parse(version).is_none_or(|v| !v.pre.is_empty())
}

/// Whether `channel` (`auto`, `stable`, `pre-release`) offers pre-releases to `current`.
/// `auto` does while the installed version is itself a pre-release.
pub fn wants_prereleases(channel: &str, current: &str) -> bool {
    match channel {
        "pre-release" => true,
        "stable" => false,
        _ => is_prerelease(current),
    }
}

/// Read GitHub's list of releases and compare its newest one with `current`.
pub fn evaluate(json: &[u8], current: &str, channel: &str, now: i64) -> Result<Check> {
    let releases: Vec<GitHubRelease> = serde_json::from_slice(json).map_err(|e| Error::Network(format!("unexpected answer from GitHub: {e}")))?;
    let prereleases = wants_prereleases(channel, current);
    let newest = releases
        .into_iter()
        .filter(|r| !r.draft)
        .filter_map(|r| parse(&r.tag_name).map(|v| (v, r)))
        .map(|(v, r)| {
            let pre = r.prerelease || !v.pre.is_empty();
            (v, r, pre)
        })
        .filter(|(_, _, pre)| prereleases || !pre)
        .max_by(|a, b| a.0.cmp(&b.0));
    let update_available = match (&newest, parse(current)) {
        (Some((latest, _, _)), Some(installed)) => *latest > installed,
        _ => false,
    };
    let latest =
        newest.map(|(v, r, pre)| Release { version: v.to_string(), tag: r.tag_name, url: r.html_url, prerelease: pre, published_at: r.published_at });
    Ok(Check { current: current.to_string(), latest, update_available, checked_at: now })
}

/// Ask GitHub for the releases and remember the answer for [`last`].
pub fn check(channel: &str) -> Result<Check> {
    let body = fetch(&format!("https://api.github.com/repos/{REPOSITORY}/releases?per_page=50"))?;
    let check = evaluate(&body, current(), channel, now())?;
    remember(&check);
    Ok(check)
}

pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn cache_path() -> PathBuf {
    slimmy_core::paths::data_dir().join("update-check.json")
}

/// The last check made by this version, if any. A check made by another version (before an
/// update) says nothing about this one and is ignored.
pub fn last() -> Option<Check> {
    let text = std::fs::read(cache_path()).ok()?;
    serde_json::from_slice::<Check>(&text).ok().filter(|check| check.current == current())
}

/// Best effort: a check that cannot be remembered is simply made again later.
fn remember(check: &Check) {
    let path = cache_path();
    let Ok(text) = serde_json::to_vec_pretty(check) else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// Whether an automatic check is due: none yet, or the last one is a day old.
pub fn due(last: Option<&Check>, now: i64) -> bool {
    last.is_none_or(|check| now - check.checked_at >= DAY || now < check.checked_at)
}

fn curl() -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new("curl");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: no console flashing up behind the desktop application.
        command.creation_flags(0x0800_0000);
    }
    command.args(["--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--tlsv1.2", "--max-time", "120"]);
    command.args(["--user-agent", &format!("slimmy/{}", current())]);
    command.stdin(Stdio::null());
    command
}

fn run_curl(mut command: Command, url: &str) -> Result<Vec<u8>> {
    let output = command.arg(url).output().map_err(|e| Error::Network(format!("curl could not be started ({e}); it is needed to reach GitHub")))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(Error::Network(format!("{url}: {reason}")));
    }
    Ok(output.stdout)
}

fn fetch(url: &str) -> Result<Vec<u8>> {
    let mut command = curl();
    command.args(["--header", "Accept: application/vnd.github+json"]);
    run_curl(command, url)
}

fn download(url: &str, to: &Path) -> Result<()> {
    let mut command = curl();
    command.arg("--output").arg(to);
    run_curl(command, url).map(|_| ())
}

/// How this copy of Slimmy was installed, which decides how it is updated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Installation {
    /// By `scripts/install.sh`, for the user: Slimmy can update itself.
    Script {
        prefix: PathBuf,
        edition: String,
    },
    Debian {
        edition: String,
    },
    Rpm {
        edition: String,
    },
    AppImage,
    MacApp,
    WindowsInstaller,
    /// Built from source or copied by hand.
    Other,
}

/// The editions a package of `edition` needs, in installation order.
fn packages(edition: &str) -> Vec<String> {
    let chain: &[&str] = match edition {
        "desktop" => &["cli", "headless", "desktop"],
        "headless" => &["cli", "headless"],
        _ => &["cli"],
    };
    chain.iter().map(|e| format!("slimmy-{e}")).collect()
}

fn edition_next_to(exe: &Path) -> String {
    let dir = exe.parent().unwrap_or(Path::new("."));
    let has = |name: &str| dir.join(name).is_file() || dir.join(format!("{name}.exe")).is_file();
    if has("slimmy-desktop") {
        "desktop".into()
    } else if has("slimmyd") {
        "headless".into()
    } else {
        "cli".into()
    }
}

impl Installation {
    pub fn detect() -> Installation {
        match std::env::current_exe().and_then(|exe| slimmy_core::paths::canonical(&exe)) {
            Ok(exe) => Self::detect_at(&exe, std::env::var_os("APPIMAGE").is_some_and(|v| !v.is_empty()), Path::new("/")),
            Err(_) => Installation::Other,
        }
    }

    /// `root` is `/`, except in tests.
    fn detect_at(exe: &Path, appimage: bool, root: &Path) -> Installation {
        if appimage {
            return Installation::AppImage;
        }
        if exe.to_string_lossy().contains(".app/Contents/MacOS/") {
            return Installation::MacApp;
        }
        if cfg!(windows)
            && let Some(local) = std::env::var_os("LOCALAPPDATA")
            && exe.starts_with(Path::new(&local).join("Programs").join("Slimmy"))
        {
            return Installation::WindowsInstaller;
        }
        if let Some(prefix) = exe.parent().and_then(Path::parent) {
            let manifest = prefix.join("lib/slimmy/install-manifest.txt");
            if let Ok(listing) = std::fs::read_to_string(&manifest) {
                let has = |file: &str| listing.lines().any(|line| line == file);
                let edition = if has("bin/slimmy-desktop") {
                    "desktop"
                } else if has("bin/slimmyd") {
                    "headless"
                } else {
                    "cli"
                };
                return Installation::Script { prefix: prefix.to_path_buf(), edition: edition.into() };
            }
        }
        if exe.parent() == Some(root.join("usr/bin").as_path()) {
            let edition = edition_next_to(exe);
            let package = format!("slimmy-{edition}");
            if root.join("var/lib/dpkg/info").join(format!("{package}.list")).is_file() {
                return Installation::Debian { edition };
            }
            if root.join("var/lib/rpm").is_dir() || root.join("usr/lib/sysimage/rpm").is_dir() {
                return Installation::Rpm { edition };
            }
        }
        Installation::Other
    }

    /// Stable identifier, for translations and JSON.
    pub fn key(&self) -> &'static str {
        match self {
            Installation::Script { .. } => "script",
            Installation::Debian { .. } => "debian",
            Installation::Rpm { .. } => "rpm",
            Installation::AppImage => "appimage",
            Installation::MacApp => "mac-app",
            Installation::WindowsInstaller => "windows-installer",
            Installation::Other => "other",
        }
    }

    /// Whether `slimmy update` can install a new version by itself.
    pub fn updates_itself(&self) -> bool {
        matches!(self, Installation::Script { .. }) && cfg!(target_os = "linux")
    }

    /// The command that installs `release` by hand, or the page to download it from.
    pub fn how_to(&self, release: &Release) -> String {
        let base = format!("https://github.com/{REPOSITORY}/releases/download/{}", release.tag);
        let v = &release.version;
        // Package managers spell pre-release suffixes their own way: give the page instead.
        let plain = parse(v).is_some_and(|v| v.pre.is_empty());
        match self {
            Installation::Script { .. } => "slimmy update".into(),
            Installation::Debian { edition } if plain => {
                let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "amd64" };
                let files: Vec<String> = packages(edition).iter().map(|p| format!("{p}_{v}_{arch}.deb")).collect();
                let fetch: Vec<String> = files.iter().map(|f| format!("-fLO {base}/{f}")).collect();
                let local: Vec<String> = files.iter().map(|f| format!("./{f}")).collect();
                format!("cd \"$(mktemp -d)\" && curl {} && sudo apt install {}", fetch.join(" "), local.join(" "))
            }
            Installation::Rpm { edition } if plain => {
                let arch = if cfg!(target_arch = "aarch64") { "aarch64" } else { "x86_64" };
                let urls: Vec<String> = packages(edition).iter().map(|p| format!("{base}/{p}-{v}-1.{arch}.rpm")).collect();
                format!("sudo dnf install {}", urls.join(" "))
            }
            _ => release.url.clone(),
        }
    }
}

/// Install `release` over an installation made by `scripts/install.sh`, by running that
/// release's own installer: it downloads the archive, refuses it unless it matches the
/// release's `SHA256SUMS`, and replaces the files it lists. Each line it prints goes to `log`.
/// Managed directories are not touched: their mount helpers keep running.
pub fn install(installation: &Installation, release: &Release, log: &mut dyn FnMut(&str)) -> Result<()> {
    let Installation::Script { prefix, edition } = installation else {
        return Err(Error::Unsupported(format!("this installation is updated the way it was installed: {}", installation.how_to(release))));
    };
    if !cfg!(target_os = "linux") {
        return Err(Error::Unsupported("the install script runs on Linux only".into()));
    }
    let dir = tempfile::tempdir().map_err(|e| Error::io("temporary directory", e))?;
    let script = dir.path().join("install.sh");
    download(&format!("https://raw.githubusercontent.com/{REPOSITORY}/{}/scripts/install.sh", release.tag), &script)?;
    let mut child = Command::new("sh")
        .arg(&script)
        .args(["--edition", edition, "--version", &release.version, "--prefix"])
        .arg(prefix)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::io("sh", e))?;
    let mut stderr = child.stderr.take();
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(stderr) = stderr.as_mut() {
            let _ = stderr.read_to_string(&mut text);
        }
        text
    });
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(std::io::Result::ok) {
            log(&line);
        }
    }
    let status = child.wait().map_err(|e| Error::io("install.sh", e))?;
    let errors = errors.join().unwrap_or_default();
    for line in errors.lines() {
        log(line);
    }
    if !status.success() {
        let reason = errors.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("the installer failed").to_string();
        return Err(Error::io("install.sh", std::io::Error::other(reason)));
    }
    Ok(())
}

/// Restart a running daemon on the new executables, through the newly installed `slimmy`.
/// Mount helpers are not restarted: they outlive the daemon by design, so managed directories
/// stay readable throughout.
pub fn restart_daemon(installation: &Installation) -> Result<()> {
    let Installation::Script { prefix, .. } = installation else { return Ok(()) };
    let slimmy = prefix.join("bin/slimmy");
    for arguments in [["daemon", "stop"], ["daemon", "start"]] {
        let status = Command::new(&slimmy)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| Error::io(slimmy.display().to_string(), e))?;
        if !status.success() {
            return Err(Error::io(format!("slimmy {}", arguments.join(" ")), std::io::Error::other(format!("exited with {status}"))));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn releases(list: &[(&str, bool, bool)]) -> Vec<u8> {
        let items: Vec<serde_json::Value> = list
            .iter()
            .map(|(tag, prerelease, draft)| {
                serde_json::json!({
                    "tag_name": tag,
                    "html_url": format!("https://github.com/ndnci/slimmy/releases/tag/{tag}"),
                    "prerelease": prerelease,
                    "draft": draft,
                    "published_at": "2027-01-01T00:00:00Z",
                    "assets": []
                })
            })
            .collect();
        serde_json::to_vec(&items).unwrap()
    }

    #[test]
    fn the_channel_decides_whether_pre_releases_count() {
        let json = releases(&[("v1.2.0", false, false), ("v1.3.0-rc.1", true, false), ("v2.0.0", false, true), ("nightly", false, false)]);
        let stable = evaluate(&json, "1.1.0", "auto", 7).unwrap();
        assert_eq!(stable.latest.as_ref().unwrap().version, "1.2.0", "drafts and unparsable tags are ignored");
        assert!(stable.update_available);
        assert_eq!(stable.checked_at, 7);
        let pre = evaluate(&json, "1.1.0", "pre-release", 0).unwrap();
        assert_eq!(pre.latest.unwrap().version, "1.3.0-rc.1");
        let on_rc = evaluate(&json, "1.3.0-rc.1", "auto", 0).unwrap();
        assert!(!on_rc.update_available, "the same version is not an update");
        let newer_than_any = evaluate(&json, "1.4.0", "stable", 0).unwrap();
        assert!(!newer_than_any.update_available);
    }

    #[test]
    fn zero_versions_are_regular_releases_unless_github_flags_them() {
        assert!(!is_prerelease("0.3.0") && is_prerelease("1.0.0-beta.2") && !is_prerelease("1.0.0"));
        // 0.1 and 0.2 were published flagged as pre-releases; 0.3 on is not.
        let json = releases(&[("v0.1.0", true, false), ("v0.2.0", true, false), ("v0.3.0", false, false)]);
        let check = evaluate(&json, "0.2.0", "auto", 0).unwrap();
        assert_eq!(check.latest.unwrap().version, "0.3.0");
        assert!(check.update_available);
        assert_eq!(evaluate(&json, "0.1.0", "stable", 0).unwrap().latest.unwrap().version, "0.3.0");
        let flagged = releases(&[("v0.1.0", true, false), ("v0.2.0", true, false)]);
        assert!(evaluate(&flagged, "0.1.0", "stable", 0).unwrap().latest.is_none());
        assert!(evaluate(b"{\"message\":\"rate limited\"}", "0.1.0", "auto", 0).is_err());
    }

    #[test]
    fn a_check_is_due_after_a_day() {
        let check = Check { current: "1.0.0".into(), latest: None, update_available: false, checked_at: 1000 };
        assert!(due(None, 0));
        assert!(!due(Some(&check), 1000 + DAY - 1));
        assert!(due(Some(&check), 1000 + DAY));
        assert!(due(Some(&check), 10), "a clock that went back");
    }

    #[test]
    fn installations_are_recognised_from_where_the_program_lives() {
        let root = tempfile::tempdir().unwrap();
        let prefix = root.path().join("home/u/.local");
        std::fs::create_dir_all(prefix.join("lib/slimmy")).unwrap();
        std::fs::create_dir_all(prefix.join("bin")).unwrap();
        std::fs::write(prefix.join("lib/slimmy/install-manifest.txt"), "lib/slimmy/\nbin/slimmy\nbin/slimmyd\n").unwrap();
        let exe = prefix.join("bin/slimmy");
        assert_eq!(Installation::detect_at(&exe, false, root.path()), Installation::Script { prefix: prefix.clone(), edition: "headless".into() });
        assert_eq!(Installation::detect_at(&exe, true, root.path()), Installation::AppImage);

        let bin = root.path().join("usr/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("slimmy"), "").unwrap();
        std::fs::write(bin.join("slimmy-desktop"), "").unwrap();
        assert_eq!(Installation::detect_at(&bin.join("slimmy"), false, root.path()), Installation::Other);
        std::fs::create_dir_all(root.path().join("var/lib/dpkg/info")).unwrap();
        std::fs::write(root.path().join("var/lib/dpkg/info/slimmy-desktop.list"), "").unwrap();
        assert_eq!(Installation::detect_at(&bin.join("slimmy"), false, root.path()), Installation::Debian { edition: "desktop".into() });

        let app = root.path().join("Applications/Slimmy.app/Contents/MacOS/slimmy");
        assert_eq!(Installation::detect_at(&app, false, root.path()), Installation::MacApp);
    }

    #[test]
    fn packages_are_installed_with_what_they_depend_on() {
        let release = Release {
            version: "1.2.0".into(),
            tag: "v1.2.0".into(),
            url: "https://github.com/ndnci/slimmy/releases/tag/v1.2.0".into(),
            prerelease: false,
            published_at: None,
        };
        let deb = Installation::Debian { edition: "desktop".into() }.how_to(&release);
        assert!(
            deb.contains("slimmy-cli_1.2.0_") && deb.contains("slimmy-headless_1.2.0_") && deb.contains("sudo apt install ./slimmy-cli"),
            "{deb}"
        );
        let rpm = Installation::Rpm { edition: "cli".into() }.how_to(&release);
        assert!(rpm.starts_with("sudo dnf install https://github.com/ndnci/slimmy/releases/download/v1.2.0/slimmy-cli-1.2.0-1."), "{rpm}");
        assert_eq!(Installation::MacApp.how_to(&release), release.url);
        let rc = Release { version: "1.3.0-rc.1".into(), tag: "v1.3.0-rc.1".into(), ..release.clone() };
        assert_eq!(Installation::Debian { edition: "cli".into() }.how_to(&rc), rc.url);
    }
}
