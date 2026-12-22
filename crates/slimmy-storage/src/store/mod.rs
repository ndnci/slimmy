//! The read-write store: a POSIX-like file tree whose data lives in compressed,
//! content-addressed blocks.
//!
//! Ordering rules that make it crash-safe:
//!
//! 1. Block data is written to a segment before any log record refers to it.
//! 2. A log record is written before the index transaction containing it is committed.
//! 3. The index is derived: on open, log records newer than the index are replayed, and if the
//!    index cannot be trusted it is rebuilt from the log and the segments.
//!
//! `sync` makes all three durable, in that order. Without `sync`, recent changes may be lost in
//! a crash (as on any filesystem) but the tree stays consistent.

mod cache;
mod index;
mod maintenance;
mod recovery;

pub use maintenance::{Compaction, DEFAULT_MIN_WASTE_PERCENT, GcProgress, GcReport, Space, Stats, VerifyReport};
pub use recovery::RecoveryReport;

use crate::format::{Bytes, Hash, Kind, MAX_NAME, Op, Params, ROOT_INO, hex};
use crate::log::LogWriter;
use crate::segment::{DEFAULT_SEGMENT_SIZE, SegmentReader, SegmentWriter};
use cache::BlockCache;
use rusqlite::Connection;
use slimmy_compression::Settings;
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// Errors of filesystem operations, each mapping to one `errno`.
#[derive(Debug)]
pub enum FsError {
    NotFound,
    Exists,
    NotDir,
    IsDir,
    NotEmpty,
    Invalid,
    NoAttr,
    NameTooLong,
    Range,
    ReadOnly,
    Other(Error),
}

pub type FsResult<T> = std::result::Result<T, FsError>;

impl FsError {
    pub fn errno(&self) -> i32 {
        match self {
            FsError::NotFound => 2,
            FsError::Exists => 17,
            FsError::NotDir => 20,
            FsError::IsDir => 21,
            FsError::NotEmpty => 39,
            FsError::Invalid => 22,
            FsError::NoAttr => 61,
            FsError::NameTooLong => 36,
            FsError::Range => 34,
            FsError::ReadOnly => 30,
            FsError::Other(Error::NoSpace { .. }) => 28,
            FsError::Other(Error::Io { source, .. }) => source.raw_os_error().unwrap_or(5),
            FsError::Other(_) => 5,
        }
    }
}

impl std::fmt::Display for FsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FsError::Other(e) => write!(f, "{e}"),
            other => write!(f, "{other:?}"),
        }
    }
}

impl From<Error> for FsError {
    fn from(e: Error) -> Self {
        FsError::Other(e)
    }
}

impl From<rusqlite::Error> for FsError {
    fn from(e: rusqlite::Error) -> Self {
        FsError::Other(Error::Db(e.to_string()))
    }
}

impl From<FsError> for Error {
    fn from(e: FsError) -> Self {
        match e {
            FsError::Other(e) => e,
            FsError::NotFound => Error::NotFound("store entry".into()),
            other => Error::Invalid(format!("store operation failed: {other:?}")),
        }
    }
}

