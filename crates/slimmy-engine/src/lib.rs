//! The optimization engine: scans, plans, applies, and keeps what it manages available.
//!
//! Everything a user interface or the daemon does goes through [`Engine`]. It owns no thread
//! and no long-lived state besides the history database; the mounts it starts live in their
//! own processes and survive it.

mod access;
mod apply;
mod disks;
mod fingerprint;
mod layout;
mod lock;
pub mod managed;
mod migrate;
pub mod plan;
mod rewrites;
mod state;
mod tune;

pub use apply::External;
pub use disks::{DiskAlert, DiskStatus, Disks};
pub use fingerprint::{Fingerprint, fingerprint};
pub use layout::Layout;
pub use lock::{JobLock, MOUNT_CHECK};
pub use managed::{Managed, Origin};
pub use migrate::detached::{DetachedStore, RelocationCandidate, suggested_relocations};
pub use migrate::{
    AdoptOptions, Migration, MigrationReport, Recovered, choose as choose_migration, copy_needs, in_place_needs, reserve as migration_reserve,
};
pub use plan::PlanOptions;
pub use rewrites::Rewritten;
pub use state::{HistoryEntry, State, Totals};
pub use tune::Tuning;

pub use access::{Elevate, Fixed, SystemElevate};
use migrate::Context;
use serde::{Deserialize, Serialize};
use slimmy_core::config::Config;
use slimmy_core::model::{ScanMode, ScanReport, Volume};
use slimmy_core::plan::Plan;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink, Throttle};
use slimmy_core::{Error, Result};
use slimmy_ecosystems::{Candidate, Env, Listing, Registry, RuleWarning};
#[cfg(target_os = "linux")]
use slimmy_fuse::control::{Client, Request};
use slimmy_fuse::mount;
pub use slimmy_fuse::mount::MountState;
use slimmy_scanner::ScanOptions;
use slimmy_storage::store::{GcProgress, Stats, VerifyReport};
use slimmy_storage::{Store, StoreOptions};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A managed directory as it stands right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedStatus {
    pub origin: Origin,
    pub location: PathBuf,
    /// `mounted`, `not-mounted`, `stale` (its process died), `obstructed` (something else sits
    /// at the path), `migrating` (an operation was interrupted) or `native`.
    pub state: String,
    /// Bytes the container occupies on disk now.
    pub disk_bytes: u64,
    /// Current size of the files. `None` when it could not be read: the directory is not
    /// mounted, or an older version mounted it.
    #[serde(default)]
    pub content_bytes: Option<u64>,
    /// Part of `disk_bytes` that no file uses any more, which a compaction gives back.
    #[serde(default)]
    pub waste_bytes: Option<u64>,
}

/// What the stores bring right now, as opposed to [`Totals`], which adds up what each operation
/// saved at the time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentSavings {
    /// Current size of the files, and what they take on disk, over the directories measured.
    pub content_bytes: u64,
    pub disk_bytes: u64,
    /// Part of `disk_bytes` that a compaction gives back.
    pub waste_bytes: u64,
    /// `content_bytes - disk_bytes`: negative when the stores take more than the files would.
    pub gain_bytes: i64,
    pub measured: usize,
    /// Directories in a store whose content could not be read, and that are not counted.
    pub unknown: usize,
}

impl CurrentSavings {
    pub fn of(managed: &[ManagedStatus]) -> CurrentSavings {
        let mut all = CurrentSavings::default();
        for m in managed.iter().filter(|m| m.state != "native") {
            let Some(content) = m.content_bytes else {
                all.unknown += 1;
                continue;
            };
            all.measured += 1;
            all.content_bytes += content;
            all.disk_bytes += m.disk_bytes;
            all.waste_bytes += m.waste_bytes.unwrap_or(0);
        }
        all.gain_bytes = all.content_bytes as i64 - all.disk_bytes as i64;
        all
    }

    /// Whether compacting is worth a suggestion: the stores take more than their files would, or
    /// enough of them is waste.
    pub fn suggests_compaction(&self) -> bool {
        self.waste_bytes >= SUGGESTED_WASTE_BYTES && (self.gain_bytes < 0 || self.waste_bytes >= 1 << 30 || self.waste_bytes * 2 >= self.disk_bytes)
    }
}

