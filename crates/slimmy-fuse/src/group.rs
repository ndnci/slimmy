//! One process serving several members of one store, each at its own mount point, and taking
//! requests on the store's control socket (see [`crate::control`]).
//!
//! The process has the store open, alone: it is the only writer of its log. It lives as long
//! as a member is mounted or a connection is open, then makes the store durable, closes it and
//! exits. A connection that arrives once it has decided to exit is closed unanswered, which the
//! client takes as "nobody serves this store".
//!
//! A process serving a store with a single mount takes the few requests that make sense there,
//! through [`listen_alone`]; it leaves with its mount, whoever is connected.

use crate::control::{self, Reply, Request};
use crate::fs::{MountGuard, MountSettings, SlimFs, SyncSignal, mount_config, spawn_sync};
use fuser::{Session, SessionUnmounter};
use slimmy_core::error::ErrorInfo;
use slimmy_core::{Error, Result};
use slimmy_storage::Store;
use slimmy_storage::shared::{self, SharedStore};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Counts {
    sessions: usize,
    connections: usize,
    exiting: bool,
}

struct Mounted {
    member: String,
    unmounter: SessionUnmounter,
    /// Bytes written through the mount.
    written: Arc<AtomicU64>,
}

struct Server {
    store: SharedStore,
    block_size: u32,
    settings: MountSettings,
    counts: Mutex<Counts>,
    changed: Condvar,
    /// Mounted members by mount point.
    mounts: Mutex<HashMap<PathBuf, Mounted>>,
}

impl Server {
    fn counts(&self) -> std::sync::MutexGuard<'_, Counts> {
        self.counts.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mounts(&self) -> std::sync::MutexGuard<'_, HashMap<PathBuf, Mounted>> {
        self.mounts.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn is_mounted(&self, member: &str) -> bool {
        self.mounts().values().any(|mounted| mounted.member == member)
    }

    /// Mount `member` at the sealed placeholder `path` and serve it in a thread of its own.
    fn mount(self: &Arc<Self>, member: &str, path: &Path) -> Result<()> {
        let root = shared::member_root(&self.store, member)?.ok_or_else(|| Error::NotFound(format!("member {member} of the store")))?;
        if self.stays_mounted(member) {
            return Err(Error::Busy(format!("member {member} is already mounted")));
        }
        let guard = MountGuard::open(path)?;
        let fs = SlimFs::member(self.store.clone(), root, self.block_size, self.settings);
        let written = fs.written.clone();
        let session = Session::new(fs, path, &mount_config(self.settings));
        drop(guard);
        let mut session = session.map_err(|e| Error::io(format!("mounting {}", path.display()), e))?;
        self.mounts().insert(path.to_path_buf(), Mounted { member: member.to_string(), unmounter: session.unmount_callable(), written });
        self.counts().sessions += 1;
        let (server, mounted) = (self.clone(), path.to_path_buf());
        let spawned = std::thread::Builder::new().name("slimmy-session".into()).spawn(move || {
            if let Err(e) = session.run() {
                tracing::error!(path = %mounted.display(), error = %e, "FUSE session ended with an error");
            }
            server.mounts().remove(&mounted);
            server.counts().sessions -= 1;
            server.changed.notify_all();
        });
        if let Err(e) = spawned {
            // Without its thread nobody answers the mount: take it down again.
            if let Some(mut mounted) = self.mounts().remove(path) {
                let _ = mounted.unmounter.unmount();
            }
            self.counts().sessions -= 1;
            return Err(Error::io("starting a FUSE session", e));
        }
        Ok(())
    }

    fn unmount_all(&self) {
        for mounted in self.mounts().values_mut() {
            let _ = mounted.unmounter.unmount();
        }
    }

