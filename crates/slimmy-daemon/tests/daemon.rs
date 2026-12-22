#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! The daemon as its clients see it: a real socket, real requests, real FUSE mounts.

use slimmy_core::config::Config;
use slimmy_core::model::ScanMode;
use slimmy_core::progress::{CancelToken, NoProgress};
use slimmy_core::{Error, Result};
use slimmy_daemon::Daemon;
use slimmy_ecosystems::{Env, Os, Registry};
use slimmy_engine::{AdoptOptions, Engine, Layout, PlanOptions};
use slimmy_fuse::mount::{self, MountState};
use slimmy_ipc::{Client, DaemonStatus, Event, Request, Response};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

fn helper() -> PathBuf {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER
        .get_or_init(|| {
            let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap().to_path_buf();
            let exe = std::env::current_exe().unwrap();
            let profile_dir =
                exe.ancestors().find(|dir| dir.parent() == Some(target.as_path())).expect("test binary below the target directory").to_path_buf();
            let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
            cargo.args(["build", "--quiet", "-p", "slimmy-fuse", "--bin", "slimmy-fs"]);
            if profile_dir.file_name().is_some_and(|name| name == "release") {
                cargo.arg("--release");
            }
            assert!(cargo.status().expect("run cargo").success(), "could not build slimmy-fs");
            profile_dir.join("slimmy-fs")
        })
        .clone()
}

fn fuse_available() -> bool {
    let ok = Path::new("/dev/fuse").exists() && Command::new("fusermount3").arg("-V").output().is_ok_and(|o| o.status.success());
    if !ok {
        eprintln!("skipped: FUSE mounts are not available here");
    }
    ok
}

struct World {
    root: tempfile::TempDir,
    notices: Arc<Mutex<Vec<String>>>,
    /// What a test changes in the settings.
    tweak: fn(&mut Config),
}

struct Running {
    stop: Box<dyn Fn() + Send + Sync>,
    thread: Option<std::thread::JoinHandle<Result<()>>>,
}

