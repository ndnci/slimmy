//! The `fuser::Filesystem` implementation over a [`Store`].

use fuser::{
    AccessFlags, Config, Errno, FileAttr, FileHandle, FileType, FopenFlags, Generation, INodeNo, InitFlags, KernelConfig, LockOwner, MountOption,
    OpenFlags, Owner, RenameFlags, ReplyAttr, ReplyCreate, ReplyData, ReplyDirectory, ReplyDirectoryPlus, ReplyEmpty, ReplyEntry, ReplyOpen,
    ReplyStatfs, ReplyWrite, ReplyXattr, Request, Session, TimeOrNow, WriteFlags,
};
use slimmy_core::Result;
use slimmy_storage::format::{Kind, ROOT_INO};
use slimmy_storage::shared::SharedStore;
use slimmy_storage::store::{SetAttr, now_ns};
use slimmy_storage::{Attr, FsError, Store};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Every change goes through the kernel, which invalidates its own caches, so attributes can be
/// cached for a long time.
const TTL: Duration = Duration::from_secs(60);
const GENERATION: Generation = Generation(0);
/// The inode number the kernel gives the root of every mount.
const FUSE_ROOT: u64 = 1;

#[derive(Debug, Clone, Copy)]
pub struct MountSettings {
    /// Let the kernel batch small writes before handing them over.
    pub writeback_cache: bool,
    /// Seconds between background syncs. Bounds how much un-fsynced work a crash can lose.
    pub sync_interval_secs: u64,
    pub read_only: bool,
}

impl Default for MountSettings {
    fn default() -> Self {
        MountSettings { writeback_cache: true, sync_interval_secs: 5, read_only: false }
    }
}

type DirListing = Arc<Vec<(Vec<u8>, u64, Kind)>>;

pub struct SlimFs {
    store: SharedStore,
    /// The directory of the store this mount shows as its root: the store's own root, or a
    /// member's directory when one process serves several folders from one store.
    root: u64,
    /// This mount is the store's only user: it makes the store durable in the background and
    /// closes it when it is unmounted. Otherwise the process serving the store does both.
    owns_store: bool,
    dirs: Mutex<HashMap<u64, DirListing>>,
    next_handle: AtomicU64,
    settings: MountSettings,
    signal: Arc<SyncSignal>,
    block_size: u32,
    /// Bytes written through this mount since it was made.
    pub(crate) written: Arc<AtomicU64>,
    /// The store's entry count for statfs, and when it was taken: file managers and `df` ask
    /// often, and the answer only has to be roughly right.
    entries: Mutex<Option<(std::time::Instant, u64)>>,
}

/// How long a counted number of entries is reused by statfs.
const ENTRIES_FRESH: Duration = Duration::from_secs(30);

fn errno(e: &FsError) -> Errno {
    if let FsError::Other(inner) = e {
        tracing::error!(error = %inner, "store operation failed");
    }
    Errno::from_i32(e.errno())
}

fn time(ns: i64) -> SystemTime {
    if ns >= 0 { UNIX_EPOCH + Duration::from_nanos(ns as u64) } else { UNIX_EPOCH - Duration::from_nanos(ns.unsigned_abs()) }
}

fn to_ns(t: SystemTime) -> i64 {
    match t.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i64,
        Err(e) => -(e.duration().as_nanos() as i64),
    }
}

fn file_type(kind: Kind) -> FileType {
    match kind {
        Kind::File => FileType::RegularFile,
        Kind::Dir => FileType::Directory,
        Kind::Symlink => FileType::Symlink,
        Kind::Char => FileType::CharDevice,
        Kind::Block => FileType::BlockDevice,
        Kind::Fifo => FileType::NamedPipe,
        Kind::Socket => FileType::Socket,
    }
}

impl SlimFs {
    pub fn new(store: Store, settings: MountSettings) -> SlimFs {
        let block_size = store.block_size() as u32;
        SlimFs::with_root(SharedStore::new(store), ROOT_INO, true, block_size, settings)
    }

    /// A mount of the member directory `root` of a store served by a process that serves
    /// other members too.
    pub fn member(store: SharedStore, root: u64, block_size: u32, settings: MountSettings) -> SlimFs {
        SlimFs::with_root(store, root, false, block_size, settings)
    }

