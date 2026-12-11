//! What the desktop knows and what it is doing.
//!
//! The engine is used in-process, as the command line uses it: every operation runs on its own
//! thread with a fresh `Engine`, takes the machine-wide job lock like the CLI and the daemon,
//! and reports real progress through a channel. Nothing here invents a number: what is shown
//! comes from the engine, the state database or the daemon.

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::{AppContext, Context, Global, SharedString};
use slimmy_core::model::{ScanMode, ScanReport, Volume};
use slimmy_core::plan::{ActionKind, ApplyReport, Plan};
use slimmy_core::{CancelToken, Config, Error, Progress, ProgressSink, Result};
use slimmy_docker::{CleanupOptions, CleanupPlan, DockerReport};
use slimmy_engine::{Engine, HistoryEntry, Layout, ManagedStatus, Migration, PlanOptions, Totals, Tuning};
use slimmy_i18n::{Arg, I18n};
use slimmy_ipc::{Client, DaemonStatus, Request, Response};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The translations, shared by every view.
pub struct Tr(pub Arc<I18n>);

impl Global for Tr {}

pub fn t(cx: &gpui::App, key: &str) -> SharedString {
    cx.global::<Tr>().0.t(key).into()
}

pub fn f(cx: &gpui::App, key: &str, args: &[(&str, Arg<'_>)]) -> SharedString {
    cx.global::<Tr>().0.get(key, args).into()
}

pub fn i18n(cx: &gpui::App) -> Arc<I18n> {
    cx.global::<Tr>().0.clone()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Dashboard,
    Projects,
    Docker,
    Storage,
    Activity,
    Settings,
}

impl Screen {
    pub const ALL: [Screen; 6] = [Screen::Dashboard, Screen::Projects, Screen::Docker, Screen::Storage, Screen::Activity, Screen::Settings];

    pub fn key(self) -> &'static str {
        match self {
            Screen::Dashboard => "dashboard",
            Screen::Projects => "projects",
            Screen::Docker => "docker",
            Screen::Storage => "storage",
            Screen::Activity => "activity",
            Screen::Settings => "settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Screen::Dashboard => "dashboard",
            Screen::Projects => "projects",
            Screen::Docker => "docker",
            Screen::Storage => "storage",
            Screen::Activity => "activity",
            Screen::Settings => "settings",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Daemon {
    NotRunning,
    Running(Box<DaemonStatus>),
}

/// A snapshot of everything the screens show, read on a worker thread.
#[derive(Clone)]
pub struct Data {
    pub volumes: Vec<Volume>,
    pub managed: Vec<ManagedStatus>,
    pub totals: Totals,
    pub history: Vec<HistoryEntry>,
    pub last_scan: Option<Arc<ScanReport>>,
    pub daemon: Daemon,
    /// `daemon.paused` as stored when the daemon is not running.
    pub paused_setting: String,
    pub config: Config,
    pub layout: Layout,
    pub home: PathBuf,
    pub fuse: bool,
    pub service: &'static str,
    pub rule_warnings: usize,
    /// The end of the daemon's log file, when it writes one (started without a service
    /// manager). Under systemd or launchd, logs go to the system journal instead.
    pub log_tail: Vec<String>,
    /// Tool settings the rules offer, with their state.
    pub tunings: Vec<Tuning>,
}

impl Data {
    pub fn paused(&self) -> bool {
        match &self.daemon {
            Daemon::Running(status) => status.paused,
            Daemon::NotRunning => !self.paused_setting.is_empty(),
        }
    }

    /// A path for people: the home directory is shown as `~`.
    pub fn show(&self, path: &Path) -> String {
        match path.strip_prefix(&self.home) {
            Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => path.display().to_string(),
        }
    }

    pub fn saved(&self) -> u64 {
        self.totals.saved_compression + self.totals.saved_dedup
    }
}

fn service_state() -> &'static str {
    use slimmy_platform::service::ServiceState;
    match slimmy_platform::service::state() {
        ServiceState::Running => "running",
        ServiceState::Installed => "installed",
        ServiceState::NotInstalled => "not-installed",
        _ => "unavailable",
    }
}

pub fn socket(layout: &Layout) -> PathBuf {
    layout.runtime_dir.join("daemon.sock")
}

pub fn daemon_status(layout: &Layout) -> Daemon {
    match Client::connect(&socket(layout), "desktop").and_then(|mut c| c.ask(&Request::Status)) {
        Ok(Response::Status(status)) => Daemon::Running(status),
        _ => Daemon::NotRunning,
    }
}

/// The last `lines` lines of a text file, reading at most its last 64 KiB.
fn log_tail(path: &Path, lines: usize) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else { return Vec::new() };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = len.saturating_sub(64 * 1024);
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file.read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut all: Vec<&str> = text.lines().collect();
    if start > 0 && !all.is_empty() {
        all.remove(0); // Probably cut in the middle.
    }
    all.iter().rev().take(lines).rev().map(|l| l.to_string()).collect()
}

pub fn load() -> Result<Data> {
    let engine = Engine::open(Layout::user())?;
    let daemon = daemon_status(&engine.layout);
    Ok(Data {
        volumes: engine.volumes(),
        managed: engine.managed(),
        totals: engine.totals()?,
        history: engine.history(500, 0)?,
        last_scan: engine.last_scan().map(Arc::new),
        daemon,
        paused_setting: engine.setting("daemon.paused").unwrap_or_default(),
        config: engine.config.clone(),
        home: engine.env.home.clone(),
        fuse: slimmy_platform::volumes::fuse_available(),
        service: service_state(),
        rule_warnings: engine.rule_warnings.len(),
        log_tail: log_tail(&engine.layout.log_dir().join("daemon.log"), 60),
        tunings: engine.tunings(),
        layout: engine.layout.clone(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobKind {
    Scan,
    Plan,
    Optimize,
    Restore(PathBuf),
    RestoreAll,
    Repair,
    Verify,
    Docker,
    DockerCleanup,
    DockerCachePrune,
}

impl JobKind {
    pub fn key(&self) -> &'static str {
        match self {
            JobKind::Scan => "scan",
            JobKind::Plan => "plan",
            JobKind::Optimize => "optimize",
            JobKind::Restore(_) | JobKind::RestoreAll => "restore",
            JobKind::Repair => "repair",
            JobKind::Verify => "verify",
            JobKind::Docker => "docker",
            JobKind::DockerCleanup => "docker-cleanup",
            JobKind::DockerCachePrune => "docker-cache-prune",
        }
    }

    /// Whether it can be paused and cancelled from the interface.
    pub fn interruptible(&self) -> bool {
        matches!(self, JobKind::Scan | JobKind::Optimize | JobKind::Restore(_) | JobKind::RestoreAll | JobKind::Verify)
    }
}

pub struct Job {
    pub kind: JobKind,
    pub progress: Option<Progress>,
    pub cancel: CancelToken,
    pub started: Instant,
}

/// How a job ended.
pub enum Finished {
    Scan(Box<ScanReport>, Box<Plan>),
    Plan(Box<Plan>),
    Optimize(Box<ApplyReport>),
    Restore(Vec<(PathBuf, std::result::Result<u64, String>)>),
    Repair(Vec<(PathBuf, std::result::Result<&'static str, String>)>),
    Verify(Vec<(PathBuf, std::result::Result<Vec<String>, String>)>),
    Docker(Box<DockerReport>),
    DockerCleanup { removed: usize, refused: usize, freed: u64 },
    DockerCachePrune { freed: u64 },
    Cancelled,
    Failed(Error),
}

pub struct Last {
    pub kind: JobKind,
    pub finished: Finished,
    pub duration: Duration,
}

enum Msg {
    Progress(Progress),
    Finished(Finished),
}

struct Sink(UnboundedSender<Msg>);

impl ProgressSink for Sink {
    fn update(&self, progress: &Progress) {
        let _ = self.0.unbounded_send(Msg::Progress(progress.clone()));
    }
}

/// Room for copying the folders of a plan, on their volumes.
#[derive(Debug, Clone, Copy)]
pub struct MigrationSpace {
    /// Whether every folder could be copied whole.
    pub copy_fits: bool,
    /// What the free space recommends.
    pub recommended: Migration,
    /// The free space copying the largest folder needs, and what its volume has.
    pub needs: u64,
    pub available: u64,
    /// The free space a space-saving move needs.
    pub in_place_needs: u64,
    /// The part of both that Slimmy keeps free on the volume whatever the mode.
    pub reserve: u64,
}

/// The choices of the last step of the first-run guide.
#[derive(Debug, Clone, Copy)]
pub struct Finish {
    pub automation: bool,
    pub compress: bool,
    pub dedup: bool,
    /// Look for a new version once a day.
    pub updates: bool,
}

/// What the onboarding and the review screen let the user choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowed {
    pub compression: bool,
    pub dedup: bool,
    pub cleanup: bool,
    pub docker: bool,
}

impl Default for Allowed {
    fn default() -> Self {
        Allowed { compression: true, dedup: true, cleanup: false, docker: false }
    }
}

/// The folder an action changes, when it changes one (Docker actions change the engine's own
/// storage, whose disk is not known here).
pub fn action_path(kind: &ActionKind) -> Option<&Path> {
    match kind {
        ActionKind::CompressNative { path, .. }
        | ActionKind::AdoptIntoStore { path }
        | ActionKind::CleanDirectory { path }
        | ActionKind::PruneCache { path }
        | ActionKind::FixAccess { path } => Some(path),
        ActionKind::DedupFiles { paths, .. } => paths.first().map(PathBuf::as_path),
        ActionKind::DockerRemove { .. } | ActionKind::DockerBuildCachePrune { .. } => None,
    }
}

/// What some space given back means for one disk.
#[derive(Debug, Clone, PartialEq)]
pub struct DiskEffect {
    pub mount_point: PathBuf,
    pub total: u64,
    /// Space in use before and after.
    pub before: u64,
    pub after: u64,
    /// Whether the space comes from an estimate (to give back) or a measure (given back).
    pub estimated: bool,
}

/// Group the space each folder gives back by disk, largest first. `measured`: the space is
/// already given back, so the volumes as read now show the state after.
pub fn disk_effects<'a>(volumes: &[Volume], items: impl IntoIterator<Item = (&'a Path, u64)>, measured: bool) -> Vec<DiskEffect> {
    // A folder Slimmy serves from a store is a mount of its own: its disk is the one below.
    let disks: Vec<Volume> = volumes.iter().filter(|v| !v.fs_type.starts_with("fuse")).cloned().collect();
    let mut by_volume: Vec<(&Volume, u64)> = Vec::new();
    for (path, bytes) in items {
        let Some(volume) = slimmy_platform::volumes::volume_for(&disks, path) else { continue };
        match by_volume.iter_mut().find(|(v, _)| v.mount_point == volume.mount_point) {
            Some((_, sum)) => *sum += bytes,
            None => by_volume.push((volume, bytes)),
        }
    }
    by_volume.retain(|(v, bytes)| *bytes > 0 && v.total > 0);
    by_volume.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    by_volume
        .into_iter()
        .map(|(v, bytes)| {
            let now = v.total.saturating_sub(v.available);
            let (before, after) = if measured { ((now + bytes).min(v.total), now) } else { (now, now.saturating_sub(bytes)) };
            DiskEffect { mount_point: v.mount_point.clone(), total: v.total, before, after, estimated: !measured }
        })
        .collect()
}

/// Add what Docker could give back to `plan`, unticked, when Docker is turned on and a local
/// engine answers. Read-only here; every resource is checked again just before removal.
fn add_docker(engine: &slimmy_engine::Engine, plan: &mut Plan) {
    if !engine.config.docker.enabled {
        return;
    }
    let all = slimmy_docker::contexts();
    let Some(context) = all.iter().find(|c| c.current).or(all.first()) else { return };
    // No engine running, a remote context not allowed: the plan simply holds no Docker part.
    let Ok(report) = slimmy_docker::analyze(context, &engine.config.docker) else { return };
    let cleanup = slimmy_docker::plan_cleanup(&report, &engine.config.docker, slimmy_docker::CleanupOptions::from_config(&engine.config.docker));
    let first = plan.actions.iter().map(|a| a.id).max().unwrap_or(0) + 1;
    plan.actions.extend(cleanup.actions(first));
}

/// What a change of the action `kind` to `on` implies for the others in `plan`.
fn follow_choice(plan: &mut Plan, kind: &ActionKind, on: bool) {
    let Some(path) = action_path(kind).map(Path::to_path_buf) else { return };
    for other in &mut plan.actions {
        let Some(other_path) = action_path(&other.kind) else { continue };
        let excluded = match (kind, &other.kind) {
            // Deleting P: nothing else on P or inside it.
            (
                ActionKind::CleanDirectory { .. },
                ActionKind::AdoptIntoStore { .. } | ActionKind::CompressNative { .. } | ActionKind::PruneCache { .. },
            ) => on && other_path.starts_with(&path),
            (ActionKind::CleanDirectory { .. }, ActionKind::CleanDirectory { .. }) => on && other_path != path && other_path.starts_with(&path),
            // Compressing P: P itself is not deleted (its parts may still be cleaned first).
            (ActionKind::AdoptIntoStore { .. } | ActionKind::CompressNative { .. }, ActionKind::CleanDirectory { .. }) => on && other_path == path,
            _ => false,
        };
        if excluded {
            other.selected = false;
        }
        let needs_fix =
            !matches!(kind, ActionKind::FixAccess { .. }) && matches!(other.kind, ActionKind::FixAccess { .. }) && path.starts_with(other_path);
        if on && needs_fix {
            other.selected = true;
        }
        let needed_fix =
            matches!(kind, ActionKind::FixAccess { .. }) && !matches!(other.kind, ActionKind::FixAccess { .. }) && other_path.starts_with(&path);
        if !on && needed_fix {
            other.selected = false;
        }
    }
}

pub fn category(kind: &ActionKind) -> &'static str {
    match kind {
        ActionKind::CompressNative { .. } | ActionKind::AdoptIntoStore { .. } => "compression",
        ActionKind::DedupFiles { .. } => "dedup",
        ActionKind::CleanDirectory { .. } | ActionKind::PruneCache { .. } => "cleanup",
        ActionKind::FixAccess { .. } => "access",
        ActionKind::DockerRemove { .. } | ActionKind::DockerBuildCachePrune { .. } => "docker",
    }
}

pub struct DockerView {
    pub report: Option<Box<DockerReport>>,
    pub error: Option<SharedString>,
    pub options: CleanupOptions,
    pub preview: Option<CleanupPlan>,
}

/// New versions: the last check, and an update being installed.
pub struct UpdateView {
    pub installation: slimmy_update::Installation,
    pub check: Option<slimmy_update::Check>,
    pub checking: bool,
    pub installing: bool,
    /// The version installed during this session: the application must be restarted.
    pub installed: Option<String>,
    pub error: Option<SharedString>,
    /// When an automatic check was last attempted, successful or not.
    attempted: Option<Instant>,
    /// The version a notification was already shown for.
    notified: Option<String>,
    /// The version whose bar the user put off with "Later", for this session.
    pub dismissed: Option<String>,
}

pub struct AppState {
    pub data: Option<Data>,
    pub load_error: Option<Error>,
    pub job: Option<Job>,
    pub last: Option<Last>,
    /// The plan under review, with the user's selection.
    pub plan: Option<Plan>,
    /// Which actions the planner itself selected, to restore them when a category is re-enabled.
    pub planner_selected: Vec<u32>,
    pub allowed: Allowed,
    /// The user confirmed, for this plan, that the listed deletions cannot be undone.
    /// The last action ticked or unticked by itself: a shift-click selects from it.
    pub plan_anchor: Option<u32>,
    /// How folders move into their stores, when the user chose; otherwise what the free
    /// space recommends.
    pub migration_choice: Option<Migration>,
    /// The window was closed while a job ran: quit once it is over.
    pub quit_when_idle: bool,
    /// The folder each action of the running or last optimization works on, to tell on which
    /// disk its measured saving landed.
    pub applied_paths: HashMap<u32, PathBuf>,
    pub docker: DockerView,
    pub screen: Screen,
    /// A short message from the last quick action (pause, settings change...).
    pub flash: Option<(SharedString, bool)>,
    pub refreshing: bool,
    pub update: UpdateView,
}

impl AppState {
    pub fn new(cx: &mut Context<Self>) -> AppState {
        let state = AppState {
            data: None,
            load_error: None,
            job: None,
            last: None,
            plan: None,
            planner_selected: Vec::new(),
            allowed: Allowed::default(),
            plan_anchor: None,
            migration_choice: None,
            quit_when_idle: false,
            applied_paths: HashMap::new(),
            docker: DockerView { report: None, error: None, options: CleanupOptions::from_config(&Config::default().docker), preview: None },
            screen: Screen::Dashboard,
            flash: None,
            refreshing: false,
            update: UpdateView {
                installation: slimmy_update::Installation::detect(),
                check: slimmy_update::last(),
                checking: false,
                installing: false,
                installed: None,
                error: None,
                attempted: None,
                notified: None,
                dismissed: None,
            },
        };
        // Without the daemon, which does it when it starts, nobody finishes or undoes an
        // operation that was interrupted (Slimmy closed, the computer stopped), nor serves the
        // managed folders after a restart: the application does it. Serving is quick and
        // quiet; finishing an interrupted operation can take a while and is shown as a repair.
        cx.spawn(async move |this, cx| {
            let interrupted = cx
                .background_executor()
                .spawn(async {
                    let layout = Layout::user();
                    if matches!(daemon_status(&layout), Daemon::Running(_)) {
                        return false;
                    }
                    let Ok(engine) = Engine::open(layout) else { return false };
                    let uid = slimmy_platform::current_uid();
                    let interrupted = slimmy_engine::managed::containers(&engine.layout, &engine.volumes(), uid)
                        .iter()
                        .any(|c| slimmy_engine::managed::Journal::load(c).is_some());
                    if !interrupted && let Ok(_lock) = engine.job_lock("slimmy desktop: mount") {
                        engine.mount_all();
                    }
                    interrupted
                })
                .await;
            if interrupted {
                let _ = this.update(cx, |s, cx| s.repair(cx));
            }
        })
        .detach();
        // Keep the snapshot fresh: often enough for the daemon's state to look live, rarely
        // enough to cost nothing measurable.
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |state, cx| state.refresh(cx)).is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(5)).await;
            }
        })
        .detach();
        state
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Re-read the snapshot on a worker thread, unless a job is changing it right now.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.refreshing || self.busy() {
            return;
        }
        self.refreshing = true;
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(load());
        });
        cx.spawn(async move |this, cx| {
            let loaded = rx.await.unwrap_or(Err(Error::Cancelled));
            let _ = this.update(cx, |state, cx| {
                state.refreshing = false;
                match loaded {
                    Ok(data) => {
                        let first = state.data.is_none();
                        if first {
                            state.docker.options = CleanupOptions::from_config(&data.config.docker);
                        }
                        // The plan of the last scan is ready when the window opens: there is
                        // nothing to ask for before reviewing it.
                        let plan_now = first && data.config.general.onboarded && data.last_scan.is_some() && state.plan.is_none();
                        state.data = Some(data);
                        state.load_error = None;
                        state.maybe_check_updates(cx);
                        if plan_now {
                            state.plan_from_last_scan(cx);
                        }
                    }
                    Err(e) => state.load_error = Some(e),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Run `work` on its own thread with a fresh engine. One job at a time.
    fn run(
        &mut self,
        kind: JobKind,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Engine, &dyn ProgressSink, &CancelToken) -> Finished + Send + 'static,
    ) {
        if self.busy() {
            return;
        }
        let cancel = CancelToken::new();
        let (tx, mut rx) = unbounded::<Msg>();
        let token = cancel.clone();
        std::thread::Builder::new()
            .name(format!("slimmy-{}", kind.key()))
            .spawn(move || {
                let sink = Sink(tx.clone());
                let finished = match Engine::open(Layout::user()) {
                    Ok(engine) => work(&engine, &sink, &token),
                    Err(e) => Finished::Failed(e),
                };
                let _ = tx.unbounded_send(Msg::Finished(finished));
            })
            .ok();
        self.job = Some(Job { kind, progress: None, cancel, started: Instant::now() });
        self.flash = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            while let Some(msg) = rx.next().await {
                let done = matches!(msg, Msg::Finished(_));
                if this.update(cx, |state, cx| state.receive(msg, cx)).is_err() || done {
                    break;
                }
            }
        })
        .detach();
    }

    fn receive(&mut self, msg: Msg, cx: &mut Context<Self>) {
        match msg {
            Msg::Progress(progress) => {
                if let Some(job) = &mut self.job {
                    job.progress = Some(progress);
                }
            }
            Msg::Finished(finished) => {
                let Some(job) = self.job.take() else { return };
                match &finished {
                    Finished::Scan(_, plan) | Finished::Plan(plan) => self.set_plan((**plan).clone()),
                    Finished::Optimize(_) => {
                        self.plan = None;
                    }
                    Finished::Docker(report) => {
                        self.docker.report = Some(report.clone());
                        self.docker.error = None;
                        self.update_docker_preview();
                    }
                    Finished::DockerCleanup { .. } | Finished::DockerCachePrune { .. } => {
                        self.docker.preview = None;
                    }
                    Finished::Failed(e) if job.kind == JobKind::Docker => self.docker.error = Some(crate::app::error_text(e, cx)),
                    _ => {}
                }
                let follow_docker = matches!(finished, Finished::DockerCleanup { .. } | Finished::DockerCachePrune { .. });
                crate::notify::finished(&job.kind, &finished, self.data.as_ref().map(|d| &d.config), cx);
                self.last = Some(Last { kind: job.kind, finished, duration: job.started.elapsed() });
                self.refresh(cx);
                if follow_docker {
                    self.docker_scan(cx);
                }
                if self.quit_when_idle && cx.windows().is_empty() {
                    cx.quit();
                }
            }
        }
        cx.notify();
    }

    pub fn set_plan(&mut self, plan: Plan) {
        self.planner_selected = plan.actions.iter().filter(|a| a.selected).map(|a| a.id).collect();
        self.plan = Some(plan);
        self.plan_anchor = None;
        self.apply_allowed();
    }

    /// Select what the planner proposed within the allowed categories. Deletions are never
    /// selected by default: the user picks them one by one.
    pub fn apply_allowed(&mut self) {
        let allowed = self.allowed;
        let planner = self.planner_selected.clone();
        if let Some(plan) = &mut self.plan {
            for action in &mut plan.actions {
                let on = match category(&action.kind) {
                    "compression" => allowed.compression,
                    "dedup" => allowed.dedup,
                    // Deletions, Docker removals and the administrator's password: never on the
                    // user's behalf.
                    _ => false,
                };
                action.selected = on && planner.contains(&action.id);
            }
        }
    }

    /// Tick or untick the actions `ids`. A category the user did not allow stays out of the
    /// plan, one action at a time too. Choices that exclude each other follow: deleting a
    /// directory unticks compressing it (and cleaning parts of it), compressing it unticks
    /// deleting it; what needs the files given back first ticks that fix, and unticking the
    /// fix unticks what needed it.
    pub fn set_actions(&mut self, ids: &[u32], on: bool, cx: &mut Context<Self>) {
        let allowed = self.allowed;
        let Some(plan) = &mut self.plan else { return };
        let mut changed: Vec<(ActionKind, bool)> = Vec::new();
        for action in plan.actions.iter_mut().filter(|a| ids.contains(&a.id)) {
            let permitted = match category(&action.kind) {
                "compression" => allowed.compression,
                "dedup" => allowed.dedup,
                "cleanup" => allowed.cleanup,
                "docker" => allowed.docker,
                _ => true,
            };
            if (on && !permitted) || action.selected == on {
                continue;
            }
            action.selected = on;
            changed.push((action.kind.clone(), on));
        }
        for (kind, on) in changed {
            follow_choice(plan, &kind, on);
        }
        cx.notify();
    }

    /// "Optimize now" on one project: the plan keeps only what saves space under `root` without
    /// deleting anything, ticked, and opens on the dashboard for the one confirmation. Deletions
    /// under it stay offered, unticked. With no plan yet, one is built from the last scan first.
    pub fn review_project(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let allowed = self.allowed;
        self.screen = Screen::Dashboard;
        let Some(plan) = &mut self.plan else {
            self.plan_from_last_scan(cx);
            return;
        };
        // What needs the administrator's password first stays for the person to tick.
        let fixes: Vec<PathBuf> =
            plan.actions.iter().filter_map(|a| if let ActionKind::FixAccess { path } = &a.kind { Some(path.clone()) } else { None }).collect();
        for action in &mut plan.actions {
            let path = action_path(&action.kind);
            let inside = path.is_some_and(|p| p.starts_with(&root) && !fixes.iter().any(|f| p.starts_with(f)));
            let permitted = match category(&action.kind) {
                "compression" => allowed.compression,
                "dedup" => allowed.dedup,
                _ => false,
            };
            action.selected = inside && permitted;
        }
        cx.notify();
    }

    /// A click on the action `id`, in a list showing `order`: it flips that action, or with
    /// shift held, gives every action from the previous click to this one the new state.
    pub fn click_action(&mut self, id: u32, shift: bool, order: &[u32], cx: &mut Context<Self>) {
        let Some(on) = self.plan.as_ref().and_then(|p| p.actions.iter().find(|a| a.id == id)).map(|a| !a.selected) else { return };
        let range = match (shift, self.plan_anchor.and_then(|anchor| order.iter().position(|&i| i == anchor)), order.iter().position(|&i| i == id)) {
            (true, Some(from), Some(to)) => order[from.min(to)..=from.max(to)].to_vec(),
            _ => vec![id],
        };
        self.plan_anchor = Some(id);
        self.set_actions(&range, on, cx);
    }

    /// What the free space allows for the folders the plan would move into stores, or `None`
    /// when it moves none. Folders are moved one after the other and each frees its space
    /// before the next, so the largest one decides.
    pub fn migration_space(&self) -> Option<MigrationSpace> {
        let data = self.data.as_ref()?;
        let plan = self.plan.as_ref()?;
        let scan = data.last_scan.as_deref();
        let mut out: Option<MigrationSpace> = None;
        for action in plan.selected() {
            let ActionKind::AdoptIntoStore { path } = &action.kind else { continue };
            let Some(volume) = slimmy_platform::volumes::volume_for(&data.volumes, path) else { continue };
            let size = scan.and_then(|s| s.targets().find(|t| &t.path == path)).map_or(action.estimated_savings, |t| t.size.logical);
            let store = size.saturating_sub(action.estimated_savings);
            let (fits, recommended) = slimmy_engine::choose_migration(store, volume.total, volume.available);
            let needs = slimmy_engine::copy_needs(store, volume.total);
            let space = out.get_or_insert(MigrationSpace {
                copy_fits: true,
                recommended: Migration::InPlace,
                needs: 0,
                available: volume.available,
                in_place_needs: 0,
                reserve: 0,
            });
            let reserve = slimmy_engine::migration_reserve(volume.total);
            space.reserve = space.reserve.max(reserve);
            space.in_place_needs = space.in_place_needs.max(slimmy_engine::in_place_needs(volume.total) - reserve);
            space.copy_fits &= fits;
            if recommended == Migration::InPlace {
                space.recommended = Migration::InPlace;
            }
            if needs - reserve > space.needs {
                space.needs = needs - reserve;
                space.available = volume.available;
            }
        }
        out
    }

    /// The way folders will move: the user's choice when the space allows it.
    pub fn migration(&self) -> Option<Migration> {
        let space = self.migration_space()?;
        Some(match self.migration_choice {
            Some(Migration::Copy) if space.copy_fits => Migration::Copy,
            Some(Migration::InPlace) => Migration::InPlace,
            _ if !space.copy_fits => Migration::InPlace,
            _ => space.recommended,
        })
    }

    /// The deletions selected: how many, and what they should give back.
    pub fn selected_deletions(&self) -> (usize, u64) {
        self.plan.as_ref().map_or((0, 0), |p| {
            let deletions = p.selected().filter(|a| a.reversibility == slimmy_core::plan::Reversibility::Irreversible);
            deletions.fold((0, 0), |(n, size), a| (n + 1, size + a.estimated_savings))
        })
    }

    pub fn scan(&mut self, mode: ScanMode, roots: Vec<PathBuf>, cx: &mut Context<Self>) {
        let include_cleanup = true;
        self.run(JobKind::Scan, cx, move |engine, sink, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: scan") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            match engine.scan(mode, roots, sink, cancel) {
                Ok(report) => {
                    let mut plan = engine.plan(&report, &PlanOptions { include_cleanup, ..PlanOptions::default() });
                    add_docker(engine, &mut plan);
                    Finished::Scan(Box::new(report), Box::new(plan))
                }
                Err(Error::Cancelled) => Finished::Cancelled,
                Err(e) => Finished::Failed(e),
            }
        });
    }

    /// A plan from the last scan, for review.
    pub fn plan_from_last_scan(&mut self, cx: &mut Context<Self>) {
        self.run(JobKind::Plan, cx, move |engine, _, _| match engine.last_scan() {
            Some(report) => {
                let mut plan = engine.plan(&report, &PlanOptions { include_cleanup: true, ..PlanOptions::default() });
                add_docker(engine, &mut plan);
                Finished::Plan(Box::new(plan))
            }
            None => Finished::Failed(Error::NotFound("no scan yet".into())),
        });
    }

    /// Give a directory's content back to the user (the system asks for the administrator's
    /// password when another user owns part of it), from the activity log. It goes through the
    /// engine like any planned action: checked again, locked, recorded.
    pub fn fix_access(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let action = slimmy_core::plan::Action {
            id: 1,
            kind: ActionKind::FixAccess { path },
            reason: "unmovable".into(),
            ecosystem: None,
            estimated_savings: 0,
            risk: slimmy_core::plan::Risk::Low,
            reversibility: slimmy_core::plan::Reversibility::Reversible,
            selected: true,
        };
        let plan = Plan { id: "fix-access".into(), created_at: slimmy_platform::now(), actions: vec![action], skipped: Vec::new(), migration: None };
        self.run(JobKind::Optimize, cx, move |engine, sink, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: fix access") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            Finished::Optimize(Box::new(engine.apply(&plan, None, None, sink, cancel)))
        });
    }

    pub fn optimize(&mut self, cx: &mut Context<Self>) {
        let Some(mut plan) = self.plan.clone() else { return };
        plan.migration = self.migration().map(|m| m.id().to_string());
        if plan.selected().count() == 0 {
            return;
        }
        self.applied_paths = plan.selected().filter_map(|a| action_path(&a.kind).map(|p| (a.id, p.to_path_buf()))).collect();
        self.run(JobKind::Optimize, cx, move |engine, sink, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: optimize") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let report = engine.last_scan();
            let docker = slimmy_docker::Executor::new(engine.config.docker.clone());
            let applied = engine.apply(&plan, report.as_ref(), Some(&docker), sink, cancel);
            Finished::Optimize(Box::new(applied))
        });
    }

    pub fn restore(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let target = path.clone();
        self.run(JobKind::Restore(path), cx, move |engine, sink, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: restore") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            match engine.restore(&target, false, sink, cancel) {
                Ok(report) => Finished::Restore(vec![(target, Ok(report.physical_before))]),
                Err(Error::Cancelled) => Finished::Cancelled,
                Err(e) => Finished::Restore(vec![(target, Err(e.to_string()))]),
            }
        });
    }

    pub fn restore_all(&mut self, cx: &mut Context<Self>) {
        self.run(JobKind::RestoreAll, cx, move |engine, sink, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: restore") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let results = engine.restore_all(false, sink, cancel);
            Finished::Restore(results.into_iter().map(|(p, r)| (p, r.map(|m| m.physical_before).map_err(|e| e.to_string()))).collect())
        });
    }

    pub fn repair(&mut self, cx: &mut Context<Self>) {
        self.run(JobKind::Repair, cx, move |engine, _, _| {
            let _lock = match engine.job_lock("slimmy desktop: repair") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let mut out: Vec<(PathBuf, std::result::Result<&'static str, String>)> =
                engine.recover().into_iter().map(|(p, r)| (p, r.map(|r| r.outcome).map_err(|e| e.to_string()))).collect();
            for (path, mounted) in engine.mount_all() {
                out.push((path, mounted.map(|_| "mounted").map_err(|e| e.to_string())));
            }
            Finished::Repair(out)
        });
    }

    pub fn verify(&mut self, cx: &mut Context<Self>) {
        self.run(JobKind::Verify, cx, move |engine, _, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: verify") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let mut out = Vec::new();
            for managed in engine.managed_brief() {
                if cancel.is_cancelled() {
                    return Finished::Cancelled;
                }
                let path = managed.origin.path.clone();
                let result = engine.verify(&path, cancel).map(|r| r.damaged_files).map_err(|e| e.to_string());
                out.push((path, result));
            }
            Finished::Verify(out)
        });
    }

    pub fn cancel_job(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = &self.job {
            job.cancel.cancel();
        }
        cx.notify();
    }

    pub fn toggle_job_pause(&mut self, cx: &mut Context<Self>) {
        if let Some(job) = &self.job {
            if job.cancel.is_paused() { job.cancel.resume() } else { job.cancel.pause() }
        }
        cx.notify();
    }

    // -- Docker --------------------------------------------------------------------------------

    pub fn docker_scan(&mut self, cx: &mut Context<Self>) {
        self.run(JobKind::Docker, cx, move |engine, _, _| {
            if !engine.config.docker.enabled {
                return Finished::Failed(Error::Refused("docker-disabled".into()));
            }
            let all = slimmy_docker::contexts();
            let Some(context) = all.iter().find(|c| c.current).or(all.first()).cloned() else {
                return Finished::Failed(Error::NotFound("docker".into()));
            };
            match slimmy_docker::analyze(&context, &engine.config.docker) {
                Ok(report) => Finished::Docker(Box::new(report)),
                Err(e) => Finished::Failed(e),
            }
        });
    }

    pub fn update_docker_preview(&mut self) {
        let Some(data) = &self.data else { return };
        self.docker.preview =
            self.docker.report.as_deref().map(|report| slimmy_docker::plan_cleanup(report, &data.config.docker, self.docker.options));
    }

    pub fn docker_cleanup(&mut self, cx: &mut Context<Self>) {
        let Some(preview) = self.docker.preview.clone() else { return };
        if preview.is_empty() {
            return;
        }
        self.run(JobKind::DockerCleanup, cx, move |engine, _, cancel| {
            let _lock = match engine.job_lock("slimmy desktop: docker cleanup") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let executor = slimmy_docker::Executor::new(engine.config.docker.clone());
            let (mut removed, mut refused, mut freed) = (0, 0, 0);
            if !preview.remove.is_empty() {
                match executor.remove(&preview.context, &preview.remove, cancel) {
                    Ok((outcomes, before, after)) => {
                        removed = outcomes.iter().filter(|o| o.status == "removed").count();
                        refused = outcomes.iter().filter(|o| o.status != "removed" && o.status != "gone").count();
                        freed += before.saturating_sub(after);
                    }
                    Err(e) => return Finished::Failed(e),
                }
            }
            if let Some(cache) = &preview.build_cache {
                if cancel.is_cancelled() {
                    return Finished::Cancelled;
                }
                match executor.prune_build_cache(&preview.context, None, cache.keep_bytes, cache.older_than_hours) {
                    Ok((before, after)) => freed += before.saturating_sub(after),
                    Err(e) => return Finished::Failed(e),
                }
            }
            Finished::DockerCleanup { removed, refused, freed }
        });
    }

    pub fn docker_cache_prune(&mut self, cx: &mut Context<Self>) {
        let Some(report) = self.docker.report.clone() else { return };
        self.run(JobKind::DockerCachePrune, cx, move |engine, _, _| {
            let _lock = match engine.job_lock("slimmy desktop: build cache") {
                Ok(lock) => lock,
                Err(e) => return Finished::Failed(e),
            };
            let executor = slimmy_docker::Executor::new(engine.config.docker.clone());
            let keep = Some(engine.config.docker.build_cache_budget_bytes).filter(|b| *b > 0);
            let older = Some(engine.config.docker.build_cache_min_age_hours).filter(|h| *h > 0);
            match executor.prune_build_cache(&report.context.name, None, keep, older) {
                Ok((before, after)) => Finished::DockerCachePrune { freed: before.saturating_sub(after) },
                Err(e) => Finished::Failed(e),
            }
        });
    }

    // -- Quick actions -------------------------------------------------------------------------

    fn quick(&mut self, cx: &mut Context<Self>, work: impl FnOnce(&Engine) -> Result<SharedString> + Send + 'static) {
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(Engine::open(Layout::user()).and_then(|engine| work(&engine)));
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or(Err(Error::Cancelled));
            let _ = this.update(cx, |state, cx| {
                state.flash = Some(match result {
                    Ok(message) => (message, true),
                    Err(e) => (e.to_string().into(), false),
                });
                state.refresh(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Set a tool setting (`rust.dev-line-tables-only`) in its configuration file.
    pub fn apply_tuning(&mut self, id: String, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-tune-applied");
        self.quick(cx, move |engine| engine.apply_tuning(&id).map(|_| message));
    }

    /// Put back what the setting held before Slimmy set it.
    pub fn undo_tuning(&mut self, id: String, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-tune-undone");
        self.quick(cx, move |engine| engine.undo_tuning(&id).map(|_| message));
    }

    pub fn pause_automation(&mut self, minutes: Option<u64>, cx: &mut Context<Self>) {
        let message = match minutes {
            Some(m) => crate::state::f(cx, "desk-paused-for", &[("minutes", m.into())]),
            None => crate::state::t(cx, "daemon-paused"),
        };
        self.quick(cx, move |engine| {
            let until = minutes.map(|m| slimmy_platform::now() + m as i64 * 60);
            match Client::connect(&socket(&engine.layout), "desktop") {
                Ok(mut client) => {
                    client.ask(&Request::Pause { minutes })?;
                }
                Err(_) => engine.set_setting("daemon.paused", &until.map_or("forever".to_string(), |t| t.to_string()))?,
            }
            Ok(message)
        });
    }

    pub fn resume_automation(&mut self, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "daemon-resumed");
        self.quick(cx, move |engine| {
            match Client::connect(&socket(&engine.layout), "desktop") {
                Ok(mut client) => {
                    client.ask(&Request::Resume)?;
                }
                Err(_) => engine.set_setting("daemon.paused", "")?,
            }
            Ok(message)
        });
    }

    /// Change the configuration through `Config::set` (validated), save it and tell the daemon.
    /// The automatic check, when it is turned on and a day has passed. A failed check is not
    /// retried for an hour.
    fn maybe_check_updates(&mut self, cx: &mut Context<Self>) {
        let Some(data) = &self.data else { return };
        if !data.config.updates.check_automatically || self.update.checking || self.update.installed.is_some() {
            return;
        }
        if self.update.attempted.is_some_and(|at| at.elapsed() < Duration::from_secs(3600)) {
            return;
        }
        if slimmy_update::due(self.update.check.as_ref(), slimmy_update::now()) {
            self.check_updates(false, cx);
        }
    }

    /// The newer release found by the last check, until it is installed.
    pub fn available_update(&self) -> Option<&slimmy_update::Release> {
        if self.update.installed.is_some() {
            return None;
        }
        self.update.check.as_ref().filter(|c| c.update_available).and_then(|c| c.latest.as_ref())
    }

    /// Ask GitHub for the releases on a worker thread. `manual` checks show their errors.
    pub fn check_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.update.checking {
            return;
        }
        let channel = self.data.as_ref().map_or_else(|| "auto".to_string(), |d| d.config.updates.channel.clone());
        self.update.checking = true;
        self.update.attempted = Some(Instant::now());
        if manual {
            self.update.error = None;
        }
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let _ = tx.send(slimmy_update::check(&channel));
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or(Err(Error::Cancelled));
            let _ = this.update(cx, |state, cx| {
                state.update.checking = false;
                match result {
                    Ok(check) => {
                        let fresh = check.latest.as_ref().filter(|_| check.update_available).map(|r| r.version.clone());
                        if !manual
                            && let Some(version) = fresh
                            && state.update.notified.as_deref() != Some(version.as_str())
                        {
                            state.update.notified = Some(version.clone());
                            let body = f(cx, "desk-notice-update", &[("version", version.as_str().into())]);
                            cx.show_system_notification(gpui::SystemNotification {
                                tag: "slimmy-update".into(),
                                title: t(cx, "app-name"),
                                body,
                                actions: Vec::new(),
                            });
                        }
                        state.update.check = Some(check);
                        state.update.error = None;
                    }
                    Err(e) if manual => state.update.error = Some(crate::app::error_text(&e, cx)),
                    Err(_) => {}
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Install the newest release over an installation made by the install script, then
    /// restart a running daemon on it. The application itself keeps running the old version
    /// until it is restarted.
    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        let Some(release) = self.update.check.as_ref().and_then(|c| c.latest.clone()) else { return };
        if self.update.installing || !self.update.installation.updates_itself() {
            return;
        }
        self.update.installing = true;
        self.update.error = None;
        let installation = self.update.installation.clone();
        let daemon_was_running = matches!(self.data.as_ref().map(|d| &d.daemon), Some(Daemon::Running(_)));
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = slimmy_update::install(&installation, &release, &mut |_| {}).map(|()| {
                if daemon_was_running {
                    let _ = slimmy_update::restart_daemon(&installation);
                }
                release.version.clone()
            });
            let _ = tx.send(result);
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or(Err(Error::Cancelled));
            let _ = this.update(cx, |state, cx| {
                state.update.installing = false;
                match result {
                    Ok(version) => state.update.installed = Some(version),
                    Err(e) => state.update.error = Some(f(cx, "desk-update-failed", &[("reason", crate::app::error_text(&e, cx).as_str().into())])),
                }
                state.refresh(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_config(&mut self, changes: Vec<(&'static str, String)>, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-saved");
        // Apply locally right away so the interface answers immediately.
        if let Some(data) = &mut self.data {
            for (key, value) in &changes {
                let _ = data.config.set(key, value);
            }
            if changes.iter().any(|(k, _)| k.starts_with("docker.")) {
                self.docker.options = CleanupOptions::from_config(&data.config.docker);
            }
        }
        self.update_docker_preview();
        self.quick(cx, move |engine| {
            change_config(engine, |config| {
                for (key, value) in &changes {
                    config.set(key, value)?;
                }
                Ok(())
            })?;
            Ok(message)
        });
        cx.notify();
    }

    /// Change a list setting (paths or patterns): add or remove one entry.
    pub fn edit_list(&mut self, key: &'static str, value: String, add: bool, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-saved");
        if let Some(data) = &mut self.data {
            edit_config_list(&mut data.config, key, &value, add);
        }
        self.quick(cx, move |engine| {
            change_config(engine, |config| {
                edit_config_list(config, key, &value, add);
                Ok(())
            })?;
            Ok(message)
        });
        cx.notify();
    }

    /// The last step of the onboarding, saved at once: automation, its policies, the approved
    /// folders, and the fact that the onboarding was seen.
    pub fn finish_onboarding(&mut self, choices: Finish, approve: Vec<PathBuf>, cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-saved");
        let Finish { automation, compress, dedup, updates } = choices;
        let apply = move |config: &mut Config| -> Result<()> {
            config.set("general.onboarded", "true")?;
            config.set("updates.check_automatically", &updates.to_string())?;
            config.set("automation.enabled", &automation.to_string())?;
            config.set("automation.compress", &compress.to_string())?;
            config.set("automation.dedup", &dedup.to_string())?;
            for path in &approve {
                edit_config_list(config, "automation.approved_paths", &path.display().to_string(), true);
            }
            Ok(())
        };
        if let Some(data) = &mut self.data {
            let _ = apply(&mut data.config);
        }
        self.quick(cx, move |engine| {
            change_config(engine, apply)?;
            Ok(message)
        });
        cx.notify();
    }

    /// Remember that the onboarding was seen, without changing anything else.
    pub fn skip_onboarding(&mut self, cx: &mut Context<Self>) {
        self.set_config(vec![("general.onboarded", "true".into())], cx);
    }

    /// Start, install or remove the background service through the `slimmy` command, so that
    /// there is a single implementation of each.
    pub fn daemon_command(&mut self, args: &'static [&'static str], cx: &mut Context<Self>) {
        let message = crate::state::t(cx, "desk-done");
        self.quick(cx, move |_| {
            let program = crate::sibling("slimmy").ok_or_else(|| Error::NotFound("slimmy".into()))?;
            let output = std::process::Command::new(&program)
                .args(args)
                .args(["--yes", "--no-input"])
                .stdin(std::process::Stdio::null())
                .output()
                .map_err(|e| Error::io(program.display().to_string(), e))?;
            if output.status.success() {
                Ok(message)
            } else {
                let text = String::from_utf8_lossy(&output.stderr).trim().to_string();
                Err(Error::Invalid(text))
            }
        });
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        let i18n = i18n(cx);
        self.quick(cx, move |engine| {
            let removed = engine.clear_history()?;
            Ok(i18n.get("history-cleared", &[("count", removed.into())]).into())
        });
    }

    pub fn export_history(&mut self, cx: &mut Context<Self>) {
        let i18n = i18n(cx);
        self.quick(cx, move |engine| {
            let csv = engine.export_history(true)?;
            let dir = dirs_download(&engine.env.home);
            let path = dir.join(format!("slimmy-history-{}.csv", slimmy_platform::now()));
            std::fs::write(&path, csv).map_err(|e| Error::io(path.display().to_string(), e))?;
            Ok(i18n.get("uninstall-history-exported", &[("path", path.display().to_string().as_str().into())]).into())
        });
    }
}

/// Configuration changes from this process are made one at a time, each on the file as it is
/// now, so that two quick changes never overwrite each other.
static CONFIG_WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn change_config(engine: &Engine, change: impl FnOnce(&mut Config) -> Result<()>) -> Result<()> {
    let _guard = CONFIG_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let path = &engine.layout.config_file;
    let mut config = Config::load_from(path)?;
    change(&mut config)?;
    config.validate()?;
    config.save_to(path)?;
    if let Ok(mut client) = Client::connect(&socket(&engine.layout), "desktop") {
        let _ = client.ask(&Request::Reload);
    }
    Ok(())
}

fn dirs_download(home: &Path) -> PathBuf {
    let downloads = home.join("Downloads");
    if downloads.is_dir() { downloads } else { home.to_path_buf() }
}

fn edit_config_list(config: &mut Config, key: &str, value: &str, add: bool) {
    fn edit<T: PartialEq + Clone>(list: &mut Vec<T>, value: T, add: bool) {
        if add {
            if !list.contains(&value) {
                list.push(value);
            }
        } else {
            list.retain(|v| *v != value);
        }
    }
    match key {
        "automation.approved_paths" => edit(&mut config.automation.approved_paths, PathBuf::from(value), add),
        "scan.protected" => edit(&mut config.scan.protected, PathBuf::from(value), add),
        "scan.roots" => edit(&mut config.scan.roots, PathBuf::from(value), add),
        "scan.exclude" => edit(&mut config.scan.exclude, value.to_string(), add),
        "docker.protect_labels" => edit(&mut config.docker.protect_labels, value.to_string(), add),
        "docker.protect_images" => edit(&mut config.docker.protect_images, value.to_string(), add),
        "docker.protect_compose_projects" => edit(&mut config.docker.protect_compose_projects, value.to_string(), add),
        _ => {}
    }
}

impl gpui::EventEmitter<()> for AppState {}

/// Create the shared state entity.
pub fn create(cx: &mut gpui::App) -> gpui::Entity<AppState> {
    cx.new(AppState::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(mount: &str, total: u64, available: u64) -> Volume {
        Volume {
            mount_point: PathBuf::from(mount),
            device: "dev".into(),
            fs_type: "ext4".into(),
            total,
            available,
            read_only: false,
            removable: false,
            network: false,
            capabilities: Default::default(),
        }
    }

    #[test]
    fn disk_effects_group_by_disk_and_tell_before_from_after() {
        let volumes = [volume("/", 1000, 100), volume("/home", 500, 400)];
        let items = [(Path::new("/home/a/target"), 30), (Path::new("/srv/x"), 50), (Path::new("/home/b/node_modules"), 20), (Path::new("/opt/y"), 0)];
        let estimated = disk_effects(&volumes, items, false);
        // Largest first; each folder counted on the disk it lives on.
        assert_eq!(estimated.len(), 2);
        assert_eq!((estimated[0].mount_point.as_path(), estimated[0].before, estimated[0].after), (Path::new("/home"), 100, 50));
        assert_eq!((estimated[1].mount_point.as_path(), estimated[1].before, estimated[1].after), (Path::new("/"), 900, 850));
        assert!(estimated[0].estimated);
        // Measured: the volumes already show the state after.
        let measured = disk_effects(&volumes, [(Path::new("/srv/x"), 50)], true);
        assert_eq!((measured[0].before, measured[0].after, measured[0].estimated), (950, 900, false));
        // A folder already served from a store counts on the disk below it.
        let mut store = volume("/home/a/target", 500, 450);
        store.fs_type = "fuse.slimmy".into();
        let below = disk_effects(&[volumes[1].clone(), store], [(Path::new("/home/a/target"), 30)], true);
        assert_eq!(below[0].mount_point, Path::new("/home"));
        // Never more than the disk.
        let full = disk_effects(&[volume("/", 1000, 0)], [(Path::new("/x"), 5000)], true);
        assert_eq!((full[0].before, full[0].after), (1000, 1000));
    }
}
