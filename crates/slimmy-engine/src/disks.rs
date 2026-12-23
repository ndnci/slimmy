//! How the disks are doing: what is written to them each day, Slimmy's own part in it, and the
//! signs that one wears out faster than it should. Nothing is ever done about it alone: Slimmy
//! says what it sees, and starts the system's TRIM only when asked.

use crate::Engine;
use serde::{Deserialize, Serialize};
use slimmy_core::{Error, Result};
use slimmy_platform::disk::{self, Disk, Trim, TrimSchedule, Wear};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SETTING: &str = "disks.history";
const DAY: i64 = 86_400;
/// Days of writes kept.
const KEEP_DAYS: i64 = 60;
/// Days of wear kept: it moves by a few percent a year.
const KEEP_WEAR_DAYS: i64 = 400;
/// The writes of these last full days are compared with the days before.
const RECENT_DAYS: usize = 3;
/// Fewer days than this say nothing about what is usual.
const USUAL_DAYS: usize = 7;
const UNUSUAL_FACTOR: u64 = 3;
/// Below this much a day, writes are nobody's concern.
const UNUSUAL_BYTES: u64 = 50 << 30;
const WORN_PERCENT: u8 = 90;
/// The wear is given in whole percents: fewer than this, or over a shorter time, is no trend.
const TREND_PERCENT: u8 = 3;
const TREND_DAYS: i64 = 30;
const SOON_DAYS: i64 = 2 * 365;
const ALERT_EVERY: i64 = 7 * DAY;

/// What looks wrong with a disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DiskAlert {
    /// Close to the end of what its maker planned for, or past it.
    Worn { percent: u8 },
    /// At the pace seen so far, the end is near. An estimate: the pace may change.
    WearingFast { months_left: u32 },
    /// Much more is written each day than usual.
    UnusualWrites { per_day: u64, usual: u64 },
}

