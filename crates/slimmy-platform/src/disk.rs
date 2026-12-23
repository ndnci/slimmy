//! The physical disks behind the volumes: what was written to them, whether the space freed on
//! them is announced (TRIM), and how worn they are.
//!
//! Linux only, and without privileges: sysfs counts the writes, systemd says when it last ran
//! TRIM, and UDisks gives the wear that the disk reports about itself. What cannot be read is
//! absent, never guessed. The other systems look after TRIM on their own.

use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Whether freed space can be announced to the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Trim {
    Supported,
    /// The disk can, but a layer above it (encryption, most often) does not pass it on.
    Blocked,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disk {
    /// The kernel's name, like `nvme0n1`.
    pub name: String,
    pub model: String,
    pub size: u64,
    pub rotational: bool,
    pub trim: Trim,
    /// Since the system started, whoever wrote.
    pub written: u64,
    /// Announced as free since the system started.
    pub trimmed: u64,
}

/// What a disk says about its own wear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wear {
    /// Share of the endurance the manufacturer planned for that is used up. It may pass 100.
    pub percent_used: u8,
    /// Over the whole life of the disk, when it says.
    pub written: Option<u64>,
}

/// The weekly TRIM of the system.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrimSchedule {
    /// `None` when systemd cannot be asked.
    pub scheduled: Option<bool>,
    pub last: Option<i64>,
}

/// The physical disks under one block device, found in the sysfs mounted at `sys`: a partition
/// leads to its disk, and an encrypted, logical or striped volume to every disk below it.
fn behind_in(sys: &Path, dev: &str) -> Vec<Disk> {
    fn number(dir: &Path, file: &str) -> Option<u64> {
        std::fs::read_to_string(dir.join(file)).ok()?.trim().parse().ok()
    }
    fn collect(dir: PathBuf, announced: Option<bool>, out: &mut Vec<Disk>) {
        let dir = if dir.join("partition").exists() { dir.parent().map(Path::to_path_buf).unwrap_or(dir) } else { dir };
        let discards = number(&dir, "queue/discard_max_bytes").unwrap_or(0) > 0;
        // Every layer has to pass it on: the first one that does not decides.
        let announced = announced.unwrap_or(true) && discards;
        let below: Vec<PathBuf> = std::fs::read_dir(dir.join("slaves"))
            .map(|all| all.flatten().filter_map(|e| std::fs::canonicalize(e.path()).ok()).collect())
            .unwrap_or_default();
        if !below.is_empty() {
            below.into_iter().for_each(|layer| collect(layer, Some(announced), out));
            return;
        }
        let Some(name) = dir.file_name().map(|n| n.to_string_lossy().into_owned()) else { return };
        // A loop device or a disk in memory is not hardware.
        if ["loop", "ram", "zram", "nbd", "dm-"].iter().any(|kind| name.starts_with(kind)) || out.iter().any(|disk| disk.name == name) {
            return;
        }
        let stat: Vec<u64> =
            std::fs::read_to_string(dir.join("stat")).unwrap_or_default().split_whitespace().filter_map(|v| v.parse().ok()).collect();
        // sysfs counts in sectors of 512 bytes, whatever the disk uses.
        let sectors = |field: usize| stat.get(field).copied().unwrap_or(0).saturating_mul(512);
        out.push(Disk {
            model: std::fs::read_to_string(dir.join("device/model")).unwrap_or_default().trim().to_string(),
            size: number(&dir, "size").unwrap_or(0).saturating_mul(512),
            rotational: number(&dir, "queue/rotational") == Some(1),
            trim: match (announced, discards) {
                (true, _) => Trim::Supported,
                (false, true) => Trim::Blocked,
                (false, false) => Trim::Unsupported,
            },
            written: sectors(6),
            trimmed: sectors(13),
            name,
        });
    }
    let mut out = Vec::new();
    if let Ok(dir) = std::fs::canonicalize(sys.join("dev/block").join(dev)) {
        collect(dir, None, &mut out);
    }
    out
}

