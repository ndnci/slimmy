//! Folders that are rewritten so much that a store does not suit them: compression gains little
//! before the content is replaced, and every rewrite leaves waste to compact, which wears the
//! disk. They are measured from what is written through their mounts, day by day, and only ever
//! lead to a suggestion.

use crate::{Engine, ManagedStatus};
use serde::{Deserialize, Serialize};
use slimmy_core::Result;
use slimmy_core::config::Config;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const WRITES_KEY: &str = "writes";
const DAY: i64 = 86_400;
/// Full days looked at, today left out.
const DAYS: i64 = 7;
/// Below this much a day the disk does not care, however small the folder is.
const MIN_BYTES_A_DAY: u64 = 256 << 20;
/// Seconds between two notices about the same folder.
const REMIND_SECS: i64 = 30 * DAY;

/// A folder rewritten more than once a day, on average over the last seven days.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rewritten {
    pub path: PathBuf,
    pub bytes_a_day: u64,
    pub content_bytes: u64,
}

/// What is known of the writes to one folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Writes {
    /// The counter of its mount at the last look. It starts over with each mount.
    counter: u64,
    content: u64,
    /// Day (since the Unix epoch) of the first look: what came before is unknown.
    since: i64,
    days: BTreeMap<i64, u64>,
    #[serde(default)]
    told_at: Option<i64>,
}

impl Writes {
    fn first(day: i64, counter: u64, content: u64) -> Writes {
        Writes { counter, content, since: day, days: BTreeMap::new(), told_at: None }
    }

    fn look(&mut self, day: i64, counter: u64, content: u64) {
        let written = if counter < self.counter { counter } else { counter - self.counter };
        self.counter = counter;
        self.content = content;
        if written > 0 {
            *self.days.entry(day).or_default() += written;
        }
        self.days.retain(|d, _| *d >= day - DAYS);
    }

    /// Bytes written a day when that is more than the folder holds. Days without a look (the
    /// computer was off) count as days without writes.
    fn excessive(&self, today: i64) -> Option<u64> {
        if self.since >= today - DAYS {
            return None; // Not seven full days yet.
        }
        let total: u64 = self.days.range(today - DAYS..today).map(|(_, written)| written).sum();
        let a_day = total / DAYS as u64;
        (a_day >= MIN_BYTES_A_DAY && a_day >= self.content).then_some(a_day)
    }
}

impl Engine {
    fn writes(&self) -> BTreeMap<PathBuf, Writes> {
        self.setting(WRITES_KEY).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    /// Note how much was written to each managed folder since the last look (`now` in seconds
    /// since the Unix epoch). Folders whose process does not answer are left as they were.
    pub fn sample_writes(&self, now: i64) -> Result<()> {
        let known = self.writes();
        let managed = self.managed();
        let counters = self.written_through_mounts();
        let day = now.div_euclid(DAY);
        let mut writes = known.clone();
        writes.retain(|path, _| managed.iter().any(|m| m.origin.path == *path));
        for ManagedStatus { origin, content_bytes, .. } in &managed {
            let (Some(counter), Some(content)) = (counters.get(&origin.path), content_bytes) else { continue };
            match writes.get_mut(&origin.path) {
                Some(entry) => entry.look(day, *counter, *content),
                None => {
                    writes.insert(origin.path.clone(), Writes::first(day, *counter, *content));
                }
            }
        }
        if writes != known {
            self.set_setting(WRITES_KEY, &serde_json::to_string(&writes).unwrap_or_default())?;
        }
        Ok(())
    }

    /// The managed folders that would be better off as ordinary ones, the most written first.
    pub fn rewritten(&self, now: i64) -> Vec<Rewritten> {
        let managed = self.managed_brief();
        let mut found: Vec<Rewritten> = self
            .writes()
            .into_iter()
            .filter(|(path, _)| managed.iter().any(|m| m.origin.path == *path))
            .filter_map(|(path, writes)| {
                writes.excessive(now.div_euclid(DAY)).map(|bytes_a_day| Rewritten { path, bytes_a_day, content_bytes: writes.content })
            })
            .collect();
        found.sort_by_key(|r| std::cmp::Reverse(r.bytes_a_day));
        found
    }

    /// Those not announced during the last month; they count as announced from now on.
    pub fn rewritten_to_announce(&self, now: i64) -> Result<Vec<Rewritten>> {
        let mut writes = self.writes();
        let mut found = self.rewritten(now);
        found.retain(|r| writes.get(&r.path).is_some_and(|w| w.told_at.is_none_or(|at| now - at >= REMIND_SECS)));
        if !found.is_empty() {
            for r in &found {
                if let Some(entry) = writes.get_mut(&r.path) {
                    entry.told_at = Some(now);
                }
            }
            self.set_setting(WRITES_KEY, &serde_json::to_string(&writes).unwrap_or_default())?;
        }
        Ok(found)
    }

    /// Keep automatic work from taking `path` in again (`automation.skip`). The daemon has to
    /// reload its configuration afterwards.
    pub fn leave_alone(&self, path: &Path) -> Result<()> {
        let file = &self.layout.config_file;
        let mut config = if file.exists() { Config::load_from(file)? } else { self.config.clone() };
        if !config.is_skipped(path) {
            config.automation.skip.push(path.to_path_buf());
            config.save_to(file)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    #[test]
    fn a_folder_rewritten_every_day_stands_out_after_a_week() {
        let mut writes = Writes::first(100, 5 * GIB, GIB);
        let mut counter = 5 * GIB;
        for day in 100..=107 {
            assert_eq!(writes.excessive(day), None, "day {day}: too early to tell");
            counter += 3 * GIB;
            writes.look(day, counter, GIB);
        }
        // What was written before the first look is not counted, nor is the first, partial day.
        assert_eq!(writes.excessive(108), Some(3 * GIB));
        // It stops standing out once it is left alone.
        assert_eq!(writes.excessive(113), None);
        writes.look(120, counter, GIB);
        assert!(writes.days.is_empty());
    }

    #[test]
    fn ordinary_use_does_not_stand_out() {
        // Large but rewritten slowly; small, however often; written in one go.
        for (content, a_day, days) in [(20 * GIB, 5 * GIB, 0..9), (1 << 20, 100 << 20, 0..9), (4 * GIB, 10 * GIB, 3..4)] {
            let mut writes = Writes::first(0, 0, content);
            let mut counter = 0;
            for day in days {
                counter += a_day;
                writes.look(day, counter, content);
            }
            assert_eq!(writes.excessive(8), None, "{content} {a_day}");
        }
    }

    #[test]
    fn a_new_mount_starts_its_counter_over() {
        let mut writes = Writes::first(0, 100, 10);
        writes.look(1, 150, 10);
        writes.look(1, 30, 10);
        assert_eq!(writes.days[&1], 80);
    }
}
