//! The Slimmy daemon: a small background process that keeps managed directories served,
//! notices new projects in the places the user approved, and optimizes them when the machine
//! has resources to spare.
//!
//! What it never does: delete anything (automatic plans contain no cleanup), act outside the
//! approved paths, or take files away with it when it stops. Every managed directory is
//! served by its own helper process; stopping, crashing or uninstalling the daemon leaves
//! them all mounted.

mod watch;

use slimmy_core::config::Config;
use slimmy_core::model::{ScanMode, ScanReport};
use slimmy_core::plan::{ActionKind, Outcome, Skipped};
use slimmy_core::progress::{CancelToken, Progress, ProgressSink};
use slimmy_core::{Error, Result};
use slimmy_engine::{DiskAlert, Engine, JobLock, PlanOptions};
use slimmy_fuse::mount::{self, MountState};
use slimmy_i18n::{Arg, I18n};
use slimmy_ipc::{DaemonStatus, Event, Handler, JobInfo, Request, Responder, Response, Server};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::Duration;

/// Builds the engine: at start, and again when the configuration is reloaded.
pub type EngineFactory = Box<dyn Fn() -> Result<Engine> + Send + Sync>;
/// Shows a notification (kind, title, body); notices of one kind are grouped. Replaceable so
/// tests can listen.
pub type Notifier = Box<dyn Fn(&str, &str, &str) + Send + Sync>;

const PAUSED_KEY: &str = "daemon.paused";
const LAST_CYCLE_KEY: &str = "daemon.last_cycle";
/// A new project brings the next cycle forward to this many seconds from now: long enough
/// for a clone or an install to finish first.
const SETTLE_SECS: i64 = 600;
/// How long a held-back cycle waits before looking at the machine again.
/// Between automatic cycles while a volume holding approved folders is short of space.
const PRESSURE_INTERVAL_SECS: i64 = 30 * 60;
const RETRY_SECS: i64 = 120;
/// Looks around (30 seconds apart) between two looks at the waste in the stores: the first one
/// after start-up, the usual ones, and those while a disk is almost full.
const COMPACTION_TICKS_START: u32 = 20;
const COMPACTION_TICKS: u32 = 120;
const COMPACTION_TICKS_PRESSED: u32 = 20;
/// On a volume short of space, a store with this much waste is worth compacting already.
const PRESSED_WASTE_BYTES: u64 = 64 << 20;

#[derive(Default)]
struct Runtime {
    paused: bool,
    paused_until: Option<i64>,
    job: Option<JobInfo>,
    /// The cancel token of the running automatic cycle, so a pause can hold it.
    cycle: Option<CancelToken>,
    holding: Option<String>,
    last_cycle_at: Option<i64>,
    next_cycle_at: Option<i64>,
    /// Run a cycle at the next opportunity whatever the load (the user asked).
    forced: bool,
    /// The most recent scan of any kind, for planning.
    report: Option<Arc<ScanReport>>,
    disk_pressure: Vec<PathBuf>,
    pressure_notified: HashMap<PathBuf, i64>,
    mount_failures: HashMap<PathBuf, MountFailure>,
}

/// How long after a failed mount the next attempt comes: soon at first, as the reason may be a
/// passing one, then ever more rarely.
const MOUNT_RETRY_SECS: [i64; 3] = [30, 5 * 60, 60 * 60];

/// A managed directory that could not be mounted.
#[derive(Debug, Clone)]
struct MountFailure {
    /// Failures in a row since the location last changed.
    attempts: usize,
    next_at: i64,
    /// What the location looked like after the last attempt.
    seen: Option<Location>,
}

impl MountFailure {
    /// The state after one more failure, `before` being the one after the previous failure.
    fn after(before: Option<&MountFailure>, seen_before: &Option<Location>, seen: Option<Location>, now: i64) -> MountFailure {
        let attempts = before.filter(|failure| failure.seen == *seen_before).map_or(0, |failure| failure.attempts) + 1;
        MountFailure { attempts, next_at: now + MOUNT_RETRY_SECS[(attempts - 1).min(MOUNT_RETRY_SECS.len() - 1)], seen }
    }

    /// Whether to try again: the time has come, or something was done about the location.
    fn is_due(&self, seen: &Option<Location>, now: i64) -> bool {
        now >= self.next_at || self.seen != *seen
    }
}

/// What tells that a mount point was touched: replaced, emptied, filled, unsealed or mounted.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Location {
    id: slimmy_platform::fsmeta::FileId,
    /// Modification and status change times: (seconds, nanoseconds).
    times: [(i64, i64); 2],
}

impl Location {
    fn of(path: &Path) -> Option<Location> {
        let id = slimmy_platform::fsmeta::FileMeta::of(path).ok()?.id;
        #[cfg(unix)]
        let times = {
            use std::os::unix::fs::MetadataExt;
            let md = std::fs::symlink_metadata(path).ok()?;
            [(md.mtime(), md.mtime_nsec()), (md.ctime(), md.ctime_nsec())]
        };
        #[cfg(not(unix))]
        let times = [(slimmy_platform::fsmeta::FileMeta::of(path).ok()?.mtime, 0), (0, 0)];
        Some(Location { id, times })
    }
}