/// The physical disks behind a volume, given its device (`/dev/…`).
#[cfg(target_os = "linux")]
pub fn behind(device: &Path) -> Vec<Disk> {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    match std::fs::metadata(device) {
        Ok(md) if md.file_type().is_block_device() => {
            let dev = md.rdev();
            behind_in(Path::new("/sys"), &format!("{}:{}", libc::major(dev), libc::minor(dev)))
        }
        _ => Vec::new(),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn behind(_: &Path) -> Vec<Disk> {
    Vec::new()
}

/// Changes each time the system starts, when the counters start again from zero.
pub fn boot_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim().to_string()
}

/// What this user's mount helpers have written so far, by process (`pid:start time`, which no
/// two processes share).
pub fn helper_writes() -> Vec<(String, u64)> {
    let Ok(processes) = std::fs::read_dir("/proc") else { return Vec::new() };
    processes
        .flatten()
        .filter_map(|process| {
            let pid: u32 = process.file_name().to_str()?.parse().ok()?;
            let read = |file: &str| std::fs::read_to_string(process.path().join(file)).ok();
            if read("comm")?.trim() != "slimmy-fs" {
                return None;
            }
            // Only one's own processes let `io` be read.
            let written = read("io")?.lines().find_map(|line| line.strip_prefix("write_bytes:")?.trim().parse().ok())?;
            let started = read("stat")?.rsplit_once(") ")?.1.split(' ').nth(19)?.to_string();
            Some((format!("{pid}:{started}"), written))
        })
        .collect()
}

/// What a program answers, unless it takes longer than `limit`. A system bus that is stuck
/// would otherwise keep the caller waiting for ever. For answers that fit in a pipe (64 KiB).
fn answer(command: &mut Command, limit: Duration) -> Option<String> {
    let mut child = command.env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < limit => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let mut text = String::new();
    child.stdout.take()?.read_to_string(&mut text).ok()?;
    status.success().then_some(text)
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    answer(Command::new(program).args(args), Duration::from_secs(3))
}

/// The value of `name` in the answer of `systemctl show`.
fn property<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix('=')).filter(|value| !value.is_empty())
}

fn schedule_from(timer: Option<&str>, service: Option<&str>, stamp: Option<i64>) -> TrimSchedule {
    let at = |text: &str, name: &str| property(text, name)?.strip_prefix('@')?.parse::<i64>().ok().filter(|at| *at > 0);
    TrimSchedule {
        scheduled: timer.and_then(|text| property(text, "ActiveState")).map(|state| state == "active"),
        // The timer leaves a stamp that survives a restart; a run asked for by hand does not.
        last: service.and_then(|text| at(text, "ExecMainExitTimestamp")).max(stamp),
    }
}

/// When the system runs TRIM by itself, and when it last did.
pub fn trim_schedule() -> TrimSchedule {
    if !cfg!(target_os = "linux") {
        return TrimSchedule::default();
    }
    let timer = output("systemctl", &["show", "fstrim.timer", "--property=ActiveState"]);
    let service = output("systemctl", &["show", "fstrim.service", "--timestamp=unix", "--property=ExecMainExitTimestamp"]);
    let stamp = std::fs::metadata("/var/lib/systemd/timers/stamp-fstrim.timer")
        .and_then(|md| md.modified())
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|at| at.as_secs() as i64);
    schedule_from(timer.as_deref(), service.as_deref(), stamp)
}

/// Start the system's own TRIM service and wait for it. The system asks for the administrator,
/// in its own dialog or in the terminal; with `ask` off it refuses instead of asking.
pub fn trim_now(ask: bool) -> Result<()> {
    if !cfg!(target_os = "linux") || crate::which("systemctl").is_none() {
        return Err(Error::Unsupported("the TRIM service of systemd is not available here".into()));
    }
    let mut command = Command::new("systemctl");
    command.arg("start");
    if !ask {
        command.arg("--no-ask-password");
    }
    let out = command.arg("fstrim.service").env("LC_ALL", "C").stdin(Stdio::null()).output().map_err(|e| Error::io("systemctl", e))?;
    if !out.status.success() {
        return Err(refusal(&String::from_utf8_lossy(&out.stderr)));
    }
    // A service whose conditions are not met (in a container) "starts" without doing anything.
    let conditions = output("systemctl", &["show", "fstrim.service", "--property=ConditionResult"]);
    if conditions.as_deref().and_then(|text| property(text, "ConditionResult")) == Some("no") {
        return Err(Error::Unsupported("the TRIM service does not run on this system".into()));
    }
    Ok(())
}