impl DiskAlert {
    pub fn id(&self) -> &'static str {
        match self {
            DiskAlert::Worn { .. } => "worn",
            DiskAlert::WearingFast { .. } => "wearing-fast",
            DiskAlert::UnusualWrites { .. } => "unusual-writes",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiskStatus {
    #[serde(flatten)]
    pub disk: Disk,
    pub volumes: Vec<PathBuf>,
    /// `None`: the disk or the system does not say.
    pub wear: Option<Wear>,
    /// Mean of the last full days, at most seven; `None` until there is one.
    pub written_per_day: Option<u64>,
    pub alert: Option<DiskAlert>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Disks {
    pub disks: Vec<DiskStatus>,
    pub trim: TrimSchedule,
    /// Written each day by the processes that serve managed folders, on whichever disk.
    pub slimmy_per_day: Option<u64>,
}

impl Disks {
    pub fn can_trim(&self) -> bool {
        self.disks.iter().any(|d| d.disk.trim == Trim::Supported)
    }
}

/// Bytes by day, from a counter that starts again from zero now and then.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Series {
    /// The day of the first reading: only a part of it is known.
    since: Option<i64>,
    days: BTreeMap<i64, u64>,
}

impl Series {
    fn add(&mut self, day: i64, bytes: u64) {
        self.since.get_or_insert(day);
        *self.days.entry(day).or_default() += bytes;
        self.days.retain(|d, _| *d > day - KEEP_DAYS);
    }

    /// The days fully recorded before `today`, oldest first. A day the computer was off is not
    /// one of them.
    fn full_days(&self, today: i64) -> Vec<u64> {
        self.days.iter().filter(|(day, _)| **day < today && Some(**day) != self.since).map(|(_, bytes)| *bytes).collect()
    }

    fn per_day(&self, today: i64) -> Option<u64> {
        let days = self.full_days(today);
        mean(&days[days.len().saturating_sub(7)..])
    }
}

fn mean(values: &[u64]) -> Option<u64> {
    (!values.is_empty()).then(|| values.iter().sum::<u64>() / values.len() as u64)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct DiskHistory {
    last: u64,
    writes: Series,
    /// Percent used, on the days it changed.
    wear: BTreeMap<i64, u8>,
    alerted: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct History {
    /// The counters are those of this start of the system.
    boot: String,
    disks: BTreeMap<String, DiskHistory>,
    helpers: BTreeMap<String, u64>,
    slimmy: Series,
}

/// Kernel names may change from one start to the next; with the model, they rarely do.
fn key(disk: &Disk) -> String {
    format!("{} {}", disk.name, disk.model)
}

impl History {
    fn record(&mut self, boot: &str, now: i64, disks: &[(Disk, Option<Wear>)], helpers: Vec<(String, u64)>) {
        let today = now.div_euclid(DAY);
        let restarted = self.boot != boot;
        for (disk, wear) in disks {
            let known = self.disks.contains_key(&key(disk));
            let history = self.disks.entry(key(disk)).or_default();
            // Never seen: what was written before today belongs to no day in particular.
            let before = match (known, restarted || disk.written < history.last) {
                (false, _) => disk.written,
                (true, true) => 0,
                (true, false) => history.last,
            };
            history.writes.add(today, disk.written - before);
            history.last = disk.written;
            if let Some(wear) = wear
                && history.wear.values().next_back() != Some(&wear.percent_used)
            {
                history.wear.insert(today, wear.percent_used);
            }
            history.wear.retain(|day, _| *day > today - KEEP_WEAR_DAYS);
        }
        let first = self.boot.is_empty();
        let written =
            helpers.iter().map(|(process, bytes)| bytes.saturating_sub(self.helpers.get(process).copied().unwrap_or(if first { *bytes } else { 0 })));
        let written = written.sum();
        self.slimmy.add(today, written);
        self.helpers = helpers.into_iter().collect();
        self.boot = boot.to_string();
    }

    fn alert(&self, disk: &Disk, now: i64) -> Option<DiskAlert> {
        let today = now.div_euclid(DAY);
        let history = self.disks.get(&key(disk))?;
        if let Some((_, &percent)) = history.wear.last_key_value() {
            if percent >= WORN_PERCENT {
                return Some(DiskAlert::Worn { percent });
            }
            let (&since, &first) = history.wear.first_key_value()?;
            let (gained, elapsed) = (percent.saturating_sub(first), today - since);
            if gained >= TREND_PERCENT && elapsed >= TREND_DAYS {
                let left = i64::from(100 - percent) * elapsed / i64::from(gained);
                if left < SOON_DAYS {
                    return Some(DiskAlert::WearingFast { months_left: (left / 30) as u32 });
                }
            }
        }
        // A hard disk does not wear by being written to.
        let days = if disk.rotational { Vec::new() } else { history.writes.full_days(today) };
        let (before, recent) = days.split_at(days.len().saturating_sub(RECENT_DAYS));
        if before.len() < USUAL_DAYS {
            return None;
        }
        let mut before = before.to_vec();
        before.sort_unstable();
        let (per_day, usual) = (mean(recent)?, before[before.len() / 2]);
        (per_day >= UNUSUAL_BYTES && per_day > usual.saturating_mul(UNUSUAL_FACTOR)).then_some(DiskAlert::UnusualWrites { per_day, usual })
    }
}

impl Engine {
    /// The physical disks behind the local volumes, with the volumes of each.
    fn local_disks(&self) -> Vec<(Disk, Vec<PathBuf>)> {
        let mut out: Vec<(Disk, Vec<PathBuf>)> = Vec::new();
        for volume in self.volumes().into_iter().filter(|v| !v.network && !v.removable && !v.read_only) {
            for disk in disk::behind(Path::new(&volume.device)) {
                match out.iter_mut().find(|(known, _)| known.name == disk.name) {
                    Some((known, volumes)) => {
                        volumes.push(volume.mount_point.clone());
                        // One volume that passes TRIM on is enough for it to be of use.
                        if disk.trim == Trim::Supported {
                            known.trim = disk.trim;
                        }
                    }
                    None => out.push((disk, vec![volume.mount_point.clone()])),
                }
            }
        }
        out
    }

    fn disk_history(&self) -> History {
        self.setting(SETTING).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// The state of every local disk. Changes nothing.
    pub fn disks(&self) -> Disks {
        let now = slimmy_platform::now();
        let today = now.div_euclid(DAY);
        let history = self.disk_history();
        let disks = self
            .local_disks()
            .into_iter()
            .map(|(disk, volumes)| DiskStatus {
                wear: disk::wear(&disk.name),
                written_per_day: history.disks.get(&key(&disk)).and_then(|h| h.writes.per_day(today)),
                alert: history.alert(&disk, now),
                disk,
                volumes,
            })
            .collect();
        Disks { disks, trim: disk::trim_schedule(), slimmy_per_day: history.slimmy.per_day(today) }
    }

    /// Note what was written since the last time. Returns the disks to tell the user about: once
    /// a week at most for each.
    pub fn sample_disks(&self) -> Result<Vec<(Disk, DiskAlert)>> {
        let disks: Vec<(Disk, Option<Wear>)> = self.local_disks().into_iter().map(|(disk, _)| (disk.clone(), disk::wear(&disk.name))).collect();
        if disks.is_empty() {
            return Ok(Vec::new());
        }
        let now = slimmy_platform::now();
        let mut history = self.disk_history();
        history.record(&disk::boot_id(), now, &disks, disk::helper_writes());
        let mut alerts = Vec::new();
        for (disk, _) in disks {
            let Some(alert) = history.alert(&disk, now) else { continue };
            if let Some(entry) = history.disks.get_mut(&key(&disk))
                && now - entry.alerted >= ALERT_EVERY
            {
                entry.alerted = now;
                alerts.push((disk, alert));
            }
        }
        self.set_setting(SETTING, &serde_json::to_string(&history).map_err(|e| Error::Invalid(e.to_string()))?)?;
        Ok(alerts)
    }

    /// Have the system announce the free space to the disks, and return how much it announced.
    /// The administrator is asked for by the system itself, when `ask` lets it.
    pub fn trim_disks(&self, ask: bool) -> Result<u64> {
        let announced = |disks: &[(Disk, Vec<PathBuf>)]| disks.iter().map(|(disk, _)| disk.trimmed).sum::<u64>();
        let before = self.local_disks();
        if !before.iter().any(|(disk, _)| disk.trim == Trim::Supported) {
            let blocked = before.iter().any(|(disk, _)| disk.trim == Trim::Blocked);
            return Err(Error::Unsupported(
                if blocked { "a layer above the disk (encryption, most often) does not pass TRIM on" } else { "no local disk supports TRIM" }.into(),
            ));
        }
        self.elevate.trim(ask)?;
        Ok(announced(&self.local_disks()).saturating_sub(announced(&before)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    fn disk(written: u64) -> Disk {
        Disk { name: "nvme0n1".into(), model: "Fast".into(), size: 1 << 40, rotational: false, trim: Trim::Supported, written, trimmed: 0 }
    }

    fn worn(percent_used: u8) -> Option<Wear> {
        Some(Wear { percent_used, written: None })
    }

    #[test]
    fn writes_are_counted_by_day_across_restarts() {
        let mut history = History::default();
        history.record("a", 0, &[(disk(500), None)], vec![("1:1".into(), 40)]);
        history.record("a", 3600, &[(disk(700), None)], vec![("1:1".into(), 50)]);
        history.record("a", DAY, &[(disk(1000), None)], vec![("1:1".into(), 60), ("2:9".into(), 5)]);
        // The system restarted: its counters too.
        history.record("b", DAY + 60, &[(disk(50), None)], vec![("1:7".into(), 3)]);
        let writes = &history.disks["nvme0n1 Fast"].writes;
        assert_eq!(writes.days, BTreeMap::from([(0, 200), (1, 350)]), "what was written before the first reading is left out");
        assert_eq!(history.slimmy.days, BTreeMap::from([(0, 10), (1, 18)]));
        assert_eq!((writes.per_day(1), writes.per_day(2)), (None, Some(350)), "the first day is only a part of one");
    }

    /// Ten days at 10 GiB, then three at `recent`.
    fn after_days(recent: u64, rotational: bool) -> Option<DiskAlert> {
        let mut history = History::default();
        let mut disk = Disk { rotational, ..disk(0) };
        history.record("a", 0, &[(disk.clone(), None)], vec![]);
        for day in 1..=13 {
            disk.written += if day > 10 { recent } else { 10 * GIB };
            history.record("a", day * DAY, &[(disk.clone(), None)], vec![]);
        }
        assert_eq!(history.alert(&disk, 10 * DAY), None, "too few days to know what is usual");
        history.alert(&disk, 14 * DAY)
    }

    #[test]
    fn only_a_lasting_and_large_change_is_unusual() {
        assert_eq!(after_days(200 * GIB, false), Some(DiskAlert::UnusualWrites { per_day: 200 * GIB, usual: 10 * GIB }));
        assert_eq!(after_days(40 * GIB, false), None, "four times more, but little");
        assert_eq!(after_days(200 * GIB, true), None, "a hard disk does not wear this way");
    }

    #[test]
    fn wear_is_projected_only_from_a_real_trend() {
        let mut history = History::default();
        let at = |history: &mut History, day: i64, percent: u8| {
            history.record("a", day * DAY, &[(disk(0), worn(percent))], vec![]);
            history.alert(&disk(0), day * DAY)
        };
        assert_eq!(at(&mut history, 0, 10), None);
        assert_eq!(at(&mut history, 10, 14), None, "too short a time");
        assert_eq!(at(&mut history, 60, 22), Some(DiskAlert::WearingFast { months_left: 13 }));
        assert_eq!(at(&mut history, 390, 24), None, "slower since");
        assert_eq!(at(&mut history, 391, 91), Some(DiskAlert::Worn { percent: 91 }));
        assert_eq!(history.disks["nvme0n1 Fast"].wear.len(), 5);
    }
}