impl ManagedStatus {
    /// The store takes noticeably more than the files it holds.
    pub fn bigger_than_content(&self) -> bool {
        self.state != "native" && self.content_bytes.is_some_and(|content| self.disk_bytes > content + SUGGESTED_WASTE_BYTES)
    }
}

/// Waste below this is normal: it is not worth a word.
const SUGGESTED_WASTE_BYTES: u64 = 64 << 20;

pub struct Engine {
    pub layout: Layout,
    pub config: Config,
    pub registry: Registry,
    pub env: Env,
    /// Rule files that were skipped when the engine was opened.
    pub rule_warnings: Vec<RuleWarning>,
    /// The `slimmy-fs` executable, when it is not next to the current one or in `PATH`.
    pub helper: Option<PathBuf>,
    /// How the one privileged command (giving files back to the user) is run.
    pub elevate: std::sync::Arc<dyn Elevate>,
    uid: u32,
    state: Mutex<State>,
}

/// Part of a segment that must be garbage for a compaction to rewrite it on a volume short of
/// space, where every byte counts more than the writes.
pub const SHORT_OF_SPACE_WASTE_PERCENT: u8 = 10;

/// Whether `scope` names the directory at `path`: the directory itself, a folder above it, or
/// something inside it. An empty scope names every directory.
pub fn in_scope(path: &Path, scope: &[PathBuf]) -> bool {
    scope.is_empty() || scope.iter().any(|named| path.starts_with(named) || named.starts_with(path))
}

impl Engine {
    /// Open the engine on `layout` with the user's configuration, rules and environment.
    pub fn open(layout: Layout) -> Result<Engine> {
        let config = if layout.config_file.exists() { Config::load_from(&layout.config_file)? } else { Config::default() };
        let (registry, rule_warnings) = Registry::with_user_rules(&layout.rules_dir);
        let env = Env::from_process().ok_or_else(|| Error::NotFound("the home directory".into()))?;
        let mut engine = Engine::with(layout, config, registry, env)?;
        engine.rule_warnings = rule_warnings;
        Ok(engine)
    }

    /// Open the engine with explicit parts.
    pub fn with(layout: Layout, config: Config, registry: Registry, env: Env) -> Result<Engine> {
        config.validate()?;
        slimmy_platform::safefs::create_private_dir(&layout.data_dir)?;
        let state = State::open(&layout.state_db())?;
        if let Some(aside) = &state.set_aside {
            tracing::warn!(path = %aside.display(), "the state database was damaged; it was set aside and a new one started");
        }
        Ok(Engine {
            layout,
            config,
            registry,
            env,
            rule_warnings: Vec::new(),
            helper: None,
            elevate: std::sync::Arc::new(SystemElevate),
            uid: slimmy_platform::current_uid(),
            state: Mutex::new(state),
        })
    }

