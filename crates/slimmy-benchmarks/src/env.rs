//! The conditions a benchmark ran under. Published with every result, because a number
//! without its machine, kernel, filesystem and versions cannot be compared with anything.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Environment {
    pub slimmy_version: String,
    pub git_commit: String,
    /// The working tree had uncommitted changes when the benchmark was built.
    pub git_dirty: bool,
    /// Seconds since the Unix epoch, and the same as an ISO date (UTC).
    pub timestamp: i64,
    pub date: String,
    pub os: String,
    pub kernel: String,
    pub arch: String,
    pub cpu: String,
    pub cpu_threads: u32,
    pub ram_bytes: u64,
    /// `ssd`, `hdd` or `unknown`, for the disk holding the benchmark directory.
    pub disk: String,
    pub disk_model: String,
    pub filesystem: String,
    pub mount_options: String,
    pub fuse: String,
    /// Tool name to the first line of its `--version` output.
    pub tools: BTreeMap<String, String>,
    pub cache_conditions: String,
    /// 1, 5 and 15 minute load averages when the result file was written. A machine that
    /// was busy with something else produces slower and noisier numbers.
    #[serde(default)]
    pub load_average: [f64; 3],
}

fn first_line(command: &mut Command) -> Option<String> {
    let output = command.output().ok()?;
    let text = if output.stdout.is_empty() { output.stderr } else { output.stdout };
    version_line(&String::from_utf8_lossy(&text))
}

/// The first line that says something: Gradle, for one, starts with a rule of dashes.
fn version_line(text: &str) -> Option<String> {
    text.lines().map(str::trim).find(|line| line.chars().any(char::is_alphanumeric)).map(str::to_string)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn key_value(text: &str, key: &str, separator: char) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(separator)?;
        (name.trim() == key).then(|| value.trim().trim_matches('"').to_string())
    })
}

/// Days since the epoch to a civil date (proleptic Gregorian), without a date library.
pub fn iso_date(timestamp: i64) -> String {
    let days = timestamp.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The model of the disk holding `path`, from sysfs: the block device of the filesystem is
/// found by its number, and a partition takes its model from the disk it belongs to. Empty
/// when there is none to read (a virtual machine's disk often has none, an overlay never).
#[cfg(target_os = "linux")]
fn disk_model(path: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    let Ok(metadata) = std::fs::metadata(path) else { return String::new() };
    let dev = metadata.dev();
    let Ok(block) = std::fs::canonicalize(format!("/sys/dev/block/{}:{}", libc::major(dev), libc::minor(dev))) else { return String::new() };
    [Some(block.as_path()), block.parent()]
        .into_iter()
        .flatten()
        .map(|dir| std::fs::read_to_string(dir.join("device/model")).unwrap_or_default().trim().to_string())
        .find(|model| !model.is_empty())
        .unwrap_or_default()
}

/// sysfs is Linux's; elsewhere the model is not looked up.
#[cfg(not(target_os = "linux"))]
fn disk_model(_: &Path) -> String {
    String::new()
}

impl Environment {
    /// Describe this machine, as seen from `dir` (the directory the benchmark writes to).
    pub fn capture(dir: &Path, tools: &[&str]) -> Environment {
        // Volumes are matched by mount point, which a relative path never starts with.
        let dir = &std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let volumes = slimmy_platform::volumes::list_volumes();
        let volume = slimmy_platform::volumes::volume_for(&volumes, dir);
        let mount_options = std::fs::read_to_string("/proc/self/mountinfo")
            .ok()
            .and_then(|text| {
                let mount = volume?.mount_point.to_str()?.to_string();
                text.lines().find(|line| line.split(' ').nth(4) == Some(mount.as_str())).and_then(|line| line.split(' ').nth(5).map(str::to_string))
            })
            .unwrap_or_default();
        let os_release = read("/etc/os-release");
        let cpuinfo = read("/proc/cpuinfo");
        let timestamp = slimmy_platform::now();
        let mut versions = BTreeMap::new();
        for tool in tools {
            let flag = if *tool == "go" { "version" } else { "--version" };
            if let Some(path) = slimmy_platform::which(tool)
                && let Some(version) = first_line(Command::new(path).arg(flag))
            {
                versions.insert((*tool).to_string(), version);
            }
        }
        versions.insert("zstd (library)".into(), slimmy_compression::zstd_version());
        Environment {
            slimmy_version: env!("CARGO_PKG_VERSION").to_string(),
            git_commit: first_line(Command::new("git").args(["rev-parse", "--short=12", "HEAD"])).unwrap_or_else(|| "unknown".into()),
            git_dirty: Command::new("git").args(["status", "--porcelain", "--untracked-files=no"]).output().map(|o| !o.stdout.is_empty()).unwrap_or(false),
            timestamp,
            date: iso_date(timestamp),
            os: key_value(&os_release, "PRETTY_NAME", '=').unwrap_or_else(|| std::env::consts::OS.to_string()),
            kernel: read("/proc/sys/kernel/osrelease").trim().to_string(),
            arch: std::env::consts::ARCH.to_string(),
            cpu: key_value(&cpuinfo, "model name", ':').unwrap_or_default(),
            cpu_threads: std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1),
            ram_bytes: key_value(&read("/proc/meminfo"), "MemTotal", ':').and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) * 1024,
            disk: slimmy_platform::volumes::disk_kind(dir).to_string(),
            disk_model: disk_model(dir),
            filesystem: volume.map(|v| v.fs_type.clone()).unwrap_or_default(),
            mount_options,
            fuse: first_line(Command::new("fusermount3").arg("-V")).unwrap_or_else(|| "not available".into()),
            tools: versions,
            load_average: {
                let text = read("/proc/loadavg");
                let mut values = text.split_whitespace().map(|v| v.parse::<f64>().unwrap_or(0.0));
                [values.next().unwrap_or(0.0), values.next().unwrap_or(0.0), values.next().unwrap_or(0.0)]
            },
            cache_conditions: "Page cache warm: the sources and package caches were read before the first measurement, and caches cannot be dropped without privileges. Where a step says \"cold cache\", the pages of the files under test were evicted with posix_fadvise(DONTNEED) and a new FUSE helper (empty block cache) served them.".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_key_lookups() {
        assert_eq!(iso_date(0), "1970-01-01");
        assert_eq!(iso_date(951_782_400), "2000-02-29");
        assert_eq!(iso_date(1_796_947_200), "2026-12-11");
        assert_eq!(key_value("NAME=x\nPRETTY_NAME=\"Some OS 1\"\n", "PRETTY_NAME", '=').as_deref(), Some("Some OS 1"));
        assert_eq!(key_value("model name\t: Fast CPU\n", "model name", ':').as_deref(), Some("Fast CPU"));
        assert_eq!(version_line("\n------------\nGradle 8.14\n------------\n").as_deref(), Some("Gradle 8.14"));
        assert_eq!(version_line("  \n").as_deref(), None);
    }
}