struct Shared {
    factory: EngineFactory,
    engine: RwLock<Arc<Engine>>,
    socket: PathBuf,
    started_at: i64,
    runtime: Mutex<Runtime>,
    wake: Condvar,
    stop: AtomicBool,
    subscribers: Mutex<Vec<(u64, Responder)>>,
    next_subscriber: AtomicU64,
    /// Jobs of this daemon waiting for the machine-wide lock: the mount check steps aside for
    /// them, or a short tick could take the lock again every time it is released.
    waiting: AtomicU64,
    notifier: Notifier,
    /// How often mounts and resources are looked at.
    tick: Duration,
    stop_server: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

/// One job at a time, in this process and across processes.
struct Job<'a> {
    shared: &'a Shared,
    _lock: JobLock,
}

impl Drop for Job<'_> {
    fn drop(&mut self) {
        self.shared.runtime().job = None;
        self.shared.broadcast_status();
    }
}

/// Progress of daemon-initiated work, sent to whoever is subscribed.
struct Broadcast<'a>(&'a Shared);

impl ProgressSink for Broadcast<'_> {
    fn update(&self, progress: &Progress) {
        self.0.broadcast(Event::Progress(progress.clone()));
    }
}

/// Stops a compaction as soon as the machine is needed for something else. What it gave back
/// stays so, and the next one goes on from there: there is no reason to keep it waiting.
struct Yielding<'a> {
    shared: &'a Shared,
    config: &'a Config,
    cancel: &'a CancelToken,
    looked: Mutex<std::time::Instant>,
}

impl ProgressSink for Yielding<'_> {
    fn update(&self, progress: &Progress) {
        let mut looked = self.looked.lock().unwrap_or_else(|e| e.into_inner());
        if self.shared.stopping() {
            self.cancel.cancel();
        } else if looked.elapsed() >= Duration::from_secs(2) {
            *looked = std::time::Instant::now();
            if let Some(reason) = self.shared.holding(self.config) {
                tracing::info!(reason, "compaction put off");
                self.cancel.cancel();
            }
        }
        self.shared.broadcast(Event::Progress(progress.clone()));
    }
}

impl Shared {
    fn runtime(&self) -> std::sync::MutexGuard<'_, Runtime> {
        self.runtime.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn engine(&self) -> Arc<Engine> {
        self.engine.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn reload(&self) -> Result<()> {
        let fresh = (self.factory)()?;
        *self.engine.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(fresh);
        Ok(())
    }

    fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn broadcast(&self, event: Event) {
        self.subscribers.lock().unwrap_or_else(|e| e.into_inner()).retain(|(_, responder)| responder.event(event.clone()));
    }

    fn broadcast_status(&self) {
        if !self.subscribers.lock().unwrap_or_else(|e| e.into_inner()).is_empty() {
            self.broadcast(Event::Status(Box::new(self.status())));
        }
    }

    fn notify(&self, config: &Config, wanted: bool, key: &str, path: Option<&Path>, bytes: Option<u64>) {
        self.broadcast(Event::Notice { key: key.to_string(), path: path.map(Path::to_path_buf), bytes });
        if !config.notifications.enabled || !wanted {
            return;
        }
        let i18n = I18n::new(&config.general.language);
        let shown = path.map(|p| p.display().to_string()).unwrap_or_default();
        let size = bytes.map(|b| i18n.bytes(b)).unwrap_or_default();
        // Grouped per volume or folder where each one matters; everything else per kind.
        let group = if matches!(key, "notice-disk-pressure" | "notice-rewritten") { format!("{key}:{shown}") } else { key.to_string() };
        (self.notifier)(&group, &i18n.t("app-name"), &i18n.get(key, &[("path", shown.as_str().into()), ("size", size.as_str().into())]));
    }

    /// One notice for the managed directories that could not be mounted in one pass.
    fn notify_mount_failures(&self, config: &Config, failed: &[PathBuf]) {
        match failed {
            [] => {}
            [one] => self.notify(config, config.notifications.on_error, "notice-mount-failed", Some(one), None),
            many => {
                self.broadcast(Event::Notice { key: "notice-mounts-failed".into(), path: None, bytes: None });
                if config.notifications.enabled && config.notifications.on_error {
                    let i18n = I18n::new(&config.general.language);
                    let body = i18n.get("notice-mounts-failed", &[("count", Arg::Number(many.len() as f64))]);
                    (self.notifier)("notice-mount-failed", &i18n.t("app-name"), &body);
                }
            }
        }
    }

    fn begin(&self, kind: &str, origin: &str) -> Result<Job<'_>> {
        let busy = |job: &JobInfo| Error::Busy(format!("the daemon is busy ({})", job.kind));
        if let Some(job) = &self.runtime().job {
            return Err(busy(job));
        }
        // Wait for the machine-wide lock without holding the runtime: the mount check holds that
        // lock and needs the runtime to finish, so holding both would leave each waiting for the
        // other.
        self.waiting.fetch_add(1, Ordering::SeqCst);
        let lock = self.engine().job_lock(&format!("{kind} by the daemon"));
        self.waiting.fetch_sub(1, Ordering::SeqCst);
        let lock = lock?;
        let mut runtime = self.runtime();
        if let Some(job) = &runtime.job {
            return Err(busy(job));
        }
        runtime.job = Some(JobInfo { kind: kind.to_string(), started_at: slimmy_platform::now(), origin: origin.to_string() });
        drop(runtime);
        self.broadcast_status();
        Ok(Job { shared: self, _lock: lock })
    }