impl Running {
    fn stop(mut self) -> Result<()> {
        (self.stop)();
        self.thread.take().unwrap().join().unwrap()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        (self.stop)();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Mount helpers outlive the program that started them, by design: a test that fails half-way
/// must still not leave its mounts behind.
impl Drop for World {
    fn drop(&mut self) {
        let root = self.root.path().to_string_lossy().into_owned();
        let Ok(mounts) = fs::read_to_string("/proc/mounts") else { return };
        let mut points: Vec<&str> = mounts.lines().filter_map(|line| line.split(' ').nth(1)).filter(|point| point.starts_with(&root)).collect();
        points.sort_by_key(|point| std::cmp::Reverse(point.len()));
        for point in points {
            let _ = Command::new("fusermount3").args(["-u", "-z", point]).status();
        }
        open_up(self.root.path());
    }
}

/// Placeholders are sealed (mode 000): a temporary directory holding one cannot be removed
/// when the test ends, and stays in the target directory forever. Open every closed directory
/// so that it can.
fn open_up(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(md) = fs::symlink_metadata(&dir) else { continue };
        if !md.is_dir() {
            continue;
        }
        if md.permissions().mode() & 0o700 != 0o700 {
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(md.permissions().mode() | 0o700));
        }
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        stack.extend(entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
    }
}

impl World {
    fn new() -> World {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        fs::create_dir_all(root.path().join("home/code")).unwrap();
        World { root, notices: Arc::default(), tweak: |_| {} }
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn socket(&self) -> PathBuf {
        self.root.path().join("run/slimmyd.sock")
    }

    fn config(&self) -> Config {
        let mut config = Config::default();
        config.automation.enabled = true;
        config.automation.approved_paths = vec![self.home().join("code")];
        // The machine running the tests may well be busy; that must not hold the cycle back.
        config.performance.pause_above_load_percent = 1_000_000;
        config.performance.pause_on_battery = false;
        config.performance.min_available_memory_mib = 0;
        // Nor may its free space: a nearly full disk would add a pressure notice to the ones counted.
        config.automation.disk_pressure_percent = 0;
        config.notifications.enabled = true;
        (self.tweak)(&mut config);
        config
    }

    fn engine(&self) -> Engine {
        let mut engine =
            Engine::with(Layout::under(&self.root.path().join("slimmy")), self.config(), Registry::builtin(), Env::new(self.home(), Os::Linux))
                .unwrap();
        engine.helper = Some(helper());
        engine
    }

    fn start(&self) -> Running {
        let (root, home, config) = (self.root.path().to_path_buf(), self.home(), self.config());
        let factory = Box::new(move || {
            let mut engine = Engine::with(Layout::under(&root.join("slimmy")), config.clone(), Registry::builtin(), Env::new(&home, Os::Linux))?;
            engine.helper = Some(helper());
            Ok(engine)
        });
        let notices = self.notices.clone();
        let daemon = Daemon::new(factory, &self.socket())
            .unwrap()
            .with(Box::new(move |_, _, body| notices.lock().unwrap().push(body.to_string())), Duration::from_millis(150));
        let stop = Box::new(daemon.stopper());
        let thread = std::thread::spawn(move || daemon.run());
        let started = Instant::now();
        while Client::connect(&self.socket(), "test").is_err() {
            assert!(started.elapsed() < Duration::from_secs(10), "the daemon did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        Running { stop, thread: Some(thread) }
    }

    fn client(&self) -> Client {
        Client::connect(&self.socket(), "test").unwrap()
    }

    fn project(&self, name: &str, mib: usize) -> PathBuf {
        let modules = self.home().join("code").join(name).join("node_modules");
        fs::create_dir_all(&modules).unwrap();
        fs::write(modules.parent().unwrap().join("package.json"), "{\"name\":\"demo\"}").unwrap();
        let mut seed = 0x0123_4567_89AB_CDEF_u64;
        for file in 0..mib * 8 {
            let mut text = Vec::with_capacity(128 << 10);
            while text.len() < 128 << 10 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                text.extend_from_slice(["function ", "return ", "const ", "exports ", "require ", "module "][(seed >> 9) as usize % 6].as_bytes());
                if seed.is_multiple_of(5) {
                    text.extend_from_slice(format!("_{:x}\n", seed >> 44).as_bytes());
                }
            }
            fs::create_dir_all(modules.join(format!("pkg-{}", file % 7))).unwrap();
            fs::write(modules.join(format!("pkg-{}/chunk-{file}.js", file % 7)), text).unwrap();
        }
        // Unattended work only touches projects that have gone quiet: make this one old.
        let long_ago = std::time::SystemTime::now() - Duration::from_secs(90 * 24 * 3600);
        let mut stack = vec![modules.parent().unwrap().to_path_buf()];
        while let Some(path) = stack.pop() {
            if path.is_dir() {
                stack.extend(fs::read_dir(&path).unwrap().map(|entry| entry.unwrap().path()));
            }
            fs::File::open(&path).unwrap().set_modified(long_ago).unwrap();
        }
        modules
    }
}

fn status(client: &mut Client) -> DaemonStatus {
    match client.ask(&Request::Status).unwrap() {
        Response::Status(status) => *status,
        other => panic!("{other:?}"),
    }
}

fn wait_for(what: &str, timeout: Duration, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < timeout, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn an_approved_folder_is_optimized_and_everything_is_reachable_over_the_socket() {
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let modules = world.project("shop", 40);
    let outside = world.home().join("elsewhere/node_modules");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.parent().unwrap().join("package.json"), "{}").unwrap();
    fs::write(outside.join("big.js"), "module.exports = 1\n".repeat(2_000_000)).unwrap();
    let daemon = world.start();
    let mut client = world.client();

    let before = status(&mut client);
    assert!(before.automation && !before.paused && before.job.is_none());
    assert_eq!((before.managed, before.mounted), (0, 0));
    assert!(before.next_cycle_at.is_some_and(|next| next > before.started_at), "never right at start-up");

    // A subscriber sees what the daemon does.
    let events: Arc<Mutex<Vec<Event>>> = Arc::default();
    let subscriber = {
        let (events, mut client) = (events.clone(), world.client());
        std::thread::spawn(move || client.call(&Request::Subscribe, &mut |event| events.lock().unwrap().push(event)))
    };

    // While paused, a cycle that was asked for waits.
    assert!(matches!(client.ask(&Request::Pause { minutes: Some(10) }), Ok(Response::Done)));
    let paused = status(&mut client);
    assert!(paused.paused && paused.paused_until.is_some());
    assert!(matches!(client.ask(&Request::RunNow), Ok(Response::Done)));
    std::thread::sleep(Duration::from_millis(600));
    assert_eq!(status(&mut client).managed, 0);
    assert_eq!(mount::state(&modules), MountState::NotMounted);

    assert!(matches!(client.ask(&Request::Resume), Ok(Response::Done)));
    wait_for("the automatic cycle", Duration::from_secs(120), || {
        let now = status(&mut client);
        now.managed == 1 && now.mounted == 1 && now.job.is_none() && now.last_cycle_at.is_some()
    });
    assert_eq!(mount::state(&modules), MountState::Mounted);
    // Outside the approved folder nothing was touched, however compressible.
    assert_eq!(mount::state(&outside), MountState::NotMounted);
    assert!(outside.join("big.js").exists());
    let after = status(&mut client);
    assert!(after.totals.saved_compression > 16 << 20 && after.totals.freed_cleanup == 0, "{:?}", after.totals);
    assert!(after.next_cycle_at.is_some_and(|next| next > after.last_cycle_at.unwrap()));
    let notices = world.notices.lock().unwrap().clone();
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("MiB"), "{notices:?}");
    {
        let events = events.lock().unwrap();
        assert!(
            events.iter().any(|e| matches!(e, Event::Status(s) if s.job.as_ref().is_some_and(|j| j.kind == "automatic" && j.origin == "schedule")))
        );
        assert!(events.iter().any(|e| matches!(e, Event::Progress(_))));
        assert!(events.iter().any(|e| matches!(e, Event::Notice { key, bytes: Some(_), .. } if key == "notice-optimized")));
    }

    // Requests a person makes: scan with progress, plan, history, managed, restore.
    let mut progress = 0;
    let report = match client
        .call(&Request::Scan { mode: ScanMode::Custom, roots: vec![world.home()] }, &mut |event| {
            progress += usize::from(matches!(event, Event::Progress(_)))
        })
        .unwrap()
    {
        Response::Scan(report) => report,
        other => panic!("{other:?}"),
    };
    assert!(progress > 0);
    assert!(report.targets().any(|t| t.path == modules && t.managed));
    let plan = match client.ask(&Request::Plan { options: PlanOptions { automatic: true, ..PlanOptions::default() } }).unwrap() {
        Response::Plan(plan) => plan,
        other => panic!("{other:?}"),
    };
    // Asked by a person, the plan covers what the daemon would not touch on its own.
    assert!(plan.actions.iter().any(|a| matches!(&a.kind, slimmy_core::plan::ActionKind::AdoptIntoStore { path } if *path == outside)), "{plan:?}");
    assert!(
        matches!(client.ask(&Request::History { limit: 10, offset: 0 }).unwrap(), Response::History(entries) if entries.len() == 1 && entries[0].kind == "adopt-into-store")
    );
    assert!(matches!(client.ask(&Request::Managed).unwrap(), Response::Managed(list) if list.len() == 1 && list[0].state == "mounted"));
    assert!(matches!(client.ask(&Request::Restore { path: world.home().join("nowhere"), assume_idle: false }), Err(Error::NotFound(_))));
    assert!(matches!(client.ask(&Request::Restore { path: modules.clone(), assume_idle: false }).unwrap(), Response::Restore(r) if r.files == 320));
    assert_eq!(mount::state(&modules), MountState::NotMounted);
    assert!(modules.join("pkg-0/chunk-0.js").exists());

    assert!(matches!(client.ask(&Request::Shutdown), Ok(Response::Done)));
    daemon.stop().unwrap();
    assert!(matches!(subscriber.join().unwrap(), Ok(Response::Done) | Err(_)));
    assert!(!world.socket().exists());
}

#[test]
fn mounts_outlive_the_daemon_and_a_dead_one_is_brought_back() {
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let modules = world.project("app", 2);
    let engine = world.engine();
    engine.adopt(&modules, &AdoptOptions::default(), &NoProgress, &CancelToken::new()).unwrap();
    let content = fs::read(modules.join("pkg-0/chunk-0.js")).unwrap();

    let daemon = world.start();
    // Only one daemon per user.
    let second = Daemon::new(
        Box::new({
            let (root, home, config) = (world.root.path().to_path_buf(), world.home(), world.config());
            move || Engine::with(Layout::under(&root.join("slimmy")), config.clone(), Registry::builtin(), Env::new(&home, Os::Linux))
        }),
        &world.socket(),
    )
    .unwrap();
    assert!(matches!(second.run(), Err(Error::Busy(_))));

    // While the CLI (or anything else) holds the job lock, the daemon does not start a job.
    let lock = engine.job_lock("a test").unwrap();
    let mut client = world.client();
    match client.ask(&Request::Scan { mode: ScanMode::Custom, roots: vec![world.home()] }) {
        Err(Error::Busy(message)) => assert!(message.contains("a test"), "{message}"),
        other => panic!("{other:?}"),
    }
    drop(lock);
    assert!(matches!(client.ask(&Request::Pause { minutes: None }), Ok(Response::Done)));

    // Stopping the daemon leaves the directory served.
    daemon.stop().unwrap();
    assert_eq!(mount::state(&modules), MountState::Mounted);
    assert_eq!(fs::read(modules.join("pkg-0/chunk-0.js")).unwrap(), content);

    // The helper is killed outright: the path must not turn into an empty directory. The test
    // runs inside a Git checkout, so the folder may be served by its repository's shared store.
    let pids = Command::new("pgrep").arg("-f").arg(format!("slimmy-fs (mount|serve) .*{}", modules.display())).output().unwrap();
    let pids = String::from_utf8_lossy(&pids.stdout).split_whitespace().map(str::to_string).collect::<Vec<_>>();
    assert_eq!(pids.len(), 1, "{pids:?}");
    assert!(Command::new("kill").arg("-9").arg(&pids[0]).status().unwrap().success());
    wait_for("the helper to die", Duration::from_secs(10), || mount::state(&modules) != MountState::Mounted);
    assert!(fs::read_dir(&modules).is_err(), "a dead mount must refuse access");

    // The next daemon brings it back, and remembers it was paused.
    let daemon = world.start();
    wait_for("the remount", Duration::from_secs(30), || mount::state(&modules) == MountState::Mounted);
    assert_eq!(fs::read(modules.join("pkg-0/chunk-0.js")).unwrap(), content);
    let mut client = world.client();
    let now = status(&mut client);
    assert!(now.paused && now.paused_until.is_none());
    assert_eq!((now.managed, now.mounted), (1, 1));
    // Paused means no automatic work; it never means files stop being served.
    assert!(matches!(client.ask(&Request::Resume), Ok(Response::Done)));
    assert!(!status(&mut client).paused);
    daemon.stop().unwrap();
    assert_eq!(mount::state(&modules), MountState::Mounted);

    engine.restore(&modules, false, &NoProgress, &CancelToken::new()).unwrap();
}

#[test]
fn waste_is_given_back_on_its_own_while_the_folder_is_in_use() {
    if !fuse_available() {
        return;
    }
    let mut world = World::new();
    world.tweak = |config| {
        // Looking after the stores does not depend on automatic optimization.
        config.automation.enabled = false;
        config.automation.compact_waste_bytes = 1 << 20;
    };
    let modules = world.project("shop", 40);
    let engine = world.engine();
    engine.adopt(&modules, &AdoptOptions::default(), &NoProgress, &CancelToken::new()).unwrap();
    let taken = || engine.managed()[0].disk_bytes;
    let full = taken();
    for package in 1..7 {
        fs::remove_dir_all(modules.join(format!("pkg-{package}"))).unwrap();
    }
    let kept = modules.join("pkg-0/chunk-0.js");
    let content = fs::read(&kept).unwrap();
    let _in_use = fs::File::open(&kept).unwrap();

    let daemon = world.start();
    let mut client = world.client();
    assert!(matches!(client.ask(&Request::Pause { minutes: None }), Ok(Response::Done)));
    std::thread::sleep(Duration::from_secs(5));
    assert!(taken() * 10 > full * 9, "nothing while paused");
    assert!(matches!(client.ask(&Request::Resume), Ok(Response::Done)));
    wait_for("the compaction", Duration::from_secs(60), || taken() * 2 < full);
    wait_for("its notice", Duration::from_secs(10), || !world.notices.lock().unwrap().is_empty());
    assert_eq!(world.notices.lock().unwrap().len(), 1);
    assert_eq!(mount::state(&modules), MountState::Mounted, "never unmounted");
    assert_eq!(fs::read(&kept).unwrap(), content);
    assert!(engine.history(10, 0).unwrap().iter().any(|entry| entry.kind == "compact" && entry.physical_after < entry.physical_before));
    daemon.stop().unwrap();
}

#[test]
fn a_folder_rewritten_all_the_time_is_reported_once_and_left_alone_once_restored() {
    if !fuse_available() {
        return;
    }
    let mut world = World::new();
    world.tweak = |config| config.automation.enabled = false;
    let modules = world.project("shop", 4);
    let engine = world.engine();
    engine.adopt(&modules, &AdoptOptions::default(), &NoProgress, &CancelToken::new()).unwrap();
    // A week of heavy writing, as earlier looks would have noted it.
    let today = slimmy_platform::now().div_euclid(86_400);
    let days: std::collections::BTreeMap<i64, u64> = (today - 7..today).map(|day| (day, 1 << 30)).collect();
    let seen = serde_json::json!({ modules.to_str().unwrap(): { "counter": 0, "content": 4 << 20, "since": today - 9, "days": days } });
    engine.set_setting("writes", &seen.to_string()).unwrap();

    let daemon = world.start();
    let told = || world.notices.lock().unwrap().iter().filter(|notice| notice.contains(modules.to_str().unwrap())).count();
    wait_for("the notice", Duration::from_secs(60), || told() > 0);
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(told(), 1, "{:?}", world.notices.lock().unwrap());
    assert_eq!(mount::state(&modules), MountState::Mounted, "nothing is done without the user");

    let mut client = world.client();
    let restored = client.ask(&Request::Restore { path: modules.clone(), assume_idle: true });
    assert!(matches!(restored, Ok(Response::Restore(_))), "{restored:?}");
    assert_eq!(mount::state(&modules), MountState::NotMounted);
    let saved = Config::load_from(&engine.layout.config_file).unwrap();
    assert_eq!(saved.automation.skip, [modules]);
    daemon.stop().unwrap();
}

/// A folder whose place is taken cannot be mounted: trying at every tick would only fill a log.
#[test]
fn a_blocked_mount_point_is_not_tried_at_every_tick_but_as_soon_as_it_is_free() {
    use std::os::unix::fs::PermissionsExt;
    if !fuse_available() {
        return;
    }
    let world = World::new();
    let modules = world.project("shop", 4);
    let engine = world.engine();
    engine.adopt(&modules, &Default::default(), &NoProgress, &CancelToken::new()).unwrap();
    mount::stop(&modules).unwrap();
    let seal = |mode| fs::set_permissions(&modules, fs::Permissions::from_mode(mode)).unwrap();
    seal(0o700);
    fs::write(modules.join("in-the-way"), "").unwrap();
    seal(0o000);
    let log = engine.managed_brief()[0].mount_log();
    let before = fs::read_to_string(&log).unwrap_or_default().lines().count();
    let attempts = || fs::read_to_string(&log).unwrap_or_default().lines().count() - before;

    let daemon = world.start();
    wait_for("the first attempt", Duration::from_secs(30), || attempts() > 0);
    let first = attempts();
    // Many ticks, but less than the 30 seconds before the second attempt.
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(attempts(), first, "{}", fs::read_to_string(&log).unwrap());
    assert_eq!(mount::state(&modules), MountState::NotMounted);

    seal(0o700);
    fs::remove_file(modules.join("in-the-way")).unwrap();
    seal(0o000);
    wait_for("the mount", Duration::from_secs(20), || mount::state(&modules) == MountState::Mounted);
    daemon.stop().unwrap();
    engine.restore(&modules, false, &NoProgress, &CancelToken::new()).unwrap();
}