pub(crate) fn db_err(e: rusqlite::Error) -> Error {
    Error::Db(e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attr {
    pub ino: u64,
    pub kind: Kind,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub rdev: u32,
    pub size: u64,
    pub nlink: u32,
    /// Nanoseconds since the Unix epoch.
    pub atime: i64,
    pub mtime: i64,
    pub ctime: i64,
}

/// Attribute changes for [`Store::setattr`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SetAttr {
    pub mode: Option<u32>,
    pub uid: Option<u32>,
    pub gid: Option<u32>,
    pub size: Option<u64>,
    pub atime: Option<i64>,
    pub mtime: Option<i64>,
}

#[derive(Debug, Clone, Copy)]
pub struct StoreOptions {
    /// Used when creating a store; an existing store keeps its own block size.
    pub block_size: u32,
    pub compression: Settings,
    /// Memory for decompressed blocks.
    pub cache_bytes: usize,
    /// Written data held in memory before it is compressed and appended.
    pub dirty_limit: usize,
    pub segment_size: u64,
}

impl Default for StoreOptions {
    fn default() -> Self {
        StoreOptions {
            block_size: 128 * 1024,
            compression: Settings::default(),
            cache_bytes: 64 << 20,
            dirty_limit: 32 << 20,
            segment_size: DEFAULT_SEGMENT_SIZE,
        }
    }
}

/// In-memory state of a file that is open or has unflushed writes.
#[derive(Default)]
struct FileState {
    size: u64,
    mtime: i64,
    handles: u32,
    dirty: BTreeMap<u64, Vec<u8>>,
    /// Size or mtime differ from the index.
    changed: bool,
}

pub struct Store {
    dir: PathBuf,
    params: Params,
    opts: StoreOptions,
    db: Connection,
    log: LogWriter,
    seg: SegmentWriter,
    reader: SegmentReader,
    cache: BlockCache,
    files: HashMap<u64, FileState>,
    dirty_bytes: usize,
    next_ino: u64,
    pending_ops: u32,
    last_commit: Instant,
    /// Something was appended to the log or a segment since they were last made durable.
    unsynced: bool,
    /// Anything changed, in memory included, since the last successful [`Store::sync`].
    changed: bool,
    on_change: Option<Box<dyn Fn() + Send>>,
    /// The sums behind [`Store::space`], until something changes: an idle store costs nothing.
    sums: std::cell::Cell<Option<maintenance::Sums>>,
    recovery: RecoveryReport,
    _lock: std::fs::File,
}

pub fn now_ns() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as i64).unwrap_or(0)
}

fn check_name(name: &[u8]) -> FsResult<()> {
    if name.is_empty() || name == b"." || name == b".." || name.contains(&b'/') || name.contains(&0) {
        return Err(FsError::Invalid);
    }
    if name.len() > MAX_NAME {
        return Err(FsError::NameTooLong);
    }
    Ok(())
}

fn lock_store(dir: &Path) -> Result<std::fs::File> {
    let path = dir.join("LOCK");
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).at(&path)?;
    // flock(2) on Unix, LockFileEx on Windows: held until the file is closed, on every platform.
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => Err(Error::Busy(format!("store {} is in use by another process", dir.display()))),
        Err(std::fs::TryLockError::Error(error)) => Err(error).at(&path),
    }
}

