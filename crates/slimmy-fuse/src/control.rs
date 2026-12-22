//! The control channel of a process that serves a store.
//!
//! Folders of one Git repository (the same build directory in each worktree) can share one
//! store: each folder is a *member*, a top-level directory of the store, mounted at its own
//! path by the one process that has the store open. That process also listens on a Unix socket
//! of the abstract namespace, named after the store, so that the engine can mount another
//! member, move a folder in or out, or look after the store while the other members stay
//! mounted and in use. Only processes of the same user may connect.
//!
//! The process of a store with a single mount listens too, for `ping`, `stats`, `space`,
//! `written` and `gc` only.
//!
//! One request per line, as JSON; the answer is zero or more progress lines, then one line with
//! the result or the error.

use serde::{Deserialize, Serialize};
use slimmy_core::error::ErrorInfo;
use slimmy_core::{Error, Result};
#[cfg(target_os = "linux")]
use slimmy_storage::store::GcProgress;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum Request {
    /// Answered `pong` with the version of the process.
    Ping,
    /// Mount `member` at `path`, a sealed placeholder.
    Mount {
        member: String,
        path: PathBuf,
    },
    /// Add an empty member.
    Create {
        member: String,
        uid: u32,
        gid: u32,
    },
    /// Delete a member that is not mounted, and everything in it.
    Remove {
        member: String,
    },
    /// Copy the directory `src` into the empty member.
    Import {
        member: String,
        src: PathBuf,
    },
    /// Compare a member that is not mounted with `dir`; answers the differences found.
    Compare {
        member: String,
        dir: PathBuf,
    },
    /// Write a member that is not mounted out to `dst`.
    Export {
        member: String,
        dst: PathBuf,
    },
    /// Move `src` into a member one verified batch at a time, keeping `reserve` bytes free on
    /// the store's filesystem (see `transfer::drain_tree`). `times` keeps the directories' times.
    Drain {
        member: String,
        src: PathBuf,
        times: PathBuf,
        batch_bytes: u64,
        batch_files: usize,
        reserve: u64,
    },
    /// The members the store holds.
    Members,
    MemberStats {
        member: String,
    },
    Stats,
    /// What the store holds, takes and wastes: see `Store::space`.
    Space,
    /// Bytes written through each mount since it was made: by member name, or under an empty
    /// one for a store with a single mount.
    Written,
    /// Current size of the files of a member.
    MemberContent {
        member: String,
    },
    /// Reclaim the blocks no member uses any more, from the segments of which at least
    /// `min_waste_percent` is garbage. Progress is reported to those who give it.
    Gc {
        #[serde(default)]
        min_waste_percent: Option<u8>,
    },
    Verify,
}