fn refusal(stderr: &str) -> Error {
    let text = stderr.trim();
    let lower = text.to_lowercase();
    if ["access denied", "authentication", "not authorized"].iter().any(|word| lower.contains(word)) {
        Error::Refused("the administrator password was not given".into())
    } else if lower.contains("not found") || lower.contains("not been booted") {
        Error::Unsupported(text.to_string())
    } else {
        Error::Invalid(format!("the TRIM service failed: {text}"))
    }
}

/// The wear of a disk as UDisks knows it. No password is ever asked for: UDisks reads the disk
/// on its own schedule and gives anybody what it last read. NVMe disks need UDisks 2.10.
pub fn wear(name: &str) -> Option<Wear> {
    if !cfg!(target_os = "linux") || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    const SERVICE: &str = "org.freedesktop.UDisks2";
    let ask = |args: &[&str]| {
        let mut all = vec!["--system", "--json=short", "--allow-interactive-authorization=no"];
        all.extend(args);
        output("busctl", &all)
    };
    let block = format!("/org/freedesktop/UDisks2/block_devices/{name}");
    let answer = ask(&["get-property", SERVICE, &block, "org.freedesktop.UDisks2.Block", "Drive"])?;
    let drive = string_after(&answer, "\"data\":")?;
    let attributes = |interface: &str| ask(&["call", SERVICE, drive, interface, "SmartGetAttributes", "a{sv}", "0"]);
    if name.starts_with("nvme") {
        nvme_wear(&attributes("org.freedesktop.UDisks2.NVMe.Controller")?)
    } else {
        ata_wear(&attributes("org.freedesktop.UDisks2.Drive.Ata")?)
    }
}

/// The JSON string that follows `key`. The answers of busctl are fixed in form: a parser for
/// them would be the only use of a JSON library in this crate.
fn string_after<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    json.split_once(key)?.1.trim_start().strip_prefix('"')?.split('"').next()
}

fn number_at(text: &str) -> Option<u64> {
    let text = text.trim_start();
    text[..text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len())].parse().ok()
}

/// `{"percent_used":{"type":"y","data":4},…}`
fn nvme_wear(json: &str) -> Option<Wear> {
    let value = |name: &str| number_at(json.split_once(&format!("\"{name}\""))?.1.split_once("\"data\":")?.1);
    Some(Wear { percent_used: u8::try_from(value("percent_used")?).unwrap_or(u8::MAX), written: value("total_data_written") })
}