    /// Whether `member` is mounted to stay. The kernel lets go of a folder before the session that
    /// served it has ended: a request that arrives in between waits for that end instead of being
    /// told that the folder is in use.
    fn stays_mounted(&self, member: &str) -> bool {
        let patience = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while self.is_mounted(member) {
            let paths: Vec<PathBuf> = self.mounts().keys().cloned().collect();
            let none_is_leaving = paths.iter().all(|path| crate::mount::is_registered(path));
            if none_is_leaving || std::time::Instant::now() > patience {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        false
    }

    fn answer(&self, request: &Request, progress: control::Progress<'_>) -> Result<serde_json::Value> {
        if let Some(member) = request.offline_member()
            && self.stays_mounted(member)
        {
            return Err(Error::Busy(format!("member {member} is mounted")));
        }
        control::execute(&self.store, request, progress)
    }

    /// Answer one request of a connection.
    fn respond(self: &Arc<Self>, request: Request, writer: &mut UnixStream) -> Result<serde_json::Value> {
        match request {
            Request::Ping => Ok(pong()),
            Request::Mount { member, path } => self.mount(&member, &path).map(|()| serde_json::Value::Null),
            Request::Gc { min_waste_percent: Some(percent) } => {
                // Once the last member is unmounted somebody waits for this process to leave.
                let in_use = self.counts().sessions > 0;
                compact(&self.store, percent, writer, &|| in_use && self.counts().sessions == 0)
            }
            Request::Written => {
                let written: BTreeMap<String, u64> =
                    self.mounts().values().map(|mounted| (mounted.member.clone(), mounted.written.load(Ordering::Relaxed))).collect();
                serde_json::to_value(written).map_err(|e| Error::Protocol(e.to_string()))
            }
            request => {
                let mut progress = |bytes: u64, current: &Path| -> Result<()> {
                    send(writer, &Reply::Progress { bytes, current: current.to_path_buf() }).map_err(|_| Error::Cancelled)
                };
                self.answer(&request, &mut progress)
            }
        }
    }
}

fn pong() -> serde_json::Value {
    serde_json::Value::String(format!("pong {}", slimmy_core::VERSION))
}

/// Compact the store, telling the client how far it is; `stop` is asked between the steps.
fn compact(store: &SharedStore, percent: u8, writer: &mut UnixStream, stop: &dyn Fn() -> bool) -> Result<serde_json::Value> {
    let report = control::compact(store, percent, &mut |progress| {
        if stop() {
            return Err(Error::Busy("the folder was unmounted meanwhile".into()));
        }
        let reply = Reply::Compacting { done_bytes: progress.done_bytes, total_bytes: progress.total_bytes };
        send(writer, &reply).map_err(|_| Error::Cancelled)
    })?;
    serde_json::to_value(report).map_err(|e| Error::Protocol(e.to_string()))
}

/// Answer the requests of one connection until it closes.
fn converse(stream: UnixStream, respond: &mut dyn FnMut(Request, &mut UnixStream) -> Result<serde_json::Value>) {
    let Ok(reader) = stream.try_clone() else { return };
    let mut reader = BufReader::new(reader);
    let mut writer = stream;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let result = match serde_json::from_str::<Request>(&line) {
            Err(e) => Err(Error::Protocol(e.to_string())),
            Ok(request) => respond(request, &mut writer),
        };
        let reply = match result {
            Ok(value) => Reply::Ok(value),
            Err(e) => Reply::Error(ErrorInfo::from(&e)),
        };
        if send(&mut writer, &reply).is_err() {
            break;
        }
    }
}

fn send(writer: &mut UnixStream, reply: &Reply) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(reply).map_err(std::io::Error::other)?;
    line.push(b'\n');
    writer.write_all(&line)
}

fn bind(store_dir: &Path) -> Result<UnixListener> {
    use std::os::linux::net::SocketAddrExt;
    let name = control::socket_name(store_dir);
    let address = std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes()).map_err(|e| Error::io("control socket name", e))?;
    UnixListener::bind_addr(&address).map_err(|e| match e.kind() {
        std::io::ErrorKind::AddrInUse => Error::Busy(format!("another process already serves {}", store_dir.display())),
        _ => Error::io("control socket", e),
    })
}