    fn with_root(store: SharedStore, root: u64, owns_store: bool, block_size: u32, settings: MountSettings) -> SlimFs {
        SlimFs {
            store,
            root,
            owns_store,
            dirs: Mutex::new(HashMap::new()),
            next_handle: AtomicU64::new(1),
            settings,
            signal: Arc::default(),
            block_size,
            written: Arc::default(),
            entries: Mutex::new(None),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Store>> {
        self.store.lock()
    }

    /// The store inode of a kernel inode. The kernel calls the mount's root 1; every other
    /// number is the store's own. The store's root is never reachable from a member's mount:
    /// no reply ever names it (see [`SlimFs::k`]).
    fn s(&self, ino: INodeNo) -> u64 {
        if ino.0 == FUSE_ROOT { self.root } else { ino.0 }
    }

    /// The kernel inode of a store inode: the inverse of [`SlimFs::s`]. The store's own root,
    /// which a member's directory has as its parent, is shown as the mount's root.
    fn k(&self, ino: u64) -> INodeNo {
        if ino == self.root || ino == ROOT_INO { INodeNo(FUSE_ROOT) } else { INodeNo(ino) }
    }

    fn attr(&self, a: &Attr) -> FileAttr {
        FileAttr {
            ino: self.k(a.ino),
            size: a.size,
            blocks: a.size.div_ceil(512),
            atime: time(a.atime),
            mtime: time(a.mtime),
            ctime: time(a.ctime),
            crtime: time(a.ctime),
            kind: file_type(a.kind),
            perm: (a.mode & 0o7777) as u16,
            nlink: a.nlink.max(1),
            uid: a.uid,
            gid: a.gid,
            rdev: a.rdev,
            blksize: self.block_size,
            flags: 0,
        }
    }

    /// Group and mode of a new entry: a set-group-ID directory passes its group on, and the bit
    /// itself to new directories.
    fn inherit(store: &Store, parent: u64, owner: Owner, mode: u32, is_dir: bool) -> (u32, u32) {
        match store.getattr(parent) {
            Ok(p) if p.mode & 0o2000 != 0 => (p.gid, if is_dir { mode | 0o2000 } else { mode }),
            _ => (owner.gid, mode),
        }
    }
}

/// Wakes the sync thread: something changed, or it must stop.
#[derive(Default)]
pub(crate) struct SyncSignal {
    /// (changed, stopping)
    state: Mutex<(bool, bool)>,
    woken: Condvar,
}

impl SyncSignal {
    fn set(&self, update: impl FnOnce(&mut (bool, bool))) {
        update(&mut self.state.lock().unwrap_or_else(|e| e.into_inner()));
        self.woken.notify_all();
    }

    pub(crate) fn stop(&self) {
        self.set(|s| s.1 = true);
    }

    /// Sleep until something changes. False when stopping.
    fn wait_for_change(&self) -> bool {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut state = self.woken.wait_while(state, |(changed, stopping)| !*changed && !*stopping).unwrap_or_else(|e| e.into_inner());
        state.0 = false;
        !state.1
    }

    /// Sleep for `time` whatever changes. False when stopping.
    fn pause(&self, time: Duration) -> bool {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let (state, _) = self.woken.wait_timeout_while(state, time, |(_, stopping)| !*stopping).unwrap_or_else(|e| e.into_inner());
        !state.1
    }
}

/// Start the thread that makes `store` durable at most `every_secs` seconds after a change (and
/// lets it do its small upkeep in between) until `signal` says to stop or the store is closed.
/// It sleeps, without a single wake-up, while nothing changes.
pub(crate) fn spawn_sync(store: SharedStore, signal: Arc<SyncSignal>, every_secs: u64) {
    const TICK: Duration = Duration::from_millis(250);
    let ticks = every_secs.max(1) * 4;
    let wake = signal.clone();
    let _ = store.with(|s| s.on_change(Box::new(move || wake.set(|state| state.0 = true))));
    let spawned = std::thread::Builder::new().name("slimmy-sync".into()).spawn(move || {
        let mut retry = false;
        while retry || signal.wait_for_change() {
            for tick in 1..=ticks {
                if !signal.pause(TICK) {
                    return;
                }
                let Ok(result) = store.with(|s| if tick == ticks { s.sync() } else { s.tick() }) else { return };
                if let Err(e) = &result {
                    tracing::error!(error = %e, "background sync failed");
                }
                retry = result.is_err();
            }
        }
    });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "could not start the sync thread");
    }
}