    /// Take the machine-wide job lock. Every operation that changes managed data must hold it.
    pub fn job_lock(&self, what: &str) -> Result<JobLock> {
        // Brief holders exist: give them a moment before reporting that something else is
        // running. The daemon checking its mounts may be starting a helper, which can take up to
        // `mount::start`'s 30 seconds for each directory: wait for it to finish rather than refuse
        // a person's request because of background upkeep.
        let start = Instant::now();
        // When something other than the mount check was first seen holding the lock. Counted from
        // there and not from the start: a lock being released has no name for an instant.
        let mut other_since = start;
        loop {
            match JobLock::acquire(&self.layout.data_dir.join("jobs.lock"), what) {
                Err(Error::Busy(holder)) => {
                    if holder.contains(MOUNT_CHECK) {
                        other_since = Instant::now();
                    }
                    if other_since.elapsed().as_secs() >= 3 || start.elapsed().as_secs() >= 120 {
                        return Err(Error::Busy(holder));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                other => return other,
            }
        }
    }

    /// The job lock if it is free right now, without waiting.
    pub fn try_job_lock(&self, what: &str) -> Option<JobLock> {
        JobLock::acquire(&self.layout.data_dir.join("jobs.lock"), what).ok()
    }

    /// A small value kept across restarts (pause state, last cycle...).
    pub fn setting(&self, key: &str) -> Option<String> {
        self.state().get(key).ok().flatten()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.state().set(key, value)
    }

    pub fn volumes(&self) -> Vec<Volume> {
        slimmy_platform::volumes::list_volumes()
    }

    fn context<'a>(&'a self, volumes: &'a [Volume]) -> Context<'a> {
        Context { layout: &self.layout, config: &self.config, volumes, uid: self.uid, helper: self.helper.clone(), home: Some(self.env.home.clone()) }
    }

    pub(crate) fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn record(&self, kind: &str, path: &Path, outcome: &str, (before, after): (u64, u64), started: Instant, detail: &str) {
        let entry = HistoryEntry {
            id: 0,
            at: slimmy_platform::now(),
            kind: kind.to_string(),
            path: path.display().to_string(),
            outcome: outcome.to_string(),
            physical_before: before,
            physical_after: after,
            duration_ms: started.elapsed().as_millis() as u64,
            detail: detail.to_string(),
        };
        if let Err(e) = self.state().record(&entry) {
            tracing::warn!(error = %e, "could not record history");
        }
    }

    // ───────────────────────────── Scanning and planning ─────────────────────────────

    /// Scan, account for what is already managed, and remember the report.
    pub fn scan(&self, mode: ScanMode, roots: Vec<PathBuf>, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<ScanReport> {
        let mut options = ScanOptions::from_config(&self.config, mode)?;
        options.skip = vec![self.layout.data_dir.clone(), self.layout.runtime_dir.clone()];
        if let Some(config_dir) = self.layout.config_file.parent() {
            options.skip.push(config_dir.to_path_buf());
        }
        if !roots.is_empty() {
            options.roots = roots;
        }
        // A scan of chosen directories is about those directories only.
        options.include_global = mode != ScanMode::Custom;
        let mut report = slimmy_scanner::scan(&options, &self.registry, &self.env, sink, cancel)?;
        self.account_for_managed(&mut report);
        if report.completed
            && mode != ScanMode::Custom
            && let Err(e) = managed::write_json(&self.layout.last_scan(), &report)
        {
            tracing::warn!(error = %e, "could not save the scan report");
        }
        Ok(report)
    }

    /// A managed directory is read through its mount: what it costs on disk is the size of
    /// its container, and there is nothing left to promise for it.
    fn account_for_managed(&self, report: &mut ScanReport) {
        let managed = managed::list(&self.layout, &report.volumes, self.uid);
        if managed.is_empty() {
            return;
        }
        let shares = store_shares(&managed, &Default::default());
        let fix = |target: &mut slimmy_core::model::Target| {
            if let Some(m) = managed.iter().find(|m| m.origin.path == target.path) {
                target.managed = true;
                target.estimate = Default::default();
                if m.is_store() {
                    target.size.physical = shares.get(&m.origin.path).copied().unwrap_or(target.size.physical);
                    target.size.shared = 0;
                }
            }
        };
        report.projects.iter_mut().flat_map(|p| p.targets.iter_mut()).for_each(fix);
        report.global_caches.iter_mut().for_each(fix);
        report.summarize();
    }

    pub fn last_scan(&self) -> Option<ScanReport> {
        managed::read_json(&self.layout.last_scan()).ok()
    }

    pub fn plan(&self, report: &ScanReport, options: &PlanOptions) -> Plan {
        plan::build(report, &self.config, options)
    }

    /// The adapter rule that recognizes `path` right now, if any. Used to re-validate a
    /// target immediately before acting on it: plans can be old, directories can be replaced.
    pub fn recognize(&self, path: &Path) -> Option<Candidate> {
        if let Some(candidate) = self.registry.global(&self.env).into_iter().find(|c| c.path == path) {
            return Some(candidate);
        }
        let name = path.file_name()?.to_str()?;
        let mut dir = path.parent();
        for _ in 0..12 {
            let current = dir?;
            if let Ok(listing) = Listing::read(current) {
                let findings = self.registry.inspect(current, &listing);
                if let Some(candidate) = findings.targets.into_iter().find(|c| c.path == path) {
                    return Some(candidate);
                }
                if !findings.ecosystems.is_empty()
                    && let Some(candidate) = self.registry.recursive_match(&findings.ecosystems, path, name)
                {
                    return Some(candidate);
                }
            }
            dir = current.parent();
        }
        None
    }

    /// A tool cache inside a recognized target (`target/debug/incremental`), described by the
    /// rule of that target. Only for removal: such a directory is never a unit of its own.
    pub fn recognize_cache(&self, path: &Path) -> Option<Candidate> {
        for owner in path.ancestors().skip(1).take(3) {
            let Some(target) = self.recognize(owner) else { continue };
            let relative = path.strip_prefix(owner).ok()?;
            if target.regenerable && slimmy_ecosystems::is_cache(self.registry.caches(&target.rule), relative) {
                return Some(Candidate { path: path.to_path_buf(), ..target });
            }
            return None; // the nearest target decides
        }
        None
    }

    // ───────────────────────────── Managed directories ─────────────────────────────

    pub fn managed(&self) -> Vec<ManagedStatus> {
        let volumes = self.volumes();
        let all = managed::list(&self.layout, &volumes, self.uid);
        let current = current_sizes(&all);
        let shares = store_shares(&all, &current);
        all.into_iter()
            .map(|m| {
                let state = if !m.is_store() {
                    "native"
                } else if managed::Journal::load(&m.location).is_some() {
                    "migrating"
                } else {
                    match mount::state(&m.origin.path) {
                        MountState::Mounted => "mounted",
                        MountState::Stale => "stale",
                        MountState::NotMounted if mount::is_placeholder(&m.origin.path) => "not-mounted",
                        MountState::NotMounted => "obstructed",
                    }
                };
                let disk_bytes = shares.get(&m.origin.path).copied().unwrap_or(0);
                let (content_bytes, waste_bytes) = current.get(&m.origin.path).map_or((None, None), |c| (Some(c.content), Some(c.waste)));
                ManagedStatus { origin: m.origin, location: m.location, state: state.to_string(), disk_bytes, content_bytes, waste_bytes }
            })
            .collect()
    }

    /// The managed directories without measuring them: cheap enough to call often.
    pub fn managed_brief(&self) -> Vec<Managed> {
        managed::list(&self.layout, &self.volumes(), self.uid)
    }

    fn find_managed(&self, volumes: &[Volume], path: &Path) -> Result<Managed> {
        managed::find(&self.layout, volumes, self.uid, path).ok_or_else(|| Error::NotFound(format!("{} is not managed by Slimmy", path.display())))
    }

    /// Move a directory into a compressed store served at the same path.
    pub fn adopt(&self, path: &Path, options: &AdoptOptions, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<MigrationReport> {
        let started = Instant::now();
        let volumes = self.volumes();
        let result = self.context(&volumes).adopt(path, options, sink, cancel);
        match &result {
            Ok(report) => self.record("adopt-into-store", path, "done", (report.physical_before, report.physical_after), started, ""),
            Err(e) => self.record(
                "adopt-into-store",
                path,
                if e.is_cancelled() { "cancelled" } else { "failed" },
                (0, 0),
                started,
                &state::failure_detail(e),
            ),
        }
        result
    }

    /// Turn a managed directory back into a plain one. Checks free space first; on any failure
    /// the store keeps serving the path and nothing is lost.
    pub fn restore(&self, path: &Path, assume_idle: bool, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<MigrationReport> {
        let started = Instant::now();
        let volumes = self.volumes();
        let result = self.find_managed(&volumes, path).and_then(|m| {
            if m.is_store() {
                self.context(&volumes).restore(&m, assume_idle, sink, cancel)
            } else {
                // Native compression: stop compressing new files; existing ones stay readable
                // as they are and lose their compression as they are rewritten.
                slimmy_storage::native::disable(path)?;
                std::fs::remove_file(&m.location).map_err(|e| Error::io(m.location.display().to_string(), e))?;
                Ok(MigrationReport {
                    path: path.to_path_buf(),
                    files: m.origin.files,
                    logical_bytes: m.origin.logical_bytes,
                    physical_before: 0,
                    physical_after: 0,
                    duration_ms: 0,
                    warnings: Vec::new(),
                })
            }
        });
        match &result {
            Ok(report) => self.record("restore", path, "done", (report.physical_before, report.physical_after), started, ""),
            Err(e) => self.record("restore", path, if e.is_cancelled() { "cancelled" } else { "failed" }, (0, 0), started, &state::failure_detail(e)),
        }
        result
    }

    /// Restore everything, smallest first so that as much as possible fits. Stops at the
    /// first directory that does not fit rather than filling the disk.
    pub fn restore_all(&self, assume_idle: bool, sink: &dyn ProgressSink, cancel: &CancelToken) -> Vec<(PathBuf, Result<MigrationReport>)> {
        let mut all = self.managed();
        all.sort_by_key(|m| m.origin.logical_bytes);
        let mut out = Vec::new();
        for m in all {
            let result = self.restore(&m.origin.path, assume_idle, sink, cancel);
            let stop = matches!(result, Err(Error::NoSpace { .. } | Error::Cancelled));
            out.push((m.origin.path, result));
            if stop {
                break;
            }
        }
        out
    }

    /// Serve managed directories and report their resulting mount states.
    pub fn mount_all(&self) -> Vec<(PathBuf, Result<MountState>)> {
        self.mount_within(&[])
    }

    /// Like [`Engine::mount_all`], for the directories `scope` names (see [`in_scope`]).
    pub fn mount_within(&self, scope: &[PathBuf]) -> Vec<(PathBuf, Result<MountState>)> {
        let volumes = self.volumes();
        let context = self.context(&volumes);
        managed::list(&self.layout, &volumes, self.uid)
            .into_iter()
            .filter(|m| m.is_store() && in_scope(&m.origin.path, scope))
            .map(|m| (m.origin.path.clone(), context.ensure_mounted(&m)))
            .collect()
    }

    /// Stop serving one managed directory. Refused while it is in use.
    pub fn unmount(&self, path: &Path) -> Result<()> {
        let volumes = self.volumes();
        let m = self.find_managed(&volumes, path)?;
        self.context(&volumes).unmount(&m)
    }

    /// Finish or undo interrupted migrations, then make sure everything is mounted.
    pub fn recover(&self) -> Vec<(PathBuf, Result<Recovered>)> {
        self.recover_within(&[])
    }

    /// Like [`Engine::recover`], for the directories `scope` names (see [`in_scope`]). Nothing
    /// is done to any other.
    pub fn recover_within(&self, scope: &[PathBuf]) -> Vec<(PathBuf, Result<Recovered>)> {
        let volumes = self.volumes();
        let started = Instant::now();
        // Where an adoption failed, an original may have been left set aside (see `recover`).
        let mut candidates: Vec<PathBuf> = self.state().failed_paths("adopt-into-store").unwrap_or_default().into_iter().map(PathBuf::from).collect();
        candidates.dedup();
        let out = self.context(&volumes).recover(&candidates, scope);
        for (path, result) in &out {
            match result {
                Ok(recovered) => self.record("repair", path, "done", (0, 0), started, recovered.outcome),
                Err(e) => {
                    // Tried again at each start: the same failure is worth one line of history.
                    let detail = state::failure_detail(e);
                    let last = self.state().last_entry("repair", &path.display().to_string()).ok().flatten();
                    if last.is_none_or(|last| last.outcome != "failed" || last.detail != detail) {
                        self.record("repair", path, "failed", (0, 0), started, &detail);
                    }
                }
            }
        }
        out
    }

    /// Run `work` on the store of a managed directory. The store has a single user at a time,
    /// so the directory is taken offline for the duration and must be idle.
    fn with_store<T>(&self, path: &Path, work: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
        let volumes = self.volumes();
        let m = self.find_managed(&volumes, path)?;
        if !m.is_store() {
            return Err(Error::Invalid(format!("{} is compressed by its filesystem; there is no store to inspect", path.display())));
        }
        let context = self.context(&volumes);
        let was_mounted = mount::state(path) == MountState::Mounted;
        if was_mounted {
            migrate::ensure_idle(path, false)?;
            context.unmount(&m)?;
        }
        if !mount::wait_store_released(&m.store_dir(), Duration::from_secs(60)) {
            return Err(Error::Busy(format!("the store of {} is in use", path.display())));
        }
        let result = Store::open(&m.store_dir(), StoreOptions::default()).and_then(|mut store| {
            let out = work(&mut store);
            store.close()?;
            out
        });
        if was_mounted && let Err(e) = context.ensure_mounted(&m) {
            tracing::error!(path = %path.display(), error = %e, "could not mount the store again");
            return Err(e);
        }
        result
    }

    /// Serve the managed directories that `wanted` picks by their path; the others are left alone.
    pub fn mount_where(&self, wanted: impl Fn(&Path) -> bool) -> Vec<(PathBuf, Result<MountState>)> {
        let volumes = self.volumes();
        let context = self.context(&volumes);
        let stores = managed::list(&self.layout, &volumes, self.uid).into_iter().filter(|m| m.is_store());
        stores.filter(|m| wanted(&m.origin.path)).map(|m| (m.origin.path.clone(), context.ensure_mounted(&m))).collect()
    }

    /// The access to the store a directory shares with its repository's other worktrees,
    /// which stay mounted meanwhile. `None` for a directory with a store of its own.
    #[cfg(target_os = "linux")]
    fn member_access(&self, path: &Path) -> Result<Option<migrate::members::Access>> {
        let volumes = self.volumes();
        let m = self.find_managed(&volumes, path)?;
        if m.origin.group.is_none() {
            return Ok(None);
        }
        self.context(&volumes).member_access(&m).map(Some)
    }

    /// The process serving a directory that has a store of its own, when it takes requests:
    /// those started by an older version do not.
    #[cfg(target_os = "linux")]
    fn serving(&self, path: &Path) -> Result<Option<Client>> {
        let m = self.find_managed(&self.volumes(), path)?;
        if m.is_store() && m.origin.group.is_none() { Client::connect(&m.store_dir()) } else { Ok(None) }
    }

    /// The stores in service, each once under one of its directories, with what they hold and
    /// waste. Those whose process does not answer (not mounted, or mounted by an older version)
    /// are left out.
    #[cfg(target_os = "linux")]
    pub fn stores_in_service(&self) -> Vec<(PathBuf, slimmy_storage::store::Space)> {
        let mut seen = std::collections::HashSet::new();
        let served = self.managed_brief().into_iter().filter(|m| m.is_store() && seen.insert(m.store_dir()));
        served
            .filter_map(|m| {
                let mut client = Client::connect(&m.store_dir()).ok()??;
                let space = client.call(&Request::Space, &mut |_, _| Ok(())).ok()?;
                Some((m.origin.path, space))
            })
            .collect()
    }

    #[cfg(not(target_os = "linux"))]
    pub fn stores_in_service(&self) -> Vec<(PathBuf, slimmy_storage::store::Space)> {
        Vec::new()
    }

    /// Bytes written to each managed directory since it was mounted, for those that can tell.
    #[cfg(target_os = "linux")]
    pub(crate) fn written_through_mounts(&self) -> std::collections::HashMap<PathBuf, u64> {
        use std::collections::{BTreeMap, HashMap};
        let mut stores: HashMap<PathBuf, BTreeMap<String, u64>> = HashMap::new();
        let all = self.managed_brief();
        for store in all.iter().filter(|m| m.is_store()).map(Managed::store_dir) {
            stores.entry(store).or_insert_with_key(|store| {
                let client = Client::connect_within(store, Some(Duration::from_secs(5))).ok().flatten();
                client.and_then(|mut client| client.call(&Request::Written, &mut |_, _| Ok(())).ok()).unwrap_or_default()
            });
        }
        all.iter()
            .filter(|m| m.is_store())
            .filter_map(|m| {
                let member = m.origin.group.as_ref().map_or("", |_| m.origin.id.as_str());
                Some((m.origin.path.clone(), *stores.get(&m.store_dir())?.get(member)?))
            })
            .collect()
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn written_through_mounts(&self) -> std::collections::HashMap<PathBuf, u64> {
        Default::default()
    }

    /// Whether [`Engine::compact`] has to unmount a directory, which then must be idle.
    pub fn compacts_offline(&self, path: &Path) -> bool {
        #[cfg(target_os = "linux")]
        if matches!(self.serving(path), Ok(Some(_))) || self.find_managed(&self.volumes(), path).is_ok_and(|m| m.origin.group.is_some()) {
            return false;
        }
        mount::state(path) == MountState::Mounted
    }

    /// Check every block of a managed directory against its checksum.
    pub fn verify(&self, path: &Path, cancel: &CancelToken) -> Result<VerifyReport> {
        #[cfg(target_os = "linux")]
        if let Some(access) = self.member_access(path)? {
            return access.verify();
        }
        self.with_store(path, |store| store.verify(&mut |_, _| cancel.checkpoint()))
    }

    pub fn store_stats(&self, path: &Path) -> Result<Stats> {
        #[cfg(target_os = "linux")]
        if let Some(access) = self.member_access(path)? {
            return access.stats();
        }
        #[cfg(target_os = "linux")]
        if let Some(mut client) = self.serving(path)? {
            return client.call(&Request::Stats, &mut |_, _| Ok(()));
        }
        self.with_store(path, |store| store.stats())
    }

    /// Reclaim the space of blocks no file refers to any more. A mounted directory stays
    /// mounted and in use, unless its process is of a version that cannot do it: see
    /// [`Engine::compacts_offline`].
    ///
    /// Only the parts of the store of which at least `min_waste_percent` is garbage are
    /// rewritten. Without it: half, or [`SHORT_OF_SPACE_WASTE_PERCENT`] on a volume short of
    /// space. Returns the bytes given back.
    ///
    /// The history keeps the runs that gave something back or failed.
    pub fn compact(&self, path: &Path, min_waste_percent: Option<u8>, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<u64> {
        let started = Instant::now();
        let store = self.find_managed(&self.volumes(), path)?.store_dir();
        let taken = || fingerprint(&store, &CancelToken::new()).map_or(0, |f| f.physical);
        let before = taken();
        let result = self.compact_store(path, min_waste_percent, sink, cancel);
        match &result {
            Ok(0) => {}
            Ok(_) => self.record("compact", path, "done", (before, taken()), started, ""),
            Err(error) if error.is_cancelled() || matches!(error, Error::Busy(_)) => {}
            Err(error) => self.record("compact", path, "failed", (0, 0), started, &state::failure_detail(error)),
        }
        result
    }

    fn compact_store(&self, path: &Path, min_waste_percent: Option<u8>, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<u64> {
        let short = || {
            slimmy_platform::volumes::volume_for(&self.volumes(), path)
                .is_some_and(|volume| volume.short_of_space(self.config.automation.disk_pressure_percent))
        };
        let percent = match min_waste_percent {
            Some(percent) => percent,
            None if short() => SHORT_OF_SPACE_WASTE_PERCENT,
            None => slimmy_storage::store::DEFAULT_MIN_WASTE_PERCENT,
        };
        let throttle = Throttle::new(sink);
        let mut shown = Progress { phase: "compact".into(), current: Some(path.display().to_string()), ..Default::default() };
        throttle.force(&mut shown);
        let mut report = |progress: &GcProgress| {
            shown.bytes_processed = progress.done_bytes;
            shown.bytes_total = Some(progress.total_bytes);
            throttle.tick(&mut shown);
            cancel.checkpoint()
        };
        #[cfg(target_os = "linux")]
        if let Some(access) = self.member_access(path)? {
            return access.compact(percent, &mut report).map(|report| report.bytes_reclaimed);
        }
        #[cfg(target_os = "linux")]
        if let Some(mut client) = self.serving(path)? {
            return client.compact(percent, &mut report).map(|report| report.bytes_reclaimed);
        }
        self.with_store(path, |store| store.gc_with(percent, &mut report).map(|report| report.bytes_reclaimed))
    }

    // ───────────────────────────── History ─────────────────────────────

    /// The most recent history entry of `kind` (an action id) for `path`.
    pub fn last_entry(&self, kind: &str, path: &Path) -> Option<HistoryEntry> {
        self.state().last_entry(kind, &path.display().to_string()).ok().flatten()
    }

    pub fn history(&self, limit: u32, offset: u32) -> Result<Vec<HistoryEntry>> {
        self.state().history(limit, offset)
    }

    pub fn totals(&self) -> Result<Totals> {
        self.state().totals()
    }

    pub fn export_history(&self, csv: bool) -> Result<String> {
        if csv { self.state().export_csv() } else { self.state().export_json() }
    }

    pub fn clear_history(&self) -> Result<u64> {
        self.state().clear_history()
    }
}

struct Current {
    content: u64,
    waste: u64,
}

/// What the processes serving the managed directories say about them, by directory. The waste
/// of a shared store is split like its size, see [`store_shares`].
#[cfg(target_os = "linux")]
fn current_sizes(all: &[Managed]) -> std::collections::HashMap<PathBuf, Current> {
    use std::collections::HashMap;
    let mut stores: HashMap<PathBuf, Vec<&Managed>> = HashMap::new();
    for m in all.iter().filter(|m| m.is_store()) {
        stores.entry(m.store_dir()).or_default().push(m);
    }
    let ask = |store: &Path, users: &[&Managed]| -> Result<Vec<(PathBuf, Current)>> {
        let Some(mut client) = Client::connect_within(store, Some(Duration::from_secs(5)))? else { return Ok(Vec::new()) };
        let space: slimmy_storage::store::Space = client.call(&Request::Space, &mut |_, _| Ok(()))?;
        let mut sizes = Vec::new();
        for m in users {
            let content = match m.origin.group {
                None => space.content_bytes,
                Some(_) => client.call(&Request::MemberContent { member: m.origin.id.clone() }, &mut |_, _| Ok(()))?,
            };
            sizes.push((m.origin.path.clone(), content));
        }
        let weight: u64 = sizes.iter().map(|(_, content)| content.max(&1)).sum();
        let share = |content: u64| (u128::from(space.waste_bytes) * u128::from(content.max(1)) / u128::from(weight.max(1))) as u64;
        Ok(sizes.into_iter().map(|(path, content)| (path, Current { content, waste: share(content) })).collect())
    };
    std::thread::scope(|scope| {
        let ask = &ask;
        let asked: Vec<_> = stores.iter().map(|(store, users)| scope.spawn(move || ask(store, users).unwrap_or_default())).collect();
        asked.into_iter().flat_map(|thread| thread.join().unwrap_or_default()).collect()
    })
}

#[cfg(not(target_os = "linux"))]
fn current_sizes(_: &[Managed]) -> std::collections::HashMap<PathBuf, Current> {
    Default::default()
}

/// The space each managed directory takes on disk, measured: its store, or for directories that
/// share a store, that store split between them in proportion to their size (the current one
/// when all of them are known, else the one they had when they moved in).
fn store_shares(all: &[Managed], current: &std::collections::HashMap<PathBuf, Current>) -> std::collections::HashMap<PathBuf, u64> {
    use std::collections::HashMap;
    let mut measured: HashMap<PathBuf, u64> = HashMap::new();
    let mut weights: HashMap<PathBuf, u64> = HashMap::new();
    let unknown: std::collections::HashSet<PathBuf> =
        all.iter().filter(|m| m.is_store() && !current.contains_key(&m.origin.path)).map(Managed::store_dir).collect();
    let weight_of = |m: &Managed| {
        let now = current.get(&m.origin.path).filter(|_| !unknown.contains(&m.store_dir()));
        now.map_or(m.origin.logical_bytes, |now| now.content).max(1)
    };
    for m in all.iter().filter(|m| m.is_store()) {
        let store = m.store_dir();
        measured.entry(store.clone()).or_insert_with(|| fingerprint(&store, &CancelToken::new()).map(|f| f.physical).unwrap_or(0));
        *weights.entry(store).or_default() += weight_of(m);
    }
    all.iter()
        .filter(|m| m.is_store())
        .map(|m| {
            let store = m.store_dir();
            let (total, weight) = (measured[&store], weights[&store]);
            let share = (u128::from(total) * u128::from(weight_of(m)) / u128::from(weight.max(1))) as u64;
            (m.origin.path.clone(), share)
        })
        .collect()
}
