//! User configuration (`config.toml`). Unknown keys are rejected so a typo never silently
//! disables a protection. Every default is non-destructive.

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::IoContext;
use crate::{Error, Result, paths};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub general: General,
    pub scan: Scan,
    pub automation: Automation,
    pub compression: Compression,
    pub dedup: Dedup,
    pub docker: Docker,
    pub performance: Performance,
    pub notifications: Notifications,
    pub appearance: Appearance,
    pub privacy: Privacy,
    pub updates: Updates,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct General {
    /// BCP 47 tag, or `auto` to follow the system locale.
    pub language: String,
    /// Set once the first-run onboarding has been completed.
    pub onboarded: bool,
}

impl Default for General {
    fn default() -> Self {
        General { language: "auto".into(), onboarded: false }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Scan {
    /// Directories a quick scan walks. `~` is the user's home.
    pub roots: Vec<PathBuf>,
    /// Glob patterns, matched against absolute paths, that are never entered.
    pub exclude: Vec<String>,
    /// Projects that must never be modified, by path.
    pub protected: Vec<PathBuf>,
    /// Sample file contents to estimate compression. Disable for a faster, size-only scan.
    pub estimate_compression: bool,
    /// Files smaller than this are ignored when looking for duplicates.
    pub duplicate_min_size: u64,
    /// Seconds without modification after which a target is no longer considered hot.
    pub hot_window_secs: u64,
    /// Seconds without modification after which a target is considered cold.
    pub cold_after_secs: u64,
}

impl Default for Scan {
    fn default() -> Self {
        Scan {
            roots: vec![PathBuf::from("~")],
            exclude: Vec::new(),
            protected: Vec::new(),
            estimate_compression: true,
            duplicate_min_size: 64 * 1024,
            hot_window_secs: 2 * 3600,
            cold_after_secs: 30 * 24 * 3600,
        }
    }
}

/// Policies the daemon may apply on its own. Deleting anything is a separate, explicit opt-in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Automation {
    pub enabled: bool,
    /// Only directories below these paths are ever optimized automatically.
    pub approved_paths: Vec<PathBuf>,
    /// Folders below approved paths that automatic work leaves alone. Unlike `scan.protected`
    /// they stay visible, and can be optimized on request.
    pub skip: Vec<PathBuf>,
    pub compress: bool,
    pub dedup: bool,
    /// Where the filesystem cannot compress natively, automation moves idle directories into
    /// compressed stores. When true, only cold ones (untouched for `scan.cold_after_secs`) are
    /// moved; when false, warm ones (past `scan.hot_window_secs`) are moved too. A directory
    /// with activity is never moved unattended either way.
    pub adopt_cold: bool,
    /// Minutes between periodic scans of approved paths.
    pub scan_interval_minutes: u64,
    /// A volume with less free space than this percentage is short of space: the daemon
    /// notifies, and with `act_on_disk_pressure` it acts sooner there.
    pub disk_pressure_percent: u8,
    /// On a volume short of space, run the automatic cycle more often and move folders into
    /// stores once they have been quiet for a quarter of an hour, instead of waiting for the
    /// usual window. Folders in use are still never moved.
    pub act_on_disk_pressure: bool,
    /// Upper bound for the logical size Slimmy stores may reach. 0 means no quota.
    pub managed_quota_bytes: u64,
    /// Give back the space that deleted and rewritten files still take in the stores (ADR
    /// 0017). It changes no file, so it does not depend on `enabled`.
    pub compact: bool,
    /// A store is compacted once at least this percentage of its blocks is waste...
    pub compact_waste_percent: u8,
    /// ...and at least this many bytes of it.
    pub compact_waste_bytes: u64,
}

impl Default for Automation {
    fn default() -> Self {
        Automation {
            enabled: false,
            approved_paths: Vec::new(),
            skip: Vec::new(),
            compress: true,
            dedup: true,
            adopt_cold: false,
            scan_interval_minutes: 360,
            disk_pressure_percent: 10,
            act_on_disk_pressure: true,
            managed_quota_bytes: 0,
            compact: true,
            compact_waste_percent: 30,
            compact_waste_bytes: 1 << 30,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Compression {
    /// `zstd`, `lz4` or `none`.
    pub codec: String,
    pub level_hot: i32,
    pub level_warm: i32,
    pub level_cold: i32,
    /// Block size of Slimmy stores: 64, 128 or 256.
    pub block_size_kib: u32,
    /// Blocks that do not shrink by at least this percentage are stored raw.
    pub min_gain_percent: u8,
    /// Memory the block cache of one mounted store may use.
    pub cache_mib: u32,
    /// Allow backends that are implemented but not yet validated on this platform (the
    /// filesystem's own compression on Btrfs and NTFS). Off by default.
    pub experimental_backends: bool,
    /// How a directory moves into its store. `copy`: the whole directory is copied and
    /// verified, then switched; it stays usable meanwhile but needs free space for the copy.
    /// `in-place`: files move one batch at a time, each verified before its original is
    /// deleted; it needs little free space, and the directory is unavailable meanwhile.
    /// `auto`: `copy` when the volume has room for it, `in-place` otherwise.
    pub migration: String,
    /// The same directory in the worktrees of one Git repository (`target`, `node_modules`)
    /// shares one store, where what they have in common is kept once (ADR 0015).
    pub share_worktrees: bool,
}

impl Default for Compression {
    fn default() -> Self {
        Compression {
            codec: "zstd".into(),
            level_hot: 1,
            level_warm: 3,
            level_cold: 9,
            block_size_kib: 128,
            min_gain_percent: 5,
            cache_mib: 64,
            experimental_backends: false,
            migration: "auto".into(),
            share_worktrees: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dedup {
    pub enabled: bool,
    pub min_file_size: u64,
}

impl Default for Dedup {
    fn default() -> Self {
        Dedup { enabled: true, min_file_size: 64 * 1024 }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Docker {
    pub enabled: bool,
    /// A context whose daemon is on another machine is refused unless it is listed here.
    /// This version only talks to local Unix sockets, so a listed remote context is still
    /// reported as unsupported: the list is the opt-in remote support will require.
    pub allowed_remote_contexts: Vec<String>,
    /// Resources carrying one of these labels (`key` or `key=value`) are never removed.
    pub protect_labels: Vec<String>,
    /// Image references (glob patterns) that are never removed.
    pub protect_images: Vec<String>,
    /// Compose projects whose resources are never removed.
    pub protect_compose_projects: Vec<String>,
    /// Unused images younger than this are kept.
    pub image_min_age_hours: u64,
    /// Newest untagged-or-unused versions kept per repository, as rollback images.
    pub keep_versions_per_repository: u32,
    pub prune_stopped_containers: bool,
    pub prune_unused_networks: bool,
    /// Build cache kept per builder; 0 leaves the budget to BuildKit's own policy.
    pub build_cache_budget_bytes: u64,
    /// Build cache entries used more recently than this are kept.
    pub build_cache_min_age_hours: u64,
}

impl Default for Docker {
    fn default() -> Self {
        Docker {
            enabled: true,
            allowed_remote_contexts: Vec::new(),
            protect_labels: vec!["slimmy.protect".into()],
            protect_images: Vec::new(),
            protect_compose_projects: Vec::new(),
            image_min_age_hours: 7 * 24,
            keep_versions_per_repository: 2,
            prune_stopped_containers: false,
            prune_unused_networks: false,
            build_cache_budget_bytes: 0,
            build_cache_min_age_hours: 72,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Performance {
    /// Worker threads for background work. 0 picks half of the available cores.
    pub workers: u32,
    /// Background work pauses while the 1-minute load per core is above this percentage.
    pub pause_above_load_percent: u32,
    pub pause_on_battery: bool,
    /// Background work pauses when less than this much memory is available.
    pub min_available_memory_mib: u64,
}

impl Default for Performance {
    fn default() -> Self {
        Performance { workers: 0, pause_above_load_percent: 70, pause_on_battery: true, min_available_memory_mib: 1024 }
    }
}

impl Performance {
    pub fn effective_workers(&self) -> usize {
        if self.workers > 0 {
            return self.workers as usize;
        }
        std::thread::available_parallelism().map(|n| (n.get() / 2).max(1)).unwrap_or(1)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Notifications {
    pub enabled: bool,
    pub on_completion: bool,
    pub on_error: bool,
    pub on_disk_pressure: bool,
    /// When a disk wears out or is written to much more than usual, once a week at most.
    pub on_disk_wear: bool,
    /// Announce each automatic check as it starts. Off by default: it happens every few hours.
    pub on_cycle_start: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Notifications { enabled: true, on_completion: true, on_error: true, on_disk_pressure: true, on_disk_wear: true, on_cycle_start: false }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    /// `auto`, `light` or `dark`.
    pub theme: String,
    pub reduce_motion: bool,
    /// Multiplier applied to every text size in the desktop app (0.8 to 1.6).
    pub text_scale: f32,
    pub tray_icon: bool,
    /// Closing the desktop window keeps the application running (in the tray where there is
    /// one), so that a job it started goes on. Quit from the tray menu.
    pub keep_running: bool,
    pub show_technical_details: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Appearance { theme: "auto".into(), reduce_motion: false, text_scale: 1.0, tray_icon: true, keep_running: true, show_technical_details: false }
    }
}

/// Slimmy has no telemetry. The switch exists so the absence is explicit and auditable; setting
/// it to `true` is rejected.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Privacy {
    pub telemetry: bool,
}

/// Looking for new versions. The only network request Slimmy ever makes: it asks GitHub's
/// public API for the list of releases, and sends nothing about the machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Updates {
    /// Look for a new version once a day while the desktop application runs. Off unless the
    /// user turns it on: without it, Slimmy makes no network request unless asked to.
    pub check_automatically: bool,
    /// `auto` (pre-releases only while the installed version is one), `stable` or
    /// `pre-release`.
    pub channel: String,
}

impl Default for Updates {
    fn default() -> Self {
        Updates { check_automatically: false, channel: "auto".into() }
    }
}

impl Config {
    /// Load the user's configuration, or defaults when the file does not exist.
    pub fn load() -> Result<Config> {
        Self::load_from(&paths::config_file())
    }

    pub fn load_from(path: &Path) -> Result<Config> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
            Err(e) => return Err(Error::io(path.display().to_string(), e)),
        };
        let config: Config = toml::from_str(&text).map_err(|e| Error::Config(format!("{}: {e}", path.display())))?;
        config.validate()?;
        Ok(config)
    }

    /// Write atomically: a crash leaves either the old file or the new one, never a torn one.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        self.validate()?;
        let text = toml::to_string_pretty(self).map_err(|e| Error::Config(e.to_string()))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).at(parent)?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, text).at(&tmp)?;
        std::fs::rename(&tmp, path).at(path)
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&paths::config_file())
    }

    pub fn validate(&self) -> Result<()> {
        let c = &self.compression;
        if !["zstd", "lz4", "none"].contains(&c.codec.as_str()) {
            return Err(Error::Config(format!("compression.codec must be zstd, lz4 or none, not {:?}", c.codec)));
        }
        if ![64, 128, 256].contains(&c.block_size_kib) {
            return Err(Error::Config("compression.block_size_kib must be 64, 128 or 256".into()));
        }
        for (name, level) in [("level_hot", c.level_hot), ("level_warm", c.level_warm), ("level_cold", c.level_cold)] {
            if !(1..=19).contains(&level) {
                return Err(Error::Config(format!("compression.{name} must be between 1 and 19")));
            }
        }
        if !["auto", "copy", "in-place"].contains(&c.migration.as_str()) {
            return Err(Error::Config(format!("compression.migration must be auto, copy or in-place, not {:?}", c.migration)));
        }
        if !(1..=100).contains(&self.automation.compact_waste_percent) {
            return Err(Error::Config("automation.compact_waste_percent must be between 1 and 100".into()));
        }
        if !["auto", "light", "dark"].contains(&self.appearance.theme.as_str()) {
            return Err(Error::Config("appearance.theme must be auto, light or dark".into()));
        }
        if !(0.8..=1.6).contains(&self.appearance.text_scale) {
            return Err(Error::Config("appearance.text_scale must be between 0.8 and 1.6".into()));
        }
        if !["auto", "stable", "pre-release"].contains(&self.updates.channel.as_str()) {
            return Err(Error::Config("updates.channel must be auto, stable or pre-release".into()));
        }
        if self.privacy.telemetry {
            return Err(Error::Config("privacy.telemetry cannot be enabled: Slimmy does not collect telemetry".into()));
        }
        self.exclusions()?;
        Ok(())
    }

    /// Compiled exclusion patterns.
    pub fn exclusions(&self) -> Result<GlobSet> {
        let mut builder = GlobSetBuilder::new();
        for pattern in &self.scan.exclude {
            let expanded = paths::expand_tilde(Path::new(pattern));
            let glob = Glob::new(&expanded.to_string_lossy()).map_err(|e| Error::Config(format!("scan.exclude {pattern:?}: {e}")))?;
            builder.add(glob);
        }
        builder.build().map_err(|e| Error::Config(e.to_string()))
    }

    pub fn scan_roots(&self) -> Vec<PathBuf> {
        self.scan.roots.iter().map(|p| paths::expand_tilde(p)).collect()
    }

    pub fn is_protected(&self, path: &Path) -> bool {
        self.scan.protected.iter().any(|p| path.starts_with(paths::expand_tilde(p)))
    }

    /// True when automation is allowed to act below `path`.
    pub fn is_approved(&self, path: &Path) -> bool {
        self.automation.approved_paths.iter().any(|p| path.starts_with(paths::expand_tilde(p)))
    }

    /// True when automatic work leaves `path` alone although its place is approved.
    pub fn is_skipped(&self, path: &Path) -> bool {
        self.automation.skip.iter().any(|p| path.starts_with(paths::expand_tilde(p)))
    }

    /// Read one value by dotted key (`compression.level_warm`).
    pub fn get(&self, key: &str) -> Result<String> {
        let value = toml::Value::try_from(self).map_err(|e| Error::Config(e.to_string()))?;
        let mut current = &value;
        for part in key.split('.') {
            current = current.get(part).ok_or_else(|| Error::NotFound(format!("configuration key {key}")))?;
        }
        Ok(match current {
            toml::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
    }

    /// Set one value by dotted key. The text is parsed as TOML, falling back to a string, and
    /// the whole configuration is validated before the change is accepted.
    pub fn set(&mut self, key: &str, raw: &str) -> Result<()> {
        let mut root = toml::Value::try_from(&*self).map_err(|e| Error::Config(e.to_string()))?;
        let parts: Vec<&str> = key.split('.').collect();
        let mut current = &mut root;
        for part in &parts[..parts.len() - 1] {
            current = current.get_mut(*part).ok_or_else(|| Error::NotFound(format!("configuration key {key}")))?;
        }
        let last = parts[parts.len() - 1];
        let table = current.as_table_mut().ok_or_else(|| Error::NotFound(format!("configuration key {key}")))?;
        let existing = table.get(last).ok_or_else(|| Error::NotFound(format!("configuration key {key}")))?;
        let parsed = match existing {
            toml::Value::String(_) => toml::Value::String(raw.to_string()),
            _ => format!("v = {raw}")
                .parse::<toml::Table>()
                .ok()
                .and_then(|mut t| t.remove("v"))
                .ok_or_else(|| Error::Invalid(format!("{raw:?} is not a valid value for {key}")))?,
        };
        table.insert(last.to_string(), parsed);
        let updated: Config = root.try_into().map_err(|e: toml::de::Error| Error::Invalid(format!("{key}: {}", e.message())))?;
        updated.validate()?;
        *self = updated;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_non_destructive() {
        let c = Config::default();
        c.validate().expect("defaults validate");
        assert!(!c.automation.enabled);
        assert!(!c.docker.prune_stopped_containers);
        assert!(!c.privacy.telemetry);
    }

    #[test]
    fn round_trips_through_toml() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let mut c = Config::default();
        c.compression.level_warm = 6;
        c.scan.exclude = vec!["**/secret/**".into()];
        c.save_to(&path).expect("save");
        assert_eq!(Config::load_from(&path).expect("load"), c);
    }

    #[test]
    fn rejects_unknown_keys_and_telemetry() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "[scan]\nrootz = []\n").expect("write");
        assert!(matches!(Config::load_from(&path), Err(Error::Config(_))));
        std::fs::write(&path, "[privacy]\ntelemetry = true\n").expect("write");
        assert!(matches!(Config::load_from(&path), Err(Error::Config(_))));
    }

    #[test]
    fn get_and_set_by_key() {
        let mut c = Config::default();
        assert_eq!(c.get("compression.codec").expect("get"), "zstd");
        c.set("compression.level_cold", "12").expect("set");
        assert_eq!(c.compression.level_cold, 12);
        c.set("appearance.theme", "dark").expect("set");
        assert_eq!(c.appearance.theme, "dark");
        assert!(c.set("compression.level_cold", "99").is_err());
        assert!(c.set("compression.codec", "brotli").is_err());
        assert!(c.set("nope.key", "1").is_err());
        assert_eq!(c.compression.level_cold, 12, "a rejected change leaves the configuration intact");
    }

    #[test]
    fn approval_and_protection_are_prefix_based() {
        let mut c = Config::default();
        c.automation.approved_paths = vec![PathBuf::from("/work")];
        c.scan.protected = vec![PathBuf::from("/work/prod")];
        assert!(c.is_approved(Path::new("/work/app/target")));
        assert!(!c.is_approved(Path::new("/workspace/app")));
        assert!(c.is_protected(Path::new("/work/prod/api")));
    }
}