impl Request {
    /// The member a request changes or reads as a whole, which must not be mounted meanwhile.
    pub fn offline_member(&self) -> Option<&str> {
        match self {
            Request::Remove { member } | Request::Import { member, .. } | Request::Export { member, .. } | Request::Drain { member, .. } => {
                Some(member)
            }
            Request::Compare { member, .. } => Some(member),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reply {
    Progress {
        bytes: u64,
        current: PathBuf,
    },
    /// Progress of a compaction.
    Compacting {
        done_bytes: u64,
        total_bytes: u64,
    },
    Ok(serde_json::Value),
    Error(ErrorInfo),
}

/// Called with the bytes handled so far and the current path; an error stops the request.
pub type Progress<'a> = &'a mut dyn FnMut(u64, &Path) -> Result<()>;

/// The abstract socket name of the process serving the store in `store_dir`: the same for every
/// spelling of the path, and different for every user.
pub fn socket_name(store_dir: &Path) -> String {
    let canonical = std::fs::canonicalize(store_dir).unwrap_or_else(|_| store_dir.to_path_buf());
    let hash = blake3::hash(canonical.as_os_str().as_encoded_bytes());
    format!("slimmy-fs.{}.{}", slimmy_platform::current_uid(), &hash.to_hex()[..32])
}

fn protocol(what: impl std::fmt::Display) -> Error {
    Error::Protocol(what.to_string())
}

/// A connection to the process serving a store.
#[cfg(target_os = "linux")]
pub struct Client {
    writer: std::os::unix::net::UnixStream,
    reader: std::io::BufReader<std::os::unix::net::UnixStream>,
}

#[cfg(target_os = "linux")]
impl Client {
    /// Connect to the process serving the store in `store_dir`. `None` when no process serves
    /// it, or when the one there is on its way out and takes no more requests: the store is
    /// then about to be free for the caller to open.
    pub fn connect(store_dir: &Path) -> Result<Option<Client>> {
        Self::connect_within(store_dir, None)
    }

    /// Like [`Client::connect`], for questions not worth waiting for: whatever takes longer than
    /// `patience` fails.
    pub fn connect_within(store_dir: &Path, patience: Option<std::time::Duration>) -> Result<Option<Client>> {
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixStream};
        let address = SocketAddr::from_abstract_name(socket_name(store_dir).as_bytes()).map_err(|e| Error::io("control socket name", e))?;
        let stream = match UnixStream::connect_addr(&address) {
            Ok(stream) => stream,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound) => return Ok(None),
            Err(e) => return Err(Error::io("connecting to slimmy-fs", e)),
        };
        if peer_uid(&stream) != Some(slimmy_platform::current_uid()) {
            return Err(Error::Refused("the process listening for this store belongs to another user".into()));
        }
        stream.set_read_timeout(patience).map_err(|e| Error::io("control socket", e))?;
        let reader = std::io::BufReader::new(stream.try_clone().map_err(|e| Error::io("control socket", e))?);
        let mut client = Client { writer: stream, reader };
        match client.call::<String>(&Request::Ping, &mut |_, _| Ok(())) {
            Ok(_) => Ok(Some(client)),
            // Closed before answering, or gone with the connection still waiting to be taken:
            // the process stopped taking requests.
            Err(Error::Protocol(_)) => Ok(None),
            Err(Error::Io { source, .. })
                if matches!(
                    source.kind(),
                    std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::UnexpectedEof
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }

    /// Send `request` and wait for its result, passing progress on. An error from `progress`
    /// closes the connection, which stops the request in the serving process.
    pub fn call<T: serde::de::DeserializeOwned>(&mut self, request: &Request, progress: Progress<'_>) -> Result<T> {
        self.exchange(request, &mut |reply| match reply {
            Reply::Progress { bytes, current } => progress(*bytes, current),
            _ => Ok(()),
        })
    }

    /// Compact the store while it is in use: see [`compact`].
    pub fn compact(&mut self, min_waste_percent: u8, progress: CompactProgress<'_>) -> Result<slimmy_storage::store::GcReport> {
        self.exchange(&Request::Gc { min_waste_percent: Some(min_waste_percent) }, &mut |reply| match reply {
            Reply::Compacting { done_bytes, total_bytes } => progress(&GcProgress { done_bytes: *done_bytes, total_bytes: *total_bytes }),
            _ => Ok(()),
        })
    }

    fn exchange<T: serde::de::DeserializeOwned>(&mut self, request: &Request, progress: &mut dyn FnMut(&Reply) -> Result<()>) -> Result<T> {
        use std::io::{BufRead, Write};
        let mut line = serde_json::to_vec(request).map_err(protocol)?;
        line.push(b'\n');
        self.writer.write_all(&line).map_err(|e| Error::io("control socket", e))?;
        loop {
            let mut text = String::new();
            let n = self.reader.read_line(&mut text).map_err(|e| Error::io("control socket", e))?;
            if n == 0 {
                return Err(protocol("slimmy-fs closed the connection without answering"));
            }
            match serde_json::from_str::<Reply>(&text).map_err(protocol)? {
                reply @ (Reply::Progress { .. } | Reply::Compacting { .. }) => {
                    if let Err(e) = progress(&reply) {
                        let _ = self.writer.shutdown(std::net::Shutdown::Both);
                        return Err(e);
                    }
                }
                Reply::Ok(value) => return serde_json::from_value(value).map_err(protocol),
                Reply::Error(info) => return Err(info.into_error()),
            }
        }
    }
}

/// The user id of the process at the other end of a Unix socket.
#[cfg(target_os = "linux")]
pub(crate) fn peer_uid(stream: &std::os::unix::net::UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd;
    // SAFETY: a plain C structure of integers, for which all-zero bytes are a valid value.
    let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
    let mut len = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: the descriptor is open, `cred` is writable for `len` bytes and `len` says so.
    let status = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &mut len) };
    (status == 0).then_some(cred.uid)
}

/// Called between two steps of a compaction; an error stops it.
#[cfg(target_os = "linux")]
pub type CompactProgress<'a> = &'a mut dyn FnMut(&GcProgress) -> Result<()>;

/// Compact a store that others use meanwhile. It is released between the steps, long enough for
/// the file operations that wait to go first: a mutex alone would let the next step pass them.
#[cfg(target_os = "linux")]
pub fn compact(
    store: &slimmy_storage::shared::SharedStore,
    min_waste_percent: u8,
    progress: CompactProgress<'_>,
) -> Result<slimmy_storage::store::GcReport> {
    use std::time::{Duration, Instant};
    let mut pass = store.with(|s| s.gc_start(min_waste_percent))??;
    progress(&pass.progress())?;
    loop {
        let started = Instant::now();
        let more = store.with(|s| s.gc_step(&mut pass))??;
        progress(&pass.progress())?;
        if !more {
            break;
        }
        std::thread::sleep((started.elapsed() / 4).max(Duration::from_millis(2)));
    }
    store.with(|s| s.gc_finish(pass))?
}

/// Carry out a request that only needs the store: every request but `ping` and `mount`. Used by
/// the serving process, and by the engine on a store it opened itself because no process
/// serves it.
#[cfg(target_os = "linux")]
pub fn execute(store: &slimmy_storage::shared::SharedStore, request: &Request, progress: Progress<'_>) -> Result<serde_json::Value> {
    use slimmy_storage::shared::{self, Tree};
    use slimmy_storage::transfer;
    let mut tree = store.clone();
    let root = |tree: &dyn Tree, member: &str| -> Result<u64> {
        shared::member_root(tree, member)?.ok_or_else(|| Error::NotFound(format!("member {member} of the store")))
    };
    let json = |value: &dyn erased::Json| value.to_json();
    match request {
        Request::Ping | Request::Mount { .. } | Request::Written => Err(Error::Invalid("only the serving process mounts".into())),
        Request::Create { member, uid, gid } => json(&shared::create_member(&mut tree, member, *uid, *gid)?),
        Request::Remove { member } => json(&shared::remove_member(&mut tree, member)?),
        Request::Import { member, src } => {
            let root = root(&tree, member)?;
            let report = transfer::import_tree_into(&mut tree, root, src, progress)?;
            tree.sync()?;
            json(&report)
        }
        Request::Compare { member, dir } => {
            let root = root(&tree, member)?;
            json(&transfer::compare_tree_at(&mut tree, root, dir, progress)?)
        }
        Request::Export { member, dst } => {
            let root = root(&tree, member)?;
            json(&transfer::export_tree_from(&mut tree, root, dst, progress)?)
        }
        Request::Drain { member, src, times, batch_bytes, batch_files, reserve } => {
            let root = root(&tree, member)?;
            let room = times.parent().unwrap_or(times).to_path_buf();
            let batch = transfer::Batch { bytes: *batch_bytes, files: *batch_files };
            let report = transfer::drain_tree_into(
                &mut tree,
                root,
                src,
                times,
                batch,
                &mut |bytes| {
                    let available = slimmy_platform::safefs::free_space(&room)?;
                    if available < reserve + bytes {
                        return Err(Error::NoSpace { needed: reserve + bytes, available });
                    }
                    Ok(())
                },
                progress,
            )?;
            json(&report)
        }
        Request::Members => {
            let names: Vec<String> =
                tree.list(slimmy_storage::format::ROOT_INO)?.into_iter().map(|(name, _, _)| String::from_utf8_lossy(&name).into_owned()).collect();
            json(&names)
        }
        Request::MemberStats { member } => json(&shared::member_stats(&tree, member)?),
        Request::Stats => json(&store.with(|s| s.stats())??),
        Request::Space => json(&store.with(|s| s.space())??),
        Request::MemberContent { member } => {
            let root = root(&tree, member)?;
            json(&store.with(|s| s.content_below(root))??)
        }
        Request::Gc { min_waste_percent } => {
            json(&compact(store, min_waste_percent.unwrap_or(slimmy_storage::store::DEFAULT_MIN_WASTE_PERCENT), &mut |_| progress(0, Path::new("")))?)
        }
        Request::Verify => json(&store.with(|s| s.verify(&mut |_, _| Ok(())))??),
    }
}

/// Serializing the different result types through one closure.
#[cfg(target_os = "linux")]
mod erased {
    pub trait Json {
        fn to_json(&self) -> slimmy_core::Result<serde_json::Value>;
    }