    /// Why automatic work should not run right now, as a stable identifier.
    fn holding(&self, config: &Config) -> Option<&'static str> {
        {
            let mut runtime = self.runtime();
            if runtime.paused && runtime.paused_until.is_some_and(|until| until <= slimmy_platform::now()) {
                runtime.paused = false;
                runtime.paused_until = None;
                let _ = self.engine().set_setting(PAUSED_KEY, "");
            }
            if runtime.paused {
                return Some("paused");
            }
        }
        let resources = slimmy_platform::resources::sample();
        if config.performance.pause_on_battery && resources.on_battery == Some(true) {
            return Some("on-battery");
        }
        if resources.load_percent.is_some_and(|load| load > config.performance.pause_above_load_percent) {
            return Some("busy");
        }
        if resources.memory_total > 0 && resources.memory_available < config.performance.min_available_memory_mib << 20 {
            return Some("low-memory");
        }
        None
    }

    fn status(&self) -> DaemonStatus {
        let engine = self.engine();
        let managed = engine.managed_brief();
        let mounted = managed.iter().filter(|m| m.is_store() && mount::state(&m.origin.path) == MountState::Mounted).count();
        let runtime = self.runtime();
        DaemonStatus {
            version: env!("CARGO_PKG_VERSION").to_string(),
            pid: std::process::id(),
            started_at: self.started_at,
            automation: engine.config.automation.enabled,
            paused: runtime.paused,
            paused_until: runtime.paused_until,
            holding: runtime.holding.clone(),
            job: runtime.job.clone(),
            last_cycle_at: runtime.last_cycle_at,
            next_cycle_at: if engine.config.automation.enabled { runtime.next_cycle_at } else { None },
            managed: managed.len() as u32,
            mounted: mounted as u32,
            disk_pressure: runtime.disk_pressure.clone(),
            totals: engine.totals().unwrap_or_default(),
        }
    }

    fn set_paused(&self, minutes: Option<u64>) {
        let until = minutes.map(|m| slimmy_platform::now() + (m as i64).saturating_mul(60));
        let cycle = {
            let mut runtime = self.runtime();
            runtime.paused = true;
            runtime.paused_until = until;
            runtime.holding = Some("paused".into());
            runtime.cycle.clone()
        };
        // Work in progress stops at its next safe point and waits there.
        if let Some(cycle) = cycle {
            cycle.pause();
        }
        let _ = self.engine().set_setting(PAUSED_KEY, &until.map_or("forever".to_string(), |t| t.to_string()));
        self.broadcast_status();
        self.wake.notify_all();
    }

    fn resume(&self) {
        let cycle = {
            let mut runtime = self.runtime();
            runtime.paused = false;
            runtime.paused_until = None;
            runtime.holding = None;
            runtime.cycle.clone()
        };
        if let Some(cycle) = cycle {
            cycle.resume();
        }
        let _ = self.engine().set_setting(PAUSED_KEY, "");
        self.broadcast_status();
        self.wake.notify_all();
    }

    /// Keep every managed directory served. A mount that died is started again; one that
    /// cannot be is reported once and tried again ever more rarely, or as soon as its location
    /// changes. Its path keeps refusing access meanwhile.
    fn supervise_mounts(&self) {
        if self.waiting.load(Ordering::SeqCst) > 0 {
            return;
        }
        let engine = self.engine();
        // Never while a job runs, here or in another process: a restoration or a repair takes
        // its directory offline on purpose, and must not see it mounted again under its feet.
        let Some(_lock) = engine.try_job_lock(slimmy_engine::MOUNT_CHECK) else { return };
        let mut failed = Vec::new();
        let now = slimmy_platform::now();
        let known = self.runtime().mount_failures.clone();
        let before: HashMap<&Path, Option<Location>> = known.keys().map(|path| (path.as_path(), Location::of(path))).collect();
        let due = |path: &Path| known.get(path).is_none_or(|failure| failure.is_due(&before[path], now));
        for (path, result) in engine.mount_where(due) {
            match result {
                Ok(_) => {
                    self.runtime().mount_failures.remove(&path);
                }
                Err(error) => {
                    let seen_before = before.get(path.as_path()).cloned().flatten();
                    let failure = MountFailure::after(known.get(&path), &seen_before, Location::of(&path), now);
                    if self.runtime().mount_failures.insert(path.clone(), failure).is_none() {
                        tracing::error!(path = %path.display(), %error, "a managed directory could not be mounted");
                        failed.push(path);
                    }
                }
            }
        }
        self.notify_mount_failures(&engine.config, &failed);
    }

    /// Volumes that hold the user's approved places and are running out of room.
    fn check_disk_pressure(&self) {
        let engine = self.engine();
        let config = &engine.config;
        let threshold = config.automation.disk_pressure_percent;
        let volumes = engine.volumes();
        let mut places = watch::existing(&config.automation.approved_paths);
        places.push(engine.env.home.clone());
        let mut tight: Vec<PathBuf> = Vec::new();
        for place in &places {
            if let Some(volume) = slimmy_platform::volumes::volume_for(&volumes, place)
                && volume.short_of_space(threshold)
                && !tight.contains(&volume.mount_point)
            {
                tight.push(volume.mount_point.clone());
            }
        }
        let now = slimmy_platform::now();
        let mut fresh = Vec::new();
        {
            let mut runtime = self.runtime();
            for mount_point in &tight {
                if runtime.pressure_notified.get(mount_point).is_none_or(|at| now - at > 86_400) {
                    runtime.pressure_notified.insert(mount_point.clone(), now);
                    fresh.push(mount_point.clone());
                }
            }
            // Space is short: look for something to compress sooner than scheduled.
            if !fresh.is_empty() && config.automation.enabled && config.automation.act_on_disk_pressure {
                runtime.next_cycle_at = Some(runtime.next_cycle_at.map_or(now, |next| next.min(now + RETRY_SECS)));
            }
            runtime.disk_pressure = tight;
        }
        for mount_point in fresh {
            let available = volumes.iter().find(|v| v.mount_point == mount_point).map(|v| v.available);
            self.notify(config, config.notifications.on_disk_pressure, "notice-disk-pressure", Some(&mount_point), available);
        }
    }

    /// Count what is written to the disks, and warn about one that wears out too fast.
    fn check_disks(&self) {
        let engine = self.engine();
        match engine.sample_disks() {
            Ok(alerts) => {
                for (disk, alert) in alerts {
                    let name = PathBuf::from(if disk.model.is_empty() { disk.name } else { disk.model });
                    let (key, bytes) = match alert {
                        DiskAlert::UnusualWrites { per_day, .. } => ("notice-disk-writes", Some(per_day)),
                        DiskAlert::Worn { .. } | DiskAlert::WearingFast { .. } => ("notice-disk-wear", None),
                    };
                    self.notify(&engine.config, engine.config.notifications.on_disk_wear, key, Some(&name), bytes);
                }
            }
            Err(error) => tracing::warn!(%error, "what was written to the disks could not be noted"),
        }
    }

    /// One automatic cycle: scan the approved places, plan what the user allowed, apply it.
    fn cycle(&self, forced: bool) {
        let engine = self.engine();
        let config = &engine.config;
        let roots = watch::existing(&config.automation.approved_paths);
        let now = slimmy_platform::now();
        let schedule_next = |runtime: &mut Runtime, after: i64| runtime.next_cycle_at = Some(now + after);
        if roots.is_empty() {
            schedule_next(&mut self.runtime(), (config.automation.scan_interval_minutes as i64).max(1) * 60);
            return;
        }
        let job = match self.begin("automatic", "schedule") {
            Ok(job) => job,
            Err(error) => {
                tracing::debug!(%error, "automatic cycle postponed");
                schedule_next(&mut self.runtime(), RETRY_SECS);
                return;
            }
        };
        self.notify(config, config.notifications.on_cycle_start, "notice-cycle-started", None, None);
        let cancel = CancelToken::new();
        self.runtime().cycle = Some(cancel.clone());
        let done = AtomicBool::new(false);
        let sink = Broadcast(self);
        let applied = std::thread::scope(|scope| {
            // The governor: while the cycle runs, it is held whenever the machine is busy, on
            // battery or short of memory, and let go again afterwards.
            scope.spawn(|| {
                while !done.load(Ordering::SeqCst) {
                    if self.stopping() {
                        cancel.cancel();
                        cancel.resume();
                        break;
                    }
                    let holding = self.holding(config).filter(|reason| !forced || *reason == "paused");
                    let changed = {
                        let mut runtime = self.runtime();
                        let changed = runtime.holding.as_deref() != holding;
                        runtime.holding = holding.map(str::to_string);
                        changed
                    };
                    if holding.is_some() {
                        cancel.pause()
                    } else {
                        cancel.resume()
                    }
                    if changed {
                        self.broadcast_status();
                    }
                    std::thread::sleep(self.tick.min(Duration::from_secs(5)));
                }
            });
            let outcome = (|| -> Result<_> {
                // First, whatever an interruption left half done.
                for (path, result) in engine.recover() {
                    match result {
                        Ok(recovered) => tracing::warn!(path = %path.display(), outcome = recovered.outcome, "finished an interrupted operation"),
                        Err(error) => tracing::error!(path = %path.display(), %error, "an interrupted operation could not be repaired"),
                    }
                }
                let report = engine.scan(ScanMode::Custom, roots, &sink, &cancel)?;
                let mut plan = engine.plan(&report, &PlanOptions { include_cleanup: false, automatic: true, ..PlanOptions::default() });
                skip_known_failures(&engine, &report, &mut plan);
                self.enforce_quota(&engine, &report, &mut plan);
                let applied = engine.apply(&plan, Some(&report), None, &sink, &cancel);
                self.runtime().report = Some(Arc::new(report));
                Ok((plan, applied))
            })();
            done.store(true, Ordering::SeqCst);
            outcome
        });
        // Tell what happened before the cycle shows as finished, so that whoever waits for its
        // end also sees its notices.
        match applied {
            Ok((applied_plan, applied)) => {
                let saved = applied.saved_compression + applied.saved_dedup;
                tracing::info!(actions = applied.results.len(), saved, failed = applied.failed(), "automatic cycle finished");
                if saved > 0 {
                    self.notify(config, config.notifications.on_completion, "notice-optimized", None, Some(saved));
                }
                if let Some(failed) = applied.results.iter().find(|r| matches!(r.outcome, Outcome::Failed { .. })) {
                    tracing::warn!(action = failed.action, "an automatic action failed");
                    let path = applied_plan.actions.iter().find(|a| a.id == failed.action).and_then(|a| action_path(&a.kind));
                    let key = if path.is_some() { "notice-action-failed" } else { "notice-cycle-failed" };
                    self.notify(config, config.notifications.on_error, key, path.as_deref(), None);
                }
            }
            Err(error) if error.is_cancelled() => tracing::info!("automatic cycle cancelled"),
            Err(error) => {
                tracing::error!(%error, "automatic cycle failed");
                self.notify(config, config.notifications.on_error, "notice-cycle-failed", None, None);
            }
        }
        {
            let mut runtime = self.runtime();
            runtime.cycle = None;
            runtime.last_cycle_at = Some(now);
            runtime.forced = false;
            // Short of space: come back within half an hour for what has gone quiet since.
            let interval = (config.automation.scan_interval_minutes as i64).max(1) * 60;
            let pressed = config.automation.act_on_disk_pressure && !runtime.disk_pressure.is_empty();
            schedule_next(&mut runtime, if pressed { interval.min(PRESSURE_INTERVAL_SECS) } else { interval });
        }
        let _ = engine.set_setting(LAST_CYCLE_KEY, &now.to_string());
        drop(job);
    }

    /// Follow how much is written to each folder, and tell once about those that a store does
    /// not suit. What to do about them is the user's choice.
    fn look_at_writes(&self) {
        let engine = self.engine();
        let now = slimmy_platform::now();
        let found = engine.sample_writes(now).and_then(|()| engine.rewritten_to_announce(now));
        match found {
            Ok(found) => {
                for r in found {
                    self.notify(&engine.config, engine.config.notifications.on_completion, "notice-rewritten", Some(&r.path), Some(r.bytes_a_day));
                }
            }
            Err(error) => tracing::warn!(%error, "the writes to the managed folders could not be followed"),
        }
    }

    /// Give back the space that deleted and rewritten files still take in the stores. Folders
    /// stay mounted and in use; those whose process cannot do that are left alone (ADR 0017).
    fn compact_stores(&self) {
        let engine = self.engine();
        let config = &engine.config;
        if !config.automation.compact || self.holding(config).is_some() {
            return;
        }
        let volumes = engine.volumes();
        let mut wasteful = Vec::new();
        for (path, space) in engine.stores_in_service() {
            let pressed = config.automation.act_on_disk_pressure
                && slimmy_platform::volumes::volume_for(&volumes, &path)
                    .is_some_and(|volume| volume.short_of_space(config.automation.disk_pressure_percent));
            let mut percent = config.automation.compact_waste_percent;
            let mut bytes = config.automation.compact_waste_bytes;
            if pressed {
                percent = percent.min(slimmy_engine::SHORT_OF_SPACE_WASTE_PERCENT);
                bytes = bytes.min(PRESSED_WASTE_BYTES);
            }
            if space.is_wasteful(percent, bytes) {
                wasteful.push((space.waste_bytes, path, percent));
            }
        }
        if wasteful.is_empty() {
            return;
        }
        let _job = match self.begin("compact", "schedule") {
            Ok(job) => job,
            Err(error) => {
                tracing::debug!(%error, "compaction postponed");
                return;
            }
        };
        wasteful.sort_by_key(|(waste, _, _)| std::cmp::Reverse(*waste));
        let cancel = CancelToken::new();
        let sink = Yielding { shared: self, config, cancel: &cancel, looked: Mutex::new(std::time::Instant::now()) };
        let mut given_back = 0;
        for (_, path, percent) in wasteful {
            // Unmounted, or mounted by an older version meanwhile: never taken offline for this.
            if engine.compacts_offline(&path) {
                continue;
            }
            match engine.compact(&path, Some(percent), &sink, &cancel) {
                Ok(bytes) => {
                    tracing::info!(path = %path.display(), bytes, "store compacted");
                    given_back += bytes;
                }
                Err(error) if error.is_cancelled() => break,
                Err(error) => tracing::warn!(path = %path.display(), %error, "a store could not be compacted"),
            }
        }
        if given_back > 0 {
            self.notify(config, config.notifications.on_completion, "notice-compacted", None, Some(given_back));
        }
    }

    /// Stop adopting once the stores would outgrow the space the user gave them.
    fn enforce_quota(&self, engine: &Engine, report: &ScanReport, plan: &mut slimmy_core::plan::Plan) {
        let quota = engine.config.automation.managed_quota_bytes;
        if quota == 0 {
            return;
        }
        let mut used: u64 = engine.managed().iter().map(|m| m.disk_bytes).sum();
        for action in plan.actions.iter_mut().filter(|a| a.selected) {
            if let ActionKind::AdoptIntoStore { path } = &action.kind {
                let physical = report.targets().find(|t| &t.path == path).map_or(0, |t| t.size.physical);
                let projected = physical.saturating_sub(action.estimated_savings);
                if used + projected > quota {
                    action.selected = false;
                    plan.skipped.push(Skipped { path: path.clone(), reason: "quota".into() });
                } else {
                    used += projected;
                }
            }
        }
    }

    /// The background loop: supervision on every tick, a cycle when one is due.
    fn schedule(&self) {
        let engine = self.engine();
        // First of all, finish what a crash interrupted and serve what is managed.
        for (path, result) in engine.recover() {
            match result {
                Ok(recovered) => tracing::warn!(path = %path.display(), outcome = recovered.outcome, "finished an interrupted operation"),
                Err(error) => tracing::error!(path = %path.display(), %error, "an interrupted operation could not be repaired; run `slimmy repair`"),
            }
        }
        drop(engine);
        let mut last_pressure_check = 0;
        let mut until_compaction = COMPACTION_TICKS_START;
        let mut pressed = false;
        let mut looked = std::time::Instant::now();
        let mut last_disk_check = 0;
        loop {
            if self.stopping() {
                break;
            }
            self.supervise_mounts();
            let now = slimmy_platform::now();
            if now - last_pressure_check >= 300 {
                last_pressure_check = now;
                self.check_disk_pressure();
            }
            // The loop also wakes up between two ticks, for a request.
            if looked.elapsed() >= self.tick {
                looked = std::time::Instant::now();
                until_compaction = until_compaction.saturating_sub(1);
            }
            // A disk that has just become almost full does not wait for the usual time.
            let was_pressed = std::mem::replace(&mut pressed, !self.runtime().disk_pressure.is_empty());
            if until_compaction == 0 || (pressed && !was_pressed) {
                until_compaction = if pressed { COMPACTION_TICKS_PRESSED } else { COMPACTION_TICKS };
                self.look_at_writes();
                self.compact_stores();
            }
            // Seldom: noting the writes is itself a write.
            if now - last_disk_check >= 3600 {
                last_disk_check = now;
                self.check_disks();
            }
            let engine = self.engine();
            let (due, forced) = {
                let runtime = self.runtime();
                (runtime.next_cycle_at.is_some_and(|next| next <= now), runtime.forced)
            };
            if forced || (engine.config.automation.enabled && due) {
                let holding = self.holding(&engine.config).filter(|reason| !forced || *reason == "paused");
                let changed = {
                    let mut runtime = self.runtime();
                    let changed = runtime.holding.as_deref() != holding;
                    runtime.holding = holding.map(str::to_string);
                    if holding.is_some() && !forced {
                        runtime.next_cycle_at = Some(now + RETRY_SECS);
                    }
                    changed
                };
                if changed {
                    self.broadcast_status();
                }
                if holding.is_none() {
                    drop(engine);
                    self.cycle(forced);
                    continue;
                }
            }
            // Sleep until the next tick, or until something changes (resume, run now, stop).
            let runtime = self.runtime();
            let _ = self.wake.wait_timeout(runtime, self.tick);
        }
    }

    /// Watch the approved places; a new directory brings the next cycle forward.
    fn watch(&self) {
        while !self.stopping() {
            let engine = self.engine();
            let roots = watch::existing(&engine.config.automation.approved_paths);
            let watcher = if engine.config.automation.enabled { watch::Watcher::new(&watch::watch_list(&roots)) } else { None };
            drop(engine);
            // The watch list is rebuilt regularly: new first-level directories join it.
            let rebuild_at = std::time::Instant::now() + Duration::from_secs(900);
            while !self.stopping() && std::time::Instant::now() < rebuild_at {
                match &watcher {
                    Some(watcher) => {
                        if watcher.wait(1000) {
                            let soon = slimmy_platform::now() + SETTLE_SECS;
                            let mut runtime = self.runtime();
                            if runtime.next_cycle_at.is_none_or(|next| next > soon) {
                                runtime.next_cycle_at = Some(soon);
                                tracing::debug!("something new appeared in an approved location; next cycle brought forward");
                            }
                            break;
                        }
                    }
                    None => std::thread::sleep(Duration::from_secs(1)),
                }
            }
        }
    }

    fn latest_report(&self) -> Result<Arc<ScanReport>> {
        if let Some(report) = self.runtime().report.clone() {
            return Ok(report);
        }
        self.engine().last_scan().map(Arc::new).ok_or_else(|| Error::NotFound("a completed scan; scan first".into()))
    }
}