impl Store {
    /// Create an empty store in `dir`, which must be empty or absent.
    pub fn create(dir: &Path, opts: StoreOptions) -> Result<Store> {
        if !slimmy_compression::BLOCK_SIZES.contains(&(opts.block_size as usize)) {
            return Err(Error::Invalid(format!("block size {} is not 64, 128 or 256 KiB", opts.block_size)));
        }
        std::fs::create_dir_all(dir).at(dir)?;
        if std::fs::read_dir(dir).at(dir)?.next().is_some() {
            return Err(Error::Invalid(format!("{} is not empty", dir.display())));
        }
        let mut id = [0u8; 16];
        let seed = blake3::hash(format!("{}:{}:{}", dir.display(), now_ns(), std::process::id()).as_bytes());
        id.copy_from_slice(&seed.as_bytes()[..16]);
        let params = Params {
            format: crate::format::FORMAT_NAME.into(),
            version: crate::format::FORMAT_VERSION,
            id: hex(&id),
            block_size: opts.block_size,
            created_at: now_ns() / 1_000_000_000,
        };
        let path = Params::path(dir);
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&params)?).at(&tmp)?;
        std::fs::rename(&tmp, &path).at(&path)?;
        let mut store = Store::open(dir, opts)?;
        let (uid, gid) = (slimmy_platform::current_uid(), current_gid());
        store.record(Op::Mk { ino: ROOT_INO, kind: Kind::Dir, mode: 0o755, uid, gid, rdev: 0, t: now_ns(), target: None })?;
        store.next_ino = ROOT_INO + 1;
        store.sync()?;
        Ok(store)
    }

    /// Open a store, repairing whatever an interrupted run left behind. Fails with `Busy` when
    /// another process has it open.
    pub fn open(dir: &Path, opts: StoreOptions) -> Result<Store> {
        let params = Params::read(dir)?;
        let lock = lock_store(dir)?;
        let db = index::open(dir)?;
        let mut store = Store {
            dir: dir.to_path_buf(),
            opts: StoreOptions { block_size: params.block_size, ..opts },
            params,
            db,
            log: LogWriter::open(dir, 0)?,
            seg: SegmentWriter::open(dir, opts.segment_size)?,
            reader: SegmentReader::new(dir),
            cache: BlockCache::new(opts.cache_bytes),
            files: HashMap::new(),
            dirty_bytes: 0,
            next_ino: ROOT_INO + 1,
            pending_ops: 0,
            last_commit: Instant::now(),
            // What opening replays or repairs may not be on the disk yet.
            unsynced: true,
            changed: true,
            on_change: None,
            sums: Default::default(),
            recovery: RecoveryReport::default(),
            _lock: lock,
        };
        store.recover()?;
        Ok(store)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    pub fn block_size(&self) -> u64 {
        self.params.block_size as u64
    }

    /// What opening the store had to repair.
    pub fn recovery(&self) -> &RecoveryReport {
        &self.recovery
    }

    pub fn set_compression(&mut self, settings: Settings) {
        self.opts.compression = settings;
    }

    // -----------------------------------------------------------------------------------------
    // Log + index plumbing
    // -----------------------------------------------------------------------------------------

    /// Call `wake` when the store stops being fully durable: at once if it is not now, then at
    /// the first change after each successful [`Store::sync`]. It runs with the store locked and
    /// must not use it.
    pub fn on_change(&mut self, wake: Box<dyn Fn() + Send>) {
        if self.changed {
            wake();
        }
        self.on_change = Some(wake);
    }

    fn mark_changed(&mut self) {
        self.sums.set(None);
        if !self.changed {
            self.changed = true;
            if let Some(wake) = &self.on_change {
                wake();
            }
        }
    }

    fn mark_unsynced(&mut self) {
        self.unsynced = true;
        self.mark_changed();
    }

    /// Log an operation, then apply it to the index.
    fn record(&mut self, op: Op) -> FsResult<()> {
        self.mark_unsynced();
        self.log.append(&op)?;
        index::apply(&self.db, self.params.block_size as u64, &op)?;
        self.pending_ops += 1;
        Ok(())
    }

    /// Commit the index transaction after making sure the log and segment data it relies on
    /// reached the operating system.
    pub fn commit(&mut self) -> Result<()> {
        self.seg.flush()?;
        self.log.flush()?;
        let (seg, off) = self.seg.flushed();
        index::set_meta(&self.db, "last_seq", self.log.seq() as i64)?;
        index::set_meta(&self.db, "seg_id", seg as i64)?;
        index::set_meta(&self.db, "seg_off", off as i64)?;
        self.db.execute_batch("COMMIT; BEGIN").map_err(db_err)?;
        self.pending_ops = 0;
        self.last_commit = Instant::now();
        Ok(())
    }

    /// Commit when enough has accumulated. Called after every mutation.
    fn maybe_commit(&mut self) -> Result<()> {
        if self.pending_ops >= 4096 || (self.pending_ops > 0 && self.last_commit.elapsed().as_millis() >= 1000) {
            self.commit()?;
        }
        Ok(())
    }

    /// Housekeeping to call periodically when idle: commits pending metadata.
    pub fn tick(&mut self) -> Result<()> {
        self.maybe_commit()
    }

    /// Flush every pending write and make the whole store durable. Writes nothing when nothing
    /// changed since the last time.
    pub fn sync(&mut self) -> Result<()> {
        let dirty: Vec<u64> = self.files.iter().filter(|(_, s)| !s.dirty.is_empty() || s.changed).map(|(ino, _)| *ino).collect();
        for ino in dirty {
            self.flush_inode(ino).map_err(Error::from)?;
        }
        self.sync_appended()?;
        self.changed = false;
        Ok(())
    }

    /// Make everything appended to the segments and the log durable. After a failure it all
    /// counts as still to be done.
    fn sync_appended(&mut self) -> Result<()> {
        if !self.unsynced {
            return Ok(());
        }
        self.seg.sync()?;
        let (seg, off) = self.seg.flushed();
        self.log.append(&Op::Sp { seg, off })?;
        self.log.sync()?;
        self.commit()?;
        self.unsynced = false;
        Ok(())
    }

    /// Sync and mark the store as cleanly closed.
    pub fn close(mut self) -> Result<()> {
        self.sync()?;
        if self.log_exceeds(8 << 20, 4)? {
            self.checkpoint_log()?;
        }
        index::set_meta(&self.db, "clean", 1)?;
        self.db.execute_batch("COMMIT").map_err(db_err)?;
        let _ = self.db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)");
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // Attributes and names
    // -----------------------------------------------------------------------------------------

    pub fn getattr(&self, ino: u64) -> FsResult<Attr> {
        let mut attr = index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?;
        if let Some(state) = self.files.get(&ino)
            && (state.changed || !state.dirty.is_empty())
        {
            attr.size = state.size;
            attr.mtime = state.mtime;
            attr.ctime = attr.ctime.max(state.mtime);
        }
        Ok(attr)
    }

    pub fn lookup(&self, parent: u64, name: &[u8]) -> FsResult<Attr> {
        if name.len() > MAX_NAME {
            return Err(FsError::NameTooLong);
        }
        let ino = index::lookup(&self.db, parent, name)?.ok_or(FsError::NotFound)?;
        self.getattr(ino)
    }

    fn dir_attr(&self, ino: u64) -> FsResult<Attr> {
        let attr = index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?;
        if attr.kind != Kind::Dir {
            return Err(FsError::NotDir);
        }
        Ok(attr)
    }

    /// Entries of a directory, sorted by name.
    pub fn list(&self, ino: u64) -> FsResult<Vec<(Vec<u8>, u64, Kind)>> {
        self.dir_attr(ino)?;
        Ok(index::list(&self.db, ino)?)
    }

    pub fn readlink(&self, ino: u64) -> FsResult<Vec<u8>> {
        index::target(&self.db, ino)?.ok_or(FsError::Invalid)
    }

    fn touch_dir(&mut self, ino: u64, t: i64) -> FsResult<()> {
        self.record(Op::Sa { ino, mode: None, uid: None, gid: None, size: None, at: None, mt: Some(t), ct: Some(t) })
    }

    /// Create an inode named `name` in `parent`.
    #[allow(clippy::too_many_arguments)]
    pub fn mknod(&mut self, parent: u64, name: &[u8], kind: Kind, mode: u32, uid: u32, gid: u32, rdev: u32, target: Option<&[u8]>) -> FsResult<Attr> {
        check_name(name)?;
        self.dir_attr(parent)?;
        if index::lookup(&self.db, parent, name)?.is_some() {
            return Err(FsError::Exists);
        }
        if (kind == Kind::Symlink) != target.is_some() {
            return Err(FsError::Invalid);
        }
        let ino = self.next_ino;
        self.next_ino += 1;
        let t = now_ns();
        self.record(Op::Mk { ino, kind, mode: mode & 0o7777, uid, gid, rdev, t, target: target.map(Bytes::from) })?;
        self.record(Op::Ln { p: parent, n: Bytes::from(name), ino })?;
        self.touch_dir(parent, t)?;
        self.maybe_commit()?;
        self.getattr(ino)
    }

    /// Add a hard link. Directories cannot be hard-linked.
    pub fn link(&mut self, ino: u64, parent: u64, name: &[u8]) -> FsResult<Attr> {
        check_name(name)?;
        self.dir_attr(parent)?;
        let attr = self.getattr(ino)?;
        if attr.kind == Kind::Dir {
            return Err(FsError::IsDir);
        }
        if index::lookup(&self.db, parent, name)?.is_some() {
            return Err(FsError::Exists);
        }
        let t = now_ns();
        self.record(Op::Ln { p: parent, n: Bytes::from(name), ino })?;
        self.record(Op::Sa { ino, mode: None, uid: None, gid: None, size: None, at: None, mt: None, ct: Some(t) })?;
        self.touch_dir(parent, t)?;
        self.maybe_commit()?;
        self.getattr(ino)
    }

    /// Free an inode once it has neither names nor open handles.
    fn reap(&mut self, ino: u64) -> FsResult<()> {
        let Some(attr) = index::attr(&self.db, ino)? else { return Ok(()) };
        if attr.nlink > 0 || self.files.get(&ino).is_some_and(|s| s.handles > 0) {
            return Ok(());
        }
        if let Some(state) = self.files.remove(&ino) {
            self.dirty_bytes -= state.dirty.values().map(|b| b.capacity()).sum::<usize>();
        }
        self.record(Op::Rm { ino })
    }

    pub fn unlink(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        let ino = index::lookup(&self.db, parent, name)?.ok_or(FsError::NotFound)?;
        if index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?.kind == Kind::Dir {
            return Err(FsError::IsDir);
        }
        let t = now_ns();
        self.record(Op::Ul { p: parent, n: Bytes::from(name) })?;
        self.touch_dir(parent, t)?;
        self.reap(ino)?;
        self.maybe_commit()?;
        Ok(())
    }

    pub fn rmdir(&mut self, parent: u64, name: &[u8]) -> FsResult<()> {
        let ino = index::lookup(&self.db, parent, name)?.ok_or(FsError::NotFound)?;
        if index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?.kind != Kind::Dir {
            return Err(FsError::NotDir);
        }
        if index::has_children(&self.db, ino)? {
            return Err(FsError::NotEmpty);
        }
        let t = now_ns();
        self.record(Op::Ul { p: parent, n: Bytes::from(name) })?;
        self.record(Op::Rm { ino })?;
        self.touch_dir(parent, t)?;
        self.maybe_commit()?;
        Ok(())
    }

    /// Rename. With `no_replace` an existing destination is an error; with `exchange` both
    /// names must exist and are swapped atomically.
    pub fn rename(&mut self, parent: u64, name: &[u8], new_parent: u64, new_name: &[u8], no_replace: bool, exchange: bool) -> FsResult<()> {
        check_name(new_name)?;
        self.dir_attr(new_parent)?;
        let ino = index::lookup(&self.db, parent, name)?.ok_or(FsError::NotFound)?;
        let existing = index::lookup(&self.db, new_parent, new_name)?;
        let t = now_ns();
        let (n, nn) = (Bytes::from(name), Bytes::from(new_name));
        if exchange {
            existing.ok_or(FsError::NotFound)?;
            self.record(Op::Xc { p: parent, n, np: new_parent, nn })?;
        } else {
            if existing == Some(ino) {
                return Ok(());
            }
            if let Some(target) = existing {
                if no_replace {
                    return Err(FsError::Exists);
                }
                let source_is_dir = index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?.kind == Kind::Dir;
                let target_is_dir = index::attr(&self.db, target)?.ok_or(FsError::NotFound)?.kind == Kind::Dir;
                match (source_is_dir, target_is_dir) {
                    (true, false) => return Err(FsError::NotDir),
                    (false, true) => return Err(FsError::IsDir),
                    (true, true) if index::has_children(&self.db, target)? => return Err(FsError::NotEmpty),
                    _ => {}
                }
                self.record(Op::Mv { p: parent, n, np: new_parent, nn })?;
                if target_is_dir {
                    self.record(Op::Rm { ino: target })?;
                } else {
                    self.reap(target)?;
                }
            } else {
                self.record(Op::Mv { p: parent, n, np: new_parent, nn })?;
            }
        }
        self.touch_dir(parent, t)?;
        if new_parent != parent {
            self.touch_dir(new_parent, t)?;
        }
        self.record(Op::Sa { ino, mode: None, uid: None, gid: None, size: None, at: None, mt: None, ct: Some(t) })?;
        self.maybe_commit()?;
        Ok(())
    }

    pub fn setattr(&mut self, ino: u64, set: SetAttr) -> FsResult<Attr> {
        let attr = self.getattr(ino)?;
        let t = now_ns();
        if let Some(size) = set.size {
            if attr.kind == Kind::Dir {
                return Err(FsError::IsDir);
            }
            if attr.kind != Kind::File {
                return Err(FsError::Invalid);
            }
            self.truncate(ino, size, set.mtime.unwrap_or(t))?;
        }
        if set.mode.is_some() || set.uid.is_some() || set.gid.is_some() || set.atime.is_some() || set.mtime.is_some() {
            if let (Some(mtime), Some(state)) = (set.mtime, self.files.get_mut(&ino)) {
                state.mtime = mtime;
            }
            self.record(Op::Sa {
                ino,
                mode: set.mode.map(|m| m & 0o7777),
                uid: set.uid,
                gid: set.gid,
                size: None,
                at: set.atime,
                mt: set.mtime,
                ct: Some(t),
            })?;
        }
        self.maybe_commit()?;
        self.getattr(ino)
    }

    // -----------------------------------------------------------------------------------------
    // Extended attributes
    // -----------------------------------------------------------------------------------------

    pub fn setxattr(&mut self, ino: u64, name: &[u8], value: &[u8], create: bool, replace: bool) -> FsResult<()> {
        if name.is_empty() || name.len() > MAX_NAME || value.len() > 64 * 1024 {
            return Err(FsError::Range);
        }
        self.getattr(ino)?;
        let exists = index::xattr(&self.db, ino, name)?.is_some();
        if create && exists {
            return Err(FsError::Exists);
        }
        if replace && !exists {
            return Err(FsError::NoAttr);
        }
        self.record(Op::Xs { ino, k: Bytes::from(name), v: Bytes::from(value) })?;
        self.maybe_commit()?;
        Ok(())
    }

    pub fn getxattr(&self, ino: u64, name: &[u8]) -> FsResult<Vec<u8>> {
        index::xattr(&self.db, ino, name)?.ok_or(FsError::NoAttr)
    }

    pub fn listxattr(&self, ino: u64) -> FsResult<Vec<Vec<u8>>> {
        Ok(index::xattr_names(&self.db, ino)?)
    }

    pub fn removexattr(&mut self, ino: u64, name: &[u8]) -> FsResult<()> {
        if index::xattr(&self.db, ino, name)?.is_none() {
            return Err(FsError::NoAttr);
        }
        self.record(Op::Xr { ino, k: Bytes::from(name) })?;
        self.maybe_commit()?;
        Ok(())
    }

    // -----------------------------------------------------------------------------------------
    // File content
    // -----------------------------------------------------------------------------------------

    fn state(&mut self, ino: u64) -> FsResult<&mut FileState> {
        if !self.files.contains_key(&ino) {
            let attr = index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?;
            self.files.insert(ino, FileState { size: attr.size, mtime: attr.mtime, ..Default::default() });
        }
        self.files.get_mut(&ino).ok_or(FsError::NotFound)
    }

    /// Register an open handle. An open file survives the removal of its last name.
    pub fn open_file(&mut self, ino: u64) -> FsResult<()> {
        self.state(ino)?.handles += 1;
        Ok(())
    }

    /// Drop an open handle, flushing the file when it was the last one.
    pub fn release(&mut self, ino: u64) -> FsResult<()> {
        let Some(state) = self.files.get_mut(&ino) else { return Ok(()) };
        state.handles = state.handles.saturating_sub(1);
        if state.handles == 0 {
            self.flush_inode(ino)?;
            self.files.remove(&ino);
            self.reap(ino)?;
            self.maybe_commit()?;
        }
        Ok(())
    }

    /// Stored content of one block, or `None` for a hole.
    fn stored_block(&mut self, ino: u64, index: u64) -> FsResult<Option<Arc<Vec<u8>>>> {
        let Some(hash) = index::extent(&self.db, ino, index)? else { return Ok(None) };
        Ok(Some(self.chunk(&hash)?))
    }

    fn chunk(&mut self, hash: &Hash) -> Result<Arc<Vec<u8>>> {
        if let Some(data) = self.cache.get(hash) {
            return Ok(data);
        }
        let (seg, off) =
            index::chunk_location(&self.db, hash)?.ok_or_else(|| Error::Integrity(format!("block {} is missing from the index", hex(&hash[..8]))))?;
        let (active, flushed) = self.seg.flushed();
        if seg == active && off >= flushed {
            self.seg.flush()?;
        }
        let (header, data) = self.reader.read(seg, off)?;
        if &header.hash != hash {
            return Err(Error::Integrity(format!("block {} is not where the index says", hex(&hash[..8]))));
        }
        let data = Arc::new(data);
        self.cache.insert(*hash, data.clone());
        Ok(data)
    }

    pub fn read(&mut self, ino: u64, offset: u64, len: usize) -> FsResult<Vec<u8>> {
        let size = match self.files.get(&ino) {
            Some(state) => state.size,
            None => index::attr(&self.db, ino)?.ok_or(FsError::NotFound)?.size,
        };
        if offset >= size || len == 0 {
            return Ok(Vec::new());
        }
        let end = size.min(offset + len as u64);
        let bs = self.block_size();
        let mut out = vec![0u8; (end - offset) as usize];
        let mut pos = offset;
        while pos < end {
            let index = pos / bs;
            let within = (pos % bs) as usize;
            let take = ((bs - within as u64).min(end - pos)) as usize;
            let dest = &mut out[(pos - offset) as usize..][..take];
            let copy = |block: &[u8], dest: &mut [u8]| {
                if within < block.len() {
                    let n = take.min(block.len() - within);
                    dest[..n].copy_from_slice(&block[within..within + n]);
                }
            };
            match self.files.get(&ino).and_then(|s| s.dirty.get(&index)) {
                Some(block) => copy(block, dest),
                None => {
                    if let Some(block) = self.stored_block(ino, index)? {
                        copy(&block, dest);
                    }
                }
            }
            pos += take as u64;
        }
        Ok(out)
    }

    pub fn write(&mut self, ino: u64, offset: u64, data: &[u8]) -> FsResult<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        let bs = self.block_size();
        let end = offset.checked_add(data.len() as u64).ok_or(FsError::Invalid)?;
        let old_size = self.state(ino)?.size;
        self.mark_changed();
        let mut pos = offset;
        while pos < end {
            let index = pos / bs;
            let within = (pos % bs) as usize;
            let take = ((bs - within as u64).min(end - pos)) as usize;
            if !self.files.get(&ino).is_some_and(|s| s.dirty.contains_key(&index)) {
                // A write that covers everything the block held needs no read-modify-write.
                let block_end = (index + 1) * bs;
                let covers = within == 0 && (take as u64 == bs || pos + take as u64 >= old_size.min(block_end));
                let base = if covers || index * bs >= old_size {
                    Vec::with_capacity(within + take)
                } else {
                    self.stored_block(ino, index)?.map(|b| b.as_ref().clone()).unwrap_or_default()
                };
                self.dirty_bytes += base.capacity();
                self.state(ino)?.dirty.insert(index, base);
            }
            let state = self.files.get_mut(&ino).ok_or(FsError::NotFound)?;
            let block = state.dirty.get_mut(&index).ok_or(FsError::Invalid)?;
            let before = block.capacity();
            if block.len() < within + take {
                block.resize(within + take, 0);
            }
            block[within..within + take].copy_from_slice(&data[(pos - offset) as usize..][..take]);
            self.dirty_bytes = self.dirty_bytes + block.capacity() - before;
            pos += take as u64;
        }
        let state = self.files.get_mut(&ino).ok_or(FsError::NotFound)?;
        state.size = state.size.max(end);
        state.mtime = now_ns();
        state.changed = true;
        if self.dirty_bytes > self.opts.dirty_limit {
            self.flush_inode(ino)?;
            self.maybe_commit()?;
        }
        Ok(data.len())
    }

    fn truncate(&mut self, ino: u64, size: u64, mtime: i64) -> FsResult<()> {
        let bs = self.block_size();
        let old_size = self.state(ino)?.size;
        self.mark_changed();
        if size < old_size {
            let keep = size.div_ceil(bs);
            let state = self.files.get_mut(&ino).ok_or(FsError::NotFound)?;
            let dropped = state.dirty.split_off(&keep);
            self.dirty_bytes -= dropped.values().map(|b| b.capacity()).sum::<usize>();
            let within = (size % bs) as usize;
            if within != 0 {
                // Cut the block holding the new end, so the bytes past it read as zeros if the
                // file grows again later.
                let index = size / bs;
                if !self.files.get(&ino).is_some_and(|s| s.dirty.contains_key(&index)) {
                    let base = self.stored_block(ino, index)?.map(|b| b.as_ref().clone()).unwrap_or_default();
                    self.dirty_bytes += base.capacity();
                    self.state(ino)?.dirty.insert(index, base);
                }
                if let Some(block) = self.files.get_mut(&ino).and_then(|s| s.dirty.get_mut(&index)) {
                    block.truncate(within);
                }
            }
        }
        let state = self.files.get_mut(&ino).ok_or(FsError::NotFound)?;
        state.size = size;
        state.mtime = mtime;
        state.changed = true;
        self.flush_inode(ino)?;
        if self.files.get(&ino).is_some_and(|s| s.handles == 0) {
            self.files.remove(&ino);
        }
        Ok(())
    }

    /// Store one block and return its hash, reusing an identical block if the store has one.
    fn put_block(&mut self, data: Vec<u8>) -> Result<Hash> {
        let hash = slimmy_compression::hash(&data);
        if index::chunk_location(&self.db, &hash)?.is_none() {
            let (codec, packed) = slimmy_compression::compress(&self.opts.compression, &data)?;
            let header = crate::format::ChunkHeader { codec, ulen: data.len() as u32, clen: packed.len() as u32, hash };
            self.mark_unsynced();
            let (seg, off) = self.seg.append(&header, &packed)?;
            index::insert_chunk(&self.db, &hash, seg, off, header.clen, header.ulen)?;
        }
        self.cache.insert(hash, Arc::new(data));
        Ok(hash)
    }

    /// Compress and append the pending writes of one file, then record its new block map.
    pub fn flush_inode(&mut self, ino: u64) -> FsResult<()> {
        let bs = self.block_size();
        let Some(state) = self.files.get_mut(&ino) else { return Ok(()) };
        if state.dirty.is_empty() && !state.changed {
            return Ok(());
        }
        let dirty = std::mem::take(&mut state.dirty);
        let (size, mtime) = (state.size, state.mtime);
        state.changed = false;
        self.dirty_bytes -= dirty.values().map(|b| b.capacity()).sum::<usize>();
        let mut blocks = Vec::with_capacity(dirty.len());
        for (index, mut data) in dirty {
            let start = index * bs;
            if start >= size {
                continue;
            }
            // The last block ends with the file; any other block is padded to full length.
            data.resize(bs.min(size - start) as usize, 0);
            if data.iter().all(|b| *b == 0) {
                blocks.push((index, String::new()));
            } else {
                blocks.push((index, hex(&self.put_block(data)?)));
            }
        }
        if blocks.is_empty() {
            self.record(Op::Ex { ino, size, mt: mtime, b: Vec::new() })?;
        }
        for part in blocks.chunks(4096) {
            self.record(Op::Ex { ino, size, mt: mtime, b: part.to_vec() })?;
        }
        Ok(())
    }

    /// Flush one file and make it durable (`fsync`).
    pub fn fsync(&mut self, ino: u64) -> FsResult<()> {
        self.flush_inode(ino)?;
        Ok(self.sync_appended()?)
    }
}

fn current_gid() -> u32 {
    #[cfg(unix)]
    {
        // SAFETY: getgid has no preconditions and cannot fail.
        unsafe { libc::getgid() }
    }
    #[cfg(not(unix))]
    {
        0
    }
}