    impl<T: serde::Serialize> Json for T {
        fn to_json(&self) -> slimmy_core::Result<serde_json::Value> {
            serde_json::to_value(self).map_err(|e| slimmy_core::Error::Protocol(e.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_and_replies_are_one_json_line_each() {
        let request = Request::Drain {
            member: "ab12".into(),
            src: "/a/b".into(),
            times: "/c/t.json".into(),
            batch_bytes: 1 << 20,
            batch_files: 10,
            reserve: 64 << 20,
        };
        let text = serde_json::to_string(&request).unwrap();
        assert!(text.starts_with("{\"op\":\"drain\"") && !text.contains('\n'), "{text}");
        assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), request);
        assert_eq!(request.offline_member(), Some("ab12"));
        assert_eq!(Request::Stats.offline_member(), None);
        let reply = Reply::Error(ErrorInfo { code: "busy".into(), message: "resource is in use: x".into() });
        let back: Reply = serde_json::from_str(&serde_json::to_string(&reply).unwrap()).unwrap();
        assert_eq!(back, reply);
        // Programs of another version leave the threshold out, or do not know it.
        assert_eq!(serde_json::from_str::<Request>(r#"{"op":"gc"}"#).unwrap(), Request::Gc { min_waste_percent: None });
        assert_ne!(socket_name(Path::new("/x/store")), socket_name(Path::new("/y/store")));
    }
}