/// Run a store operation and reply with its error on failure.
macro_rules! with_store {
    ($self:ident, $reply:ident, |$store:ident| $body:expr) => {{
        let mut guard = $self.lock();
        let Some($store) = guard.as_mut() else {
            $reply.error(Errno::EIO);
            return;
        };
        match $body {
            Ok(value) => value,
            Err(e) => {
                $reply.error(errno(&e));
                return;
            }
        }
    }};
}

impl fuser::Filesystem for SlimFs {
    fn init(&mut self, _req: &Request, config: &mut KernelConfig) -> std::io::Result<()> {
        let _ = config.set_max_write(1 << 20);
        let _ = config.set_max_readahead(1 << 20);
        let mut wanted = InitFlags::FUSE_BIG_WRITES | InitFlags::FUSE_DO_READDIRPLUS | InitFlags::FUSE_READDIRPLUS_AUTO | InitFlags::FUSE_ASYNC_READ;
        if self.settings.writeback_cache {
            wanted |= InitFlags::FUSE_WRITEBACK_CACHE;
        }
        // Capabilities the kernel does not offer are simply left out.
        if let Err(unsupported) = config.add_capabilities(wanted) {
            let _ = config.add_capabilities(wanted & !unsupported);
        }
        if self.owns_store {
            spawn_sync(self.store.clone(), self.signal.clone(), self.settings.sync_interval_secs);
        }
        Ok(())
    }

    fn destroy(&mut self) {
        if !self.owns_store {
            return;
        }
        self.signal.stop();
        if let Some(store) = self.lock().take()
            && let Err(e) = store.close()
        {
            tracing::error!(error = %e, "closing the store failed");
        }
    }

    fn lookup(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEntry) {
        let attr = with_store!(self, reply, |store| store.lookup(self.s(parent), name.as_bytes()));
        reply.entry(&TTL, &self.attr(&attr), GENERATION);
    }

    fn getattr(&self, _req: &Request, ino: INodeNo, _fh: Option<FileHandle>, reply: ReplyAttr) {
        let attr = with_store!(self, reply, |store| store.getattr(self.s(ino)));
        reply.attr(&TTL, &self.attr(&attr));
    }

    fn setattr(
        &self,
        _req: &Request,
        ino: INodeNo,
        mode: Option<u32>,
        uid: Option<u32>,
        gid: Option<u32>,
        size: Option<u64>,
        atime: Option<TimeOrNow>,
        mtime: Option<TimeOrNow>,
        _ctime: Option<SystemTime>,
        _fh: Option<FileHandle>,
        _crtime: Option<SystemTime>,
        _chgtime: Option<SystemTime>,
        _bkuptime: Option<SystemTime>,
        _flags: Option<fuser::BsdFileFlags>,
        kill_suid_gid: bool,
        reply: ReplyAttr,
    ) {
        let resolve = |t: TimeOrNow| match t {
            TimeOrNow::SpecificTime(t) => to_ns(t),
            TimeOrNow::Now => now_ns(),
        };
        let attr = with_store!(self, reply, |store| {
            let mut mode = mode;
            // Truncating or changing the owner of a set-user-ID file drops the privilege bits.
            if mode.is_none()
                && (kill_suid_gid || uid.is_some() || gid.is_some())
                && let Ok(current) = store.getattr(self.s(ino))
                && current.kind == Kind::File
                && current.mode & 0o6000 != 0
            {
                mode = Some(current.mode & !0o6000);
            }
            store.setattr(self.s(ino), SetAttr { mode, uid, gid, size, atime: atime.map(resolve), mtime: mtime.map(resolve) })
        });
        reply.attr(&TTL, &self.attr(&attr));
    }

    fn readlink(&self, _req: &Request, ino: INodeNo, reply: ReplyData) {
        let target = with_store!(self, reply, |store| store.readlink(self.s(ino)));
        reply.data(&target);
    }

    fn mknod(&self, _req: &Request, parent: INodeNo, name: &OsStr, mode: u32, _umask: u32, rdev: u32, owner: Owner, reply: ReplyEntry) {
        let kind = match mode & libc::S_IFMT {
            libc::S_IFREG => Kind::File,
            libc::S_IFIFO => Kind::Fifo,
            libc::S_IFSOCK => Kind::Socket,
            libc::S_IFCHR => Kind::Char,
            libc::S_IFBLK => Kind::Block,
            _ => {
                reply.error(Errno::EINVAL);
                return;
            }
        };
        let attr = with_store!(self, reply, |store| {
            let (gid, mode) = Self::inherit(store, self.s(parent), owner, mode, false);
            store.mknod(self.s(parent), name.as_bytes(), kind, mode, owner.uid, gid, rdev, None)
        });
        reply.entry(&TTL, &self.attr(&attr), GENERATION);
    }