/// `[177,"wear-leveling-count",19,96,96,5,…]`: the normalized value starts at 100 and goes
/// down. Only the counters known to mean wear are read; the others differ between makers.
fn ata_wear(json: &str) -> Option<Wear> {
    let left = ["\"wear-leveling-count\"", "\"media-wearout-indicator\""].iter().find_map(|name| {
        let mut fields = json.split_once(name)?.1.split(',').skip(2);
        number_at(fields.next()?)
    })?;
    (left <= 100).then(|| Wear { percent_used: 100 - left as u8, written: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sysfs with one NVMe disk, its partition, and what is built on that partition.
    #[cfg(unix)]
    fn sysfs(encrypted_discards: u64) -> tempfile::TempDir {
        use std::os::unix::fs::symlink;
        let sys = tempfile::tempdir().expect("tempdir");
        let write = |path: &str, content: &str| {
            let path = sys.path().join(path);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(path, content).expect("write");
        };
        write("devices/nvme0n1/size", "2000\n");
        write("devices/nvme0n1/stat", "1 2 3 4 5 6 700 8 9 10 11 12 13 40 15 16 17\n");
        write("devices/nvme0n1/device/model", "Fast Disk 1TB   \n");
        write("devices/nvme0n1/queue/discard_max_bytes", "4096\n");
        write("devices/nvme0n1/queue/rotational", "0\n");
        write("devices/nvme0n1/nvme0n1p2/partition", "2\n");
        write("devices/dm-0/queue/discard_max_bytes", &encrypted_discards.to_string());
        write("devices/loop1/size", "8\n");
        std::fs::create_dir_all(sys.path().join("devices/dm-0/slaves")).expect("mkdir");
        symlink(sys.path().join("devices/nvme0n1/nvme0n1p2"), sys.path().join("devices/dm-0/slaves/nvme0n1p2")).expect("link");
        std::fs::create_dir_all(sys.path().join("dev/block")).expect("mkdir");
        for (dev, target) in [("259:2", "nvme0n1/nvme0n1p2"), ("253:0", "dm-0"), ("7:1", "loop1")] {
            symlink(sys.path().join("devices").join(target), sys.path().join("dev/block").join(dev)).expect("link");
        }
        sys
    }

    #[test]
    #[cfg(unix)]
    fn a_partition_and_an_encrypted_volume_lead_to_the_disk() {
        let sys = sysfs(4096);
        let disk = Disk {
            name: "nvme0n1".into(),
            model: "Fast Disk 1TB".into(),
            size: 2000 * 512,
            rotational: false,
            trim: Trim::Supported,
            written: 700 * 512,
            trimmed: 40 * 512,
        };
        assert_eq!(behind_in(sys.path(), "259:2"), std::slice::from_ref(&disk));
        assert_eq!(behind_in(sys.path(), "253:0"), [disk]);
        assert!(behind_in(sys.path(), "7:1").is_empty(), "a loop device is not a disk");
        assert!(behind_in(sys.path(), "9:9").is_empty());
        // Encryption that keeps the freed space to itself.
        assert_eq!(behind_in(sysfs(0).path(), "253:0")[0].trim, Trim::Blocked);
    }

    #[test]
    fn the_answers_of_udisks_are_read() {
        let nvme = r#"{"type":"a{sv}","data":[{"avail_spare":{"type":"y","data":100},"percent_used":{"type":"y","data":7},"total_data_written":{"type":"t","data":123456789}}]}"#;
        assert_eq!(nvme_wear(nvme), Some(Wear { percent_used: 7, written: Some(123_456_789) }));
        let ata = r#"{"type":"a(ysqiiixia{sv})","data":[[[9,"power-on-hours",50,99,99,0,1,2,{}],[177,"wear-leveling-count",19,96,96,5,40,1,{}]]]}"#;
        assert_eq!(ata_wear(ata), Some(Wear { percent_used: 4, written: None }));
        let unknown = r#"{"data":[[[9,"power-on-hours",50,99,99,0,1,2,{}],[177,"wear-leveling-count",19,-1,-1,5,40,1,{}]]]}"#;
        assert_eq!((ata_wear(unknown), nvme_wear("{}")), (None, None));
        assert_eq!(string_after(r#"{"type":"o","data":"/org/drive"}"#, "\"data\":"), Some("/org/drive"));
    }

    #[test]
    #[cfg(unix)]
    fn a_program_that_does_not_answer_is_given_up() {
        let started = Instant::now();
        assert_eq!(answer(Command::new("sleep").arg("60"), Duration::from_millis(100)), None);
        assert!(started.elapsed() < Duration::from_secs(20));
        assert_eq!(answer(Command::new("echo").arg("yes"), Duration::from_secs(20)).as_deref(), Some("yes\n"));
        assert_eq!(answer(&mut Command::new("false"), Duration::from_secs(20)), None);
    }

    #[test]
    fn the_last_trim_is_the_newest_one_known() {
        let timer = "ActiveState=active\n";
        let schedule = schedule_from(Some(timer), Some("ExecMainExitTimestamp=@200\n"), Some(100));
        assert_eq!(schedule, TrimSchedule { scheduled: Some(true), last: Some(200) });
        // Not run since the system started: systemd answers with nothing.
        assert_eq!(schedule_from(Some("ActiveState=inactive\n"), Some("ExecMainExitTimestamp=\n"), Some(100)).last, Some(100));
        assert_eq!(schedule_from(None, None, None), TrimSchedule::default());
    }

    #[test]
    fn a_dismissed_password_is_a_refusal_not_a_failure() {
        assert_eq!(refusal("Failed to start fstrim.service: Access denied").code(), "refused");
        assert_eq!(refusal("Failed to start fstrim.service: Interactive authentication required.").code(), "refused");
        assert_eq!(refusal("Failed to start fstrim.service: Unit fstrim.service not found.").code(), "unsupported");
        assert_eq!(refusal("Job for fstrim.service failed").code(), "invalid");
    }
}