impl Handler for Shared {
    fn handle(&self, request: Request, responder: &Responder, cancel: &CancelToken) -> Result<Response> {
        let engine = self.engine();
        let origin: &str = &responder.client;
        match request {
            Request::Status => Ok(Response::Status(Box::new(self.status()))),
            Request::Scan { mode, roots } => {
                let _job = self.begin("scan", origin)?;
                let report = engine.scan(mode, roots, responder, cancel)?;
                self.runtime().report = Some(Arc::new(report.clone()));
                Ok(Response::Scan(Box::new(report)))
            }
            Request::LastScan => Ok(Response::LastScan(self.latest_report().ok().map(|report| Box::new((*report).clone())))),
            Request::Plan { options } => {
                // A plan made for a person: never the daemon's own unattended rules.
                let options = PlanOptions { automatic: false, ..options };
                Ok(Response::Plan(Box::new(engine.plan(&*self.latest_report()?, &options))))
            }
            Request::Apply { plan } => {
                let _job = self.begin("apply", origin)?;
                let report = self.latest_report().ok();
                // Docker actions are re-checked against the daemon's state by the executor.
                let docker = slimmy_docker::Executor::new(engine.config.docker.clone());
                let applied = engine.apply(&plan, report.as_deref(), Some(&docker), responder, cancel);
                Ok(Response::Apply(Box::new(applied)))
            }
            Request::Managed => Ok(Response::Managed(engine.managed())),
            Request::Restore { path, assume_idle } => {
                let _job = self.begin("restore", origin)?;
                let rewritten = engine.rewritten(slimmy_platform::now()).iter().any(|r| r.path == path);
                let report = engine.restore(&path, assume_idle, responder, cancel)?;
                if rewritten {
                    engine.leave_alone(&path)?;
                    self.reload()?;
                }
                Ok(Response::Restore(report))
            }
            Request::History { limit, offset } => engine.history(limit.min(10_000), offset).map(Response::History),
            Request::Totals => engine.totals().map(Response::Totals),
            Request::Pause { minutes } => {
                self.set_paused(minutes);
                Ok(Response::Done)
            }
            Request::Resume => {
                self.resume();
                Ok(Response::Done)
            }
            Request::RunNow => {
                if watch::existing(&engine.config.automation.approved_paths).is_empty() {
                    return Err(Error::Invalid("no approved location exists; add one to automation.approved_paths".into()));
                }
                self.runtime().forced = true;
                self.wake.notify_all();
                Ok(Response::Done)
            }
            Request::Reload => {
                self.reload()?;
                self.broadcast_status();
                self.wake.notify_all();
                Ok(Response::Done)
            }
            Request::Subscribe => {
                let id = self.next_subscriber.fetch_add(1, Ordering::SeqCst);
                responder.event(Event::Status(Box::new(self.status())));
                self.subscribers.lock().unwrap_or_else(|e| e.into_inner()).push((id, responder.clone()));
                // Held open until the client leaves (a failed write drops the subscription)
                // or the daemon stops. A periodic status doubles as the liveness probe.
                let mut quiet = 0u32;
                while !self.stopping() && !cancel.is_cancelled() {
                    std::thread::sleep(Duration::from_millis(200));
                    quiet += 1;
                    if quiet.is_multiple_of(75) {
                        self.broadcast_status();
                    }
                    if !self.subscribers.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|(other, _)| *other == id) {
                        break;
                    }
                }
                self.subscribers.lock().unwrap_or_else(|e| e.into_inner()).retain(|(other, _)| *other != id);
                Ok(Response::Done)
            }
            Request::Shutdown => {
                self.shutdown();
                Ok(Response::Done)
            }
            // Answered by the server itself.
            Request::Cancel { .. } => Ok(Response::Done),
        }
    }
}