    fn mkdir(&self, _req: &Request, parent: INodeNo, name: &OsStr, mode: u32, _umask: u32, owner: Owner, reply: ReplyEntry) {
        let attr = with_store!(self, reply, |store| {
            let (gid, mode) = Self::inherit(store, self.s(parent), owner, mode, true);
            store.mknod(self.s(parent), name.as_bytes(), Kind::Dir, mode, owner.uid, gid, 0, None)
        });
        reply.entry(&TTL, &self.attr(&attr), GENERATION);
    }

    fn unlink(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.unlink(self.s(parent), name.as_bytes()));
        reply.ok();
    }

    fn rmdir(&self, _req: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.rmdir(self.s(parent), name.as_bytes()));
        reply.ok();
    }

    fn symlink(&self, _req: &Request, parent: INodeNo, link_name: &OsStr, target: &Path, owner: Owner, reply: ReplyEntry) {
        let attr = with_store!(self, reply, |store| {
            let (gid, _) = Self::inherit(store, self.s(parent), owner, 0, false);
            store.mknod(self.s(parent), link_name.as_bytes(), Kind::Symlink, 0o777, owner.uid, gid, 0, Some(target.as_os_str().as_bytes()))
        });
        reply.entry(&TTL, &self.attr(&attr), GENERATION);
    }

    fn rename(
        &self,
        _req: &Request,
        parent: INodeNo,
        name: &OsStr,
        newparent: INodeNo,
        newname: &OsStr,
        flags: RenameFlags,
        _owner: Option<Owner>,
        reply: ReplyEmpty,
    ) {
        let no_replace = flags.contains(RenameFlags::RENAME_NOREPLACE);
        let exchange = flags.contains(RenameFlags::RENAME_EXCHANGE);
        if flags.contains(RenameFlags::RENAME_WHITEOUT) || (no_replace && exchange) {
            reply.error(Errno::EINVAL);
            return;
        }
        with_store!(self, reply, |store| store.rename(self.s(parent), name.as_bytes(), self.s(newparent), newname.as_bytes(), no_replace, exchange));
        reply.ok();
    }

    fn link(&self, _req: &Request, ino: INodeNo, newparent: INodeNo, newname: &OsStr, reply: ReplyEntry) {
        let attr = with_store!(self, reply, |store| store.link(self.s(ino), self.s(newparent), newname.as_bytes()));
        reply.entry(&TTL, &self.attr(&attr), GENERATION);
    }

    fn open(&self, _req: &Request, ino: INodeNo, _flags: OpenFlags, _kill_suid_gid: bool, reply: ReplyOpen) {
        with_store!(self, reply, |store| store.open_file(self.s(ino)));
        let handle = self.next_handle.fetch_add(1, Ordering::Relaxed);
        reply.opened(FileHandle(handle), FopenFlags::FOPEN_KEEP_CACHE);
    }

    fn create(
        &self,
        _req: &Request,
        parent: INodeNo,
        name: &OsStr,
        mode: u32,
        _umask: u32,
        _flags: i32,
        _kill: bool,
        owner: Owner,
        reply: ReplyCreate,
    ) {
        let attr = with_store!(self, reply, |store| {
            let (gid, mode) = Self::inherit(store, self.s(parent), owner, mode, false);
            store.mknod(self.s(parent), name.as_bytes(), Kind::File, mode, owner.uid, gid, 0, None).and_then(|attr| {
                store.open_file(attr.ino)?;
                Ok(attr)
            })
        });
        let handle = self.next_handle.fetch_add(1, Ordering::Relaxed);
        reply.created(&TTL, &self.attr(&attr), GENERATION, FileHandle(handle), FopenFlags::empty());
    }

    fn read(
        &self,
        _req: &Request,
        ino: INodeNo,
        _fh: FileHandle,
        offset: u64,
        size: u32,
        _flags: OpenFlags,
        _lock: Option<LockOwner>,
        reply: ReplyData,
    ) {
        let data = with_store!(self, reply, |store| store.read(self.s(ino), offset, size as usize));
        reply.data(&data);
    }

    fn write(
        &self,
        _req: &Request,
        ino: INodeNo,
        _fh: FileHandle,
        offset: u64,
        data: &[u8],
        write_flags: WriteFlags,
        _flags: OpenFlags,
        _lock: Option<LockOwner>,
        reply: ReplyWrite,
    ) {
        let written = with_store!(self, reply, |store| {
            if write_flags.contains(WriteFlags::FUSE_WRITE_KILL_SUIDGID)
                && let Ok(current) = store.getattr(self.s(ino))
                && current.mode & 0o6000 != 0
            {
                let _ = store.setattr(self.s(ino), SetAttr { mode: Some(current.mode & !0o6000), ..Default::default() });
            }
            store.write(self.s(ino), offset, data)
        });
        self.written.fetch_add(written as u64, Ordering::Relaxed);
        reply.written(written as u32);
    }

    fn flush(&self, _req: &Request, _ino: INodeNo, _fh: FileHandle, _lock: LockOwner, reply: ReplyEmpty) {
        // close() promises nothing about durability; the data is compressed and appended when the
        // last handle is released, or sooner if memory fills up.
        reply.ok();
    }

    fn release(&self, _req: &Request, ino: INodeNo, _fh: FileHandle, _flags: OpenFlags, _lock: Option<LockOwner>, _flush: bool, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.release(self.s(ino)));
        reply.ok();
    }

    fn fsync(&self, _req: &Request, ino: INodeNo, _fh: FileHandle, _datasync: bool, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.fsync(self.s(ino)));
        reply.ok();
    }

    fn opendir(&self, _req: &Request, ino: INodeNo, _flags: OpenFlags, reply: ReplyOpen) {
        let entries = with_store!(self, reply, |store| store.list(self.s(ino)));
        let handle = self.next_handle.fetch_add(1, Ordering::Relaxed);
        self.dirs.lock().unwrap_or_else(|e| e.into_inner()).insert(handle, Arc::new(entries));
        reply.opened(FileHandle(handle), FopenFlags::empty());
    }

    fn readdir(&self, _req: &Request, ino: INodeNo, fh: FileHandle, offset: u64, mut reply: ReplyDirectory) {
        let Some(entries) = self.dirs.lock().unwrap_or_else(|e| e.into_inner()).get(&fh.0).cloned() else {
            reply.error(Errno::EBADF);
            return;
        };
        // Offsets 1 and 2 are "." and ".."; entry `i` of the snapshot has offset `i + 3`.
        if offset < 1 && reply.add(ino, 1, FileType::Directory, ".") {
            reply.ok();
            return;
        }
        if offset < 2 && reply.add(ino, 2, FileType::Directory, "..") {
            reply.ok();
            return;
        }
        for (i, (name, child, kind)) in entries.iter().enumerate().skip(offset.saturating_sub(2) as usize) {
            if reply.add(self.k(*child), i as u64 + 3, file_type(*kind), OsStr::from_bytes(name)) {
                break;
            }
        }
        reply.ok();
    }

    fn readdirplus(&self, _req: &Request, ino: INodeNo, fh: FileHandle, offset: u64, mut reply: ReplyDirectoryPlus) {
        let Some(entries) = self.dirs.lock().unwrap_or_else(|e| e.into_inner()).get(&fh.0).cloned() else {
            reply.error(Errno::EBADF);
            return;
        };
        let guard = self.lock();
        let Some(store) = guard.as_ref() else {
            reply.error(Errno::EIO);
            return;
        };
        let own = match store.getattr(self.s(ino)) {
            Ok(attr) => self.attr(&attr),
            Err(e) => {
                reply.error(errno(&e));
                return;
            }
        };
        if offset < 1 && reply.add(ino, 1, ".", &TTL, &own, GENERATION) {
            reply.ok();
            return;
        }
        if offset < 2 && reply.add(ino, 2, "..", &TTL, &own, GENERATION) {
            reply.ok();
            return;
        }
        for (i, (name, child, _)) in entries.iter().enumerate().skip(offset.saturating_sub(2) as usize) {
            // An entry deleted since the directory was opened is simply skipped.
            let Ok(attr) = store.getattr(*child) else { continue };
            if reply.add(self.k(*child), i as u64 + 3, OsStr::from_bytes(name), &TTL, &self.attr(&attr), GENERATION) {
                break;
            }
        }
        reply.ok();
    }

    fn releasedir(&self, _req: &Request, _ino: INodeNo, fh: FileHandle, _flags: OpenFlags, reply: ReplyEmpty) {
        self.dirs.lock().unwrap_or_else(|e| e.into_inner()).remove(&fh.0);
        reply.ok();
    }

    fn fsyncdir(&self, _req: &Request, _ino: INodeNo, _fh: FileHandle, _datasync: bool, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.sync().map_err(FsError::from));
        reply.ok();
    }

    fn statfs(&self, _req: &Request, _ino: INodeNo, reply: ReplyStatfs) {
        // Free space is that of the filesystem holding the store.
        let cached = self.entries.lock().unwrap_or_else(|e| e.into_inner()).filter(|(at, _)| at.elapsed() < ENTRIES_FRESH);
        let (dir, files) = {
            let guard = self.lock();
            let Some(store) = guard.as_ref() else {
                reply.error(Errno::EIO);
                return;
            };
            let files = match cached {
                Some((_, n)) => n,
                None => {
                    let n = store.entry_count().unwrap_or(0);
                    *self.entries.lock().unwrap_or_else(|e| e.into_inner()) = Some((std::time::Instant::now(), n));
                    n
                }
            };
            (store.dir().to_path_buf(), files)
        };
        let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
            reply.error(Errno::EIO);
            return;
        };
        // SAFETY: a plain C structure of integers, for which all-zero bytes are a valid value.
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: the path is NUL-terminated and `st` is a writable statvfs structure.
        if unsafe { libc::statvfs(c.as_ptr(), &mut st) } != 0 {
            reply.error(Errno::EIO);
            return;
        }
        reply.statfs(st.f_blocks, st.f_bfree, st.f_bavail, files + st.f_ffree, st.f_ffree, st.f_bsize as u32, 255, st.f_frsize as u32);
    }

    fn setxattr(&self, _req: &Request, ino: INodeNo, name: &OsStr, value: &[u8], flags: i32, _position: u32, reply: ReplyEmpty) {
        let (create, replace) = (flags & libc::XATTR_CREATE != 0, flags & libc::XATTR_REPLACE != 0);
        with_store!(self, reply, |store| store.setxattr(self.s(ino), name.as_bytes(), value, create, replace));
        reply.ok();
    }

    fn getxattr(&self, _req: &Request, ino: INodeNo, name: &OsStr, size: u32, reply: ReplyXattr) {
        let value = with_store!(self, reply, |store| store.getxattr(self.s(ino), name.as_bytes()));
        if size == 0 {
            reply.size(value.len() as u32);
        } else if value.len() > size as usize {
            reply.error(Errno::ERANGE);
        } else {
            reply.data(&value);
        }
    }

    fn listxattr(&self, _req: &Request, ino: INodeNo, size: u32, reply: ReplyXattr) {
        let names = with_store!(self, reply, |store| store.listxattr(self.s(ino)));
        let mut joined = Vec::new();
        for name in names {
            joined.extend_from_slice(&name);
            joined.push(0);
        }
        if size == 0 {
            reply.size(joined.len() as u32);
        } else if joined.len() > size as usize {
            reply.error(Errno::ERANGE);
        } else {
            reply.data(&joined);
        }
    }

    fn removexattr(&self, _req: &Request, ino: INodeNo, name: &OsStr, reply: ReplyEmpty) {
        with_store!(self, reply, |store| store.removexattr(self.s(ino), name.as_bytes()));
        reply.ok();
    }

    fn access(&self, _req: &Request, ino: INodeNo, _mask: AccessFlags, reply: ReplyEmpty) {
        // Permission checks are done by the kernel (`default_permissions`).
        with_store!(self, reply, |store| store.getattr(self.s(ino)));
        reply.ok();
    }

    fn fallocate(&self, _req: &Request, ino: INodeNo, _fh: FileHandle, offset: u64, length: u64, mode: i32, reply: ReplyEmpty) {
        // Blocks are allocated when written, so only the size-extending form means anything.
        if mode != 0 {
            reply.error(Errno::from_i32(libc::EOPNOTSUPP));
            return;
        }
        let end = offset.saturating_add(length);
        with_store!(self, reply, |store| store.getattr(self.s(ino)).and_then(|current| {
            if end > current.size { store.setattr(self.s(ino), SetAttr { size: Some(end), ..Default::default() }).map(|_| ()) } else { Ok(()) }
        }));
        reply.ok();
    }
}