/// Take requests for a store that has a single mount, for as long as the process lives: the
/// store can then be looked at and compacted while the folder is in use. The mount works
/// without it, so nothing here is an error for the caller.
pub(crate) fn listen_alone(store: SharedStore, store_dir: PathBuf, written: Arc<AtomicU64>) {
    let spawned = std::thread::Builder::new().name("slimmy-control".into()).spawn(move || {
        // The process that served the store before may have closed it and still be leaving.
        let patience = Instant::now() + Duration::from_secs(30);
        let listener = loop {
            match bind(&store_dir) {
                Ok(listener) => break listener,
                Err(Error::Busy(_)) if Instant::now() < patience => std::thread::sleep(Duration::from_millis(100)),
                Err(error) => {
                    tracing::warn!(%error, "no control socket: the folder has to be unmounted to be compacted");
                    return;
                }
            }
        };
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            // Closed unanswered once the store is closed: "nobody serves this store".
            if control::peer_uid(&stream) != Some(slimmy_platform::current_uid()) || store.with(|_| ()).is_err() {
                continue;
            }
            let (store, written) = (store.clone(), written.clone());
            let spawned = std::thread::Builder::new().name("slimmy-request".into()).spawn(move || {
                converse(stream, &mut |request, writer| match request {
                    Request::Ping => Ok(pong()),
                    Request::Gc { min_waste_percent } => {
                        compact(&store, min_waste_percent.unwrap_or(slimmy_storage::store::DEFAULT_MIN_WASTE_PERCENT), writer, &|| false)
                    }
                    Request::Stats | Request::Space => control::execute(&store, &request, &mut |_, _| Ok(())),
                    Request::Written => Ok(serde_json::json!({ "": written.load(Ordering::Relaxed) })),
                    _ => Err(Error::Unsupported("this store serves a single folder".into())),
                });
            });
            if let Err(error) = spawned {
                tracing::warn!(%error, "a request could not be answered");
            }
        }
    });
    if let Err(error) = spawned {
        tracing::warn!(%error, "no control thread: the folder has to be unmounted to be compacted");
    }
}

/// Serve the members of `store`: mount each of `mounts` (member, sealed placeholder), take
/// requests on the store's control socket, and return once nothing is mounted and nobody is
/// connected. The store is made durable and closed before this returns.
pub fn serve_group(store: Store, mounts: &[(String, PathBuf)], settings: MountSettings) -> Result<()> {
    let listener = bind(store.dir())?;
    let block_size = store.block_size() as u32;
    let server = Arc::new(Server {
        store: SharedStore::new(store),
        block_size,
        settings,
        counts: Mutex::new(Counts::default()),
        changed: Condvar::new(),
        mounts: Mutex::new(HashMap::new()),
    });
    let signal = Arc::new(SyncSignal::default());
    spawn_sync(server.store.clone(), signal.clone(), settings.sync_interval_secs);

    let mut first_error = None;
    for (member, path) in mounts {
        if let Err(e) = server.mount(member, path) {
            tracing::error!(member = %member, path = %path.display(), error = %e, "could not mount");
            first_error.get_or_insert(e);
        }
    }
    if server.counts().sessions == 0
        && let Some(e) = first_error
    {
        signal.stop();
        return close(&server, Err(e));
    }

    let on_signal = server.clone();
    if let Err(e) = ctrlc::set_handler(move || on_signal.unmount_all()) {
        tracing::warn!(error = %e, "no signal handler; unmount with fusermount3 -u");
    }
    let acceptor = server.clone();
    std::thread::Builder::new()
        .name("slimmy-control".into())
        .spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                if control::peer_uid(&stream) != Some(slimmy_platform::current_uid()) {
                    continue;
                }
                {
                    let mut counts = acceptor.counts();
                    if counts.exiting {
                        continue; // closed unanswered: "nobody serves this store"
                    }
                    counts.connections += 1;
                }
                let server = acceptor.clone();
                let spawned = std::thread::Builder::new().name("slimmy-request".into()).spawn(move || {
                    converse(stream, &mut |request, writer| server.respond(request, writer));
                    server.counts().connections -= 1;
                    server.changed.notify_all();
                });
                if spawned.is_err() {
                    acceptor.counts().connections -= 1;
                    acceptor.changed.notify_all();
                }
            }
        })
        .map_err(|e| Error::io("starting the control thread", e))?;

    {
        let mut counts = server.counts();
        while counts.sessions > 0 || counts.connections > 0 {
            counts = server.changed.wait(counts).unwrap_or_else(|e| e.into_inner());
        }
        counts.exiting = true;
    }
    signal.stop();
    close(&server, Ok(()))
}

fn close(server: &Server, outcome: Result<()>) -> Result<()> {
    let store = server.store.lock().take();
    let closed = store.map_or(Ok(()), Store::close);
    outcome.and(closed)
}