impl Shared {
    fn shutdown(&self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(cycle) = self.runtime().cycle.clone() {
            // A running migration rolls back to the untouched original.
            cycle.cancel();
            cycle.resume();
        }
        self.wake.notify_all();
        if let Some(stop) = self.stop_server.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            stop();
        }
    }
}

pub struct Daemon {
    shared: Arc<Shared>,
}

impl Daemon {
    /// Prepare a daemon that will listen on `socket`. Nothing runs until [`Daemon::run`].
    pub fn new(factory: EngineFactory, socket: &Path) -> Result<Daemon> {
        let engine = factory()?;
        let now = slimmy_platform::now();
        let mut runtime = Runtime::default();
        // Pause and schedule survive restarts.
        match engine.setting(PAUSED_KEY).as_deref() {
            Some("forever") => runtime.paused = true,
            Some(until) => {
                if let Ok(until) = until.parse::<i64>()
                    && until > now
                {
                    runtime.paused = true;
                    runtime.paused_until = Some(until);
                }
            }
            None => {}
        }
        runtime.last_cycle_at = engine.setting(LAST_CYCLE_KEY).and_then(|at| at.parse().ok());
        let interval = (engine.config.automation.scan_interval_minutes as i64).max(1) * 60;
        // Never straight away: a session that just started has better things to do.
        runtime.next_cycle_at = Some(runtime.last_cycle_at.map_or(now + RETRY_SECS, |last| (last + interval).max(now + RETRY_SECS)));
        Ok(Daemon {
            shared: Arc::new(Shared {
                factory,
                engine: RwLock::new(Arc::new(engine)),
                socket: socket.to_path_buf(),
                started_at: now,
                runtime: Mutex::new(runtime),
                wake: Condvar::new(),
                stop: AtomicBool::new(false),
                subscribers: Mutex::default(),
                next_subscriber: AtomicU64::new(1),
                waiting: AtomicU64::new(0),
                notifier: {
                    let grouped = slimmy_platform::notify::Grouped::new();
                    Box::new(move |key, title, body| {
                        grouped.send(key, title, body);
                    })
                },
                tick: Duration::from_secs(30),
                stop_server: Mutex::new(None),
            }),
        })
    }