/// Keeps the directory *underneath* a mount closed to everyone (mode 000).
///
/// A managed directory whose filesystem is not mounted must never look like an empty copy of
/// itself: a build tool would happily start filling it, and that data would vanish behind the
/// mount later. With the placeholder sealed, anything that touches the path while the mount is
/// down gets "permission denied" instead.
///
/// `fusermount3` needs the mount point to be writable by its owner, so the guard opens it up
/// for the instant of the mount and seals it again, through a descriptor that keeps pointing
/// at the underlying directory once the mount covers the path.
pub struct MountGuard {
    dir: std::fs::File,
}

impl MountGuard {
    /// Unseal `mount_point` for mounting. It must be an empty directory owned by the caller.
    pub fn open(mount_point: &Path) -> Result<MountGuard> {
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
        let at = |e| slimmy_core::Error::io(mount_point.display().to_string(), e);
        let before = std::fs::symlink_metadata(mount_point).map_err(at)?;
        if !before.is_dir() || before.uid() != slimmy_platform::current_uid() {
            return Err(slimmy_core::Error::Refused(format!("{} is not a directory owned by this user", mount_point.display())));
        }
        std::fs::set_permissions(mount_point, std::fs::Permissions::from_mode(0o700)).map_err(at)?;
        let dir = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(mount_point).map_err(at)?;
        let guard = MountGuard { dir };
        // The path could have been swapped between the check and the open.
        let opened = guard.dir.metadata().map_err(at)?;
        if (opened.dev(), opened.ino()) != (before.dev(), before.ino()) {
            return Err(slimmy_core::Error::Refused(format!("{} changed while it was being prepared", mount_point.display())));
        }
        let mut entries = std::fs::read_dir(mount_point).map_err(at)?;
        if entries.next().is_some() {
            return Err(slimmy_core::Error::Refused(format!("{} is not empty; mounting there would hide its content", mount_point.display())));
        }
        Ok(guard)
    }
}