    /// Replace how notifications are shown, and how often the daemon looks around.
    pub fn with(mut self, notifier: Notifier, tick: Duration) -> Daemon {
        if let Some(shared) = Arc::get_mut(&mut self.shared) {
            shared.notifier = notifier;
            shared.tick = tick;
        }
        self
    }

    /// A handle that stops the daemon from another thread (signals, tests).
    pub fn stopper(&self) -> impl Fn() + Send + Sync + 'static + use<> {
        let shared = self.shared.clone();
        move || shared.shutdown()
    }

    /// Serve until asked to stop. Fails immediately when another daemon is already running.
    pub fn run(&self) -> Result<()> {
        let server = Server::bind(&self.shared.socket, slimmy_platform::current_uid())?;
        *self.shared.stop_server.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(server.stopper()));
        tracing::info!(socket = %self.shared.socket.display(), "daemon started");
        std::thread::scope(|scope| {
            scope.spawn(|| self.shared.schedule());
            scope.spawn(|| self.shared.watch());
            server.run(self.shared.clone());
            // Reached through `shutdown`, or if the listener broke: stop the rest either way.
            self.shared.stop.store(true, Ordering::SeqCst);
            self.shared.wake.notify_all();
        });
        tracing::info!("daemon stopped; managed directories stay mounted");
        Ok(())
    }
}