impl Drop for MountGuard {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        if let Err(e) = self.dir.set_permissions(std::fs::Permissions::from_mode(0o000)) {
            tracing::error!(error = %e, "could not seal the directory under the mount");
        }
    }
}

/// Mount `store` at `mount_point` and serve it until it is unmounted or the process receives a
/// termination signal. The store is synced and closed cleanly before this returns.
///
/// With a `guard`, the directory under the mount is sealed as soon as the mount attempt is
/// over, whether it succeeded or not.
pub fn serve(store: Store, mount_point: &Path, settings: MountSettings, guard: Option<MountGuard>) -> Result<()> {
    let config = mount_config(settings);
    let store_dir = store.dir().to_path_buf();
    let fs = SlimFs::new(store, settings);
    let (shared, written) = (fs.store.clone(), fs.written.clone());
    let session = Session::new(fs, mount_point, &config);
    drop(guard);
    let mut session = session.map_err(|e| slimmy_core::Error::io(format!("mounting {}", mount_point.display()), e))?;
    if !settings.read_only {
        crate::group::listen_alone(shared, store_dir, written);
    }
    let unmounter = Mutex::new(session.unmount_callable());
    let handler = ctrlc::set_handler(move || {
        if let Ok(mut unmounter) = unmounter.lock() {
            let _ = unmounter.unmount();
        }
    });
    if let Err(e) = handler {
        tracing::warn!(error = %e, "no signal handler; unmount with fusermount3 -u");
    }
    session.run().map_err(|e| slimmy_core::Error::io("FUSE session", e))
}

/// The options of every Slimmy mount.
pub(crate) fn mount_config(settings: MountSettings) -> Config {
    let mut config = Config::default();
    config.mount_options = vec![
        // "none" as the source marks the mount as internal for file managers (GIO lists every
        // other user mount under the home folder as a drive in the sidebar); Slimmy recognizes
        // its mounts by the type, fuse.slimmy, which the subtype sets. `x-gvfs-hide` is no
        // option: fusermount3 fails the mount when it cannot record it.
        MountOption::FSName("none".into()),
        MountOption::Subtype("slimmy".into()),
        MountOption::DefaultPermissions,
        MountOption::NoAtime,
        MountOption::NoDev,
        if settings.read_only { MountOption::RO } else { MountOption::RW },
    ];
    config
}