/// The directory an action works on, when it works on one.
fn action_path(kind: &ActionKind) -> Option<PathBuf> {
    match kind {
        ActionKind::CompressNative { path, .. }
        | ActionKind::AdoptIntoStore { path }
        | ActionKind::CleanDirectory { path }
        | ActionKind::PruneCache { path }
        | ActionKind::CleanVariants { path }
        | ActionKind::FixAccess { path } => Some(path.clone()),
        ActionKind::DedupFiles { paths, .. } => paths.first().cloned(),
        ActionKind::DockerRemove { .. } | ActionKind::DockerBuildCachePrune { .. } => None,
    }
}

/// Errors that come back the same way every time until something changes in the directory.
const LASTING_FAILURES: [&str; 3] = ["permission-denied", "refused", "unsupported"];

/// Leave out what failed for a lasting reason last time and has not changed since: trying
/// again every cycle only repeats the failure and its notification.
fn skip_known_failures(engine: &Engine, report: &ScanReport, plan: &mut slimmy_core::plan::Plan) {
    for action in plan.actions.iter_mut().filter(|a| a.selected) {
        let Some(path) = action_path(&action.kind) else { continue };
        let Some(last) = engine.last_entry(action.kind.id(), &path) else { continue };
        if last.outcome != "failed" || !LASTING_FAILURES.contains(&last.code()) {
            continue;
        }
        let newest = report.targets().find(|t| t.path == path).and_then(|t| t.newest_mtime).unwrap_or(0);
        // Giving the files back to the user is the change that matters most, and it leaves
        // modification times as they were.
        let fixed = engine.last_entry("fix-access", &path).is_some_and(|fix| fix.outcome == "done" && fix.at >= last.at);
        if newest <= last.at && !fixed {
            action.selected = false;
            plan.skipped.push(Skipped { path, reason: "failed-before".into() });
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use slimmy_core::progress::NoProgress;
    use slimmy_ecosystems::{Env, Os, Registry};
    use slimmy_engine::{AdoptOptions, Layout};

    #[test]
    fn a_mount_that_keeps_failing_is_tried_ever_more_rarely_until_its_location_changes() {
        let root = tempfile::tempdir().expect("tempdir");
        let seen = Location::of(root.path());
        let mut failure = MountFailure::after(None, &None, seen.clone(), 1000);
        let mut waits = vec![failure.next_at - 1000];
        for _ in 0..3 {
            let now = failure.next_at;
            assert!(!failure.is_due(&seen, now - 1) && failure.is_due(&seen, now));
            failure = MountFailure::after(Some(&failure), &seen, seen.clone(), now);
            waits.push(failure.next_at - now);
        }
        assert_eq!(waits, [30, 300, 3600, 3600]);

        std::fs::write(root.path().join("new"), "").expect("write");
        let changed = Location::of(root.path());
        assert!(failure.is_due(&changed, failure.next_at - 1));
        let again = MountFailure::after(Some(&failure), &changed, changed.clone(), 5000);
        assert_eq!((again.attempts, again.next_at), (1, 5030));
    }

    /// An adoption refused for a lasting reason is not tried again every cycle; once the
    /// directory changes, it is. On Linux, where the refusal it relies on is the one a missing
    /// mount helper gives.
    #[test]
    fn a_lasting_failure_is_not_repeated_until_the_directory_changes() {
        let root = tempfile::tempdir().expect("tempdir");
        let home = root.path().join("home");
        let modules = home.join("code/app/node_modules");
        std::fs::create_dir_all(modules.join(".git")).expect("dirs");
        std::fs::write(home.join("code/app/package.json"), "{}").expect("manifest");
        let text = "module.exports = function () { return require('left-pad') }\n".repeat(400_000);
        std::fs::write(modules.join("index.js"), &text).expect("content");
        let engine = Engine::with(Layout::under(&root.path().join("slimmy")), Config::default(), Registry::builtin(), Env::new(&home, Os::Linux))
            .expect("engine");
        let refused = engine.adopt(&modules, &AdoptOptions::default(), &NoProgress, &CancelToken::new());
        assert!(matches!(refused, Err(Error::Refused(_))), "{refused:?}");

        let plan_now = || {
            let report = engine.scan(ScanMode::Custom, vec![home.clone()], &NoProgress, &CancelToken::new()).expect("scan");
            let mut plan = engine.plan(&report, &PlanOptions::default());
            assert!(plan.actions.iter().any(|a| a.kind == ActionKind::AdoptIntoStore { path: modules.clone() } && a.selected), "{plan:?}");
            skip_known_failures(&engine, &report, &mut plan);
            plan
        };
        let plan = plan_now();
        assert!(plan.actions.iter().all(|a| !a.selected));
        assert!(plan.skipped.iter().any(|s| s.path == modules && s.reason == "failed-before"));

        let later = std::time::SystemTime::now() + Duration::from_secs(120);
        std::fs::File::options().write(true).open(modules.join("index.js")).expect("open").set_modified(later).expect("touch");
        let plan = plan_now();
        assert!(plan.actions.iter().any(|a| a.selected), "changed since: tried again");
    }
}
