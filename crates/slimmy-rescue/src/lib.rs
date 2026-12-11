//! Getting files out of a Slimmy store without Slimmy.
//!
//! This crate reads a store the way `docs/reference/store-format.md` describes it, and nothing
//! more: the `FORMAT` file, the metadata log and the segments. It never opens the SQLite index,
//! never talks to the daemon and never writes inside a store, so it keeps working when
//! everything else is broken or uninstalled.
//!
//! * The file tree is rebuilt by replaying the log, up to its first damaged record.
//! * Block locations are found by scanning every segment, since the index that normally holds
//!   them may be gone.
//! * Every block is checked against its BLAKE3 hash before it is written out. A block that is
//!   missing or fails its check leaves zeros in its place, and the file is reported as damaged
//!   instead of stopping the whole extraction.

use serde::{Deserialize, Serialize};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use slimmy_storage::format::{Hash, Kind, Params, ROOT_INO, numbered, seg_dir, seg_path};
use slimmy_storage::log::{self, LogEnd};
use slimmy_storage::segment::{self, SegmentReader};
use slimmy_storage::tree::{MemTree, Node};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Name of the file, in a container, that says where the store belongs.
pub const ORIGIN_FILE: &str = "ORIGIN.json";
/// Present in a container while an operation on it is unfinished.
pub const JOURNAL_FILE: &str = "JOURNAL.json";
/// The store proper, inside its container.
pub const STORE_DIR: &str = "store";
/// In the container of a store shared by several folders (the worktrees of one repository),
/// one directory per folder, holding its `ORIGIN.json`. The folder's files are below the
/// top-level directory of the same name in the store.
pub const MEMBERS_DIR: &str = "members";

/// The part of `ORIGIN.json` the rescue tool shows. Unknown fields are ignored, so a newer
/// Slimmy can add some without breaking this reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub id: String,
    /// The directory the store was serving.
    pub path: PathBuf,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub files: u64,
    #[serde(default)]
    pub logical_bytes: u64,
}

/// A store and, when it has one, the container around it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Located {
    /// The store directory (the one holding `FORMAT`).
    pub store: PathBuf,
    /// The container (holding `ORIGIN.json` and `store/`), when there is one.
    pub container: Option<PathBuf>,
    pub origin: Option<Origin>,
    /// For a shared store, the folders it serves: each one is the top-level directory named
    /// by its `id` in the store.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Origin>,
    /// `"<operation> <stage>"` of an unfinished operation, as the journal records it.
    pub interrupted: Option<String>,
}

fn read_origin(container: &Path) -> Option<Origin> {
    let text = std::fs::read(container.join(ORIGIN_FILE)).ok()?;
    serde_json::from_slice(&text).ok()
}

fn read_journal(container: &Path) -> Option<String> {
    let text = std::fs::read(container.join(JOURNAL_FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let field = |name: &str| value.get(name).and_then(|v| v.as_str()).unwrap_or("?").to_string();
    Some(format!("{} {}", field("operation"), field("stage")))
}

fn read_members(container: &Path) -> Vec<Origin> {
    let Ok(entries) = std::fs::read_dir(container.join(MEMBERS_DIR)) else { return Vec::new() };
    let mut members: Vec<Origin> = entries.flatten().filter_map(|entry| read_origin(&entry.path())).collect();
    members.sort_by(|a, b| a.path.cmp(&b.path));
    members
}

/// Accept either a store directory or a container, and describe it.
pub fn locate(path: &Path) -> Result<Located> {
    let (store, container) = if path.join("FORMAT").is_file() {
        let parent = path.parent().filter(|p| p.join(ORIGIN_FILE).is_file() || p.join(MEMBERS_DIR).is_dir()).map(Path::to_path_buf);
        (path.to_path_buf(), parent)
    } else if path.join(STORE_DIR).join("FORMAT").is_file() {
        (path.join(STORE_DIR), Some(path.to_path_buf()))
    } else {
        return Err(Error::NotFound(format!("no Slimmy store at {}", path.display())));
    };
    let origin = container.as_deref().and_then(read_origin);
    let members = container.as_deref().map(read_members).unwrap_or_default();
    let interrupted = container.as_deref().and_then(read_journal);
    Ok(Located { store, container, origin, members, interrupted })
}

/// Where Slimmy keeps containers for the current user: its data directory, and a
/// `.slimmy-<uid>/stores` directory at the root of each mounted volume.
pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = vec![slimmy_core::paths::data_dir().join("stores")];
    let uid = slimmy_platform::current_uid();
    for (mount_point, _) in slimmy_platform::volumes::all_mount_points() {
        let root = mount_point.join(format!(".slimmy-{uid}")).join("stores");
        if root.is_dir() && !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
}

/// Every store directly below `roots`, or a root that is itself a store or a container.
pub fn find(roots: &[PathBuf]) -> Vec<Located> {
    let mut out = Vec::new();
    for root in roots {
        if let Ok(found) = locate(root) {
            out.push(found);
            continue;
        }
        let Ok(entries) = std::fs::read_dir(root) else { continue };
        let mut dirs: Vec<PathBuf> = entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect();
        dirs.sort();
        out.extend(dirs.iter().filter_map(|dir| locate(dir).ok()));
    }
    out
}

/// Whether another process holds the store open (Slimmy's mount helper takes an exclusive
/// lock on `LOCK`). Opening the file read-only never creates it.
pub fn in_use(store: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let Ok(file) = std::fs::File::open(store.join("LOCK")) else { return false };
        // SAFETY: `file` is an open descriptor that lives until the end of this block.
        let locked = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) } != 0;
        if !locked {
            // SAFETY: as above; release the shared lock just taken.
            unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
        }
        locked
    }
    #[cfg(not(unix))]
    {
        let _ = store;
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SegmentInfo {
    pub id: u64,
    pub bytes: u64,
    pub blocks: u64,
    /// Bytes after the last complete block: a write cut short by a crash, or damage.
    pub unreadable_tail: u64,
    /// Set when the segment could not be opened at all.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub files: u64,
    pub dirs: u64,
    pub symlinks: u64,
    pub other: u64,
    /// Sum of the sizes of the files, each hard-linked file counted once.
    pub logical_bytes: u64,
    pub blocks_referenced: u64,
    /// Blocks the tree refers to that no segment holds.
    pub blocks_missing: u64,
}

/// A store read into memory: its tree and where each block is.
pub struct Snapshot {
    pub store: PathBuf,
    pub params: Params,
    pub tree: MemTree,
    pub log: LogEnd,
    pub log_files: usize,
    pub segments: Vec<SegmentInfo>,
    locations: HashMap<Hash, Vec<(u64, u64)>>,
    reader: SegmentReader,
}

/// A file whose content could not be fully recovered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Damaged {
    pub path: PathBuf,
    /// Blocks missing or failing their checksum; their range holds zeros.
    pub bad_blocks: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub files: u64,
    pub dirs: u64,
    pub symlinks: u64,
    pub hardlinks: u64,
    pub special: u64,
    pub bytes: u64,
    pub damaged: Vec<Damaged>,
    /// Things that could not be reproduced exactly (ownership needing privileges, devices).
    pub warnings: Vec<String>,
}

/// Called after each entry with the bytes handled so far.
pub type Progress<'a> = &'a mut dyn FnMut(u64, &Path);

/// Turn path components from the log into a relative path.
pub fn relative(components: &[Vec<u8>]) -> PathBuf {
    let mut path = PathBuf::new();
    for c in components {
        #[cfg(unix)]
        path.push(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(c));
        #[cfg(not(unix))]
        path.push(String::from_utf8_lossy(c).as_ref());
    }
    path
}

impl Snapshot {
    /// Read the store at `store` (a store directory, not a container). Never writes to it.
    pub fn open(store: &Path) -> Result<Snapshot> {
        let params = Params::read(store)?;
        let mut tree = MemTree::new(params.block_size as u64);
        let log = log::replay(store, |_, op| tree.apply(op).map(|_| true))?;
        if !tree.dirs.contains_key(&ROOT_INO) {
            return Err(Error::Integrity(format!("the metadata log of {} has no root directory", store.display())));
        }
        let log_files = numbered(&slimmy_storage::format::log_dir(store), "log")?.len();
        let mut segments = Vec::new();
        let mut locations: HashMap<Hash, Vec<(u64, u64)>> = HashMap::new();
        for id in numbered(&seg_dir(store), "seg")? {
            let path = seg_path(store, id);
            match segment::scan(&path, 0, false) {
                Ok(scan) => {
                    for (offset, header) in &scan.records {
                        locations.entry(header.hash).or_default().push((id, *offset));
                    }
                    segments.push(SegmentInfo {
                        id,
                        bytes: scan.file_len,
                        blocks: scan.records.len() as u64,
                        unreadable_tail: scan.file_len - scan.valid_end,
                        error: None,
                    });
                }
                Err(e) => segments.push(SegmentInfo { id, bytes: 0, blocks: 0, unreadable_tail: 0, error: Some(e.to_string()) }),
            }
        }
        Ok(Snapshot { store: store.to_path_buf(), params, tree, log, log_files, segments, locations, reader: SegmentReader::new(store) })
    }

    pub fn block_size(&self) -> u64 {
        self.params.block_size as u64
    }

    /// Every reachable entry, parents before children, the root first with an empty path.
    pub fn entries(&self) -> Vec<(Vec<Vec<u8>>, u64)> {
        self.tree.walk()
    }

    pub fn node(&self, ino: u64) -> Option<&Node> {
        self.tree.nodes.get(&ino)
    }

    pub fn summary(&self) -> Summary {
        let mut summary = Summary::default();
        let mut seen = BTreeSet::new();
        let mut hashes = BTreeSet::new();
        for (path, ino) in self.entries() {
            let Some(node) = self.node(ino) else { continue };
            match node.kind {
                Kind::Dir if path.is_empty() => {}
                Kind::Dir => summary.dirs += 1,
                Kind::Symlink => summary.symlinks += 1,
                Kind::File => {
                    summary.files += 1;
                    if seen.insert(ino) {
                        summary.logical_bytes += node.size;
                        hashes.extend(node.blocks.values().copied());
                    }
                }
                _ => summary.other += 1,
            }
        }
        summary.blocks_referenced = hashes.len() as u64;
        summary.blocks_missing = hashes.iter().filter(|h| !self.locations.contains_key(*h)).count() as u64;
        summary
    }

    /// Bytes the files below `only` (or all files) take once extracted, holes included.
    pub fn needed_bytes(&self, only: Option<&[Vec<u8>]>) -> u64 {
        let mut seen = BTreeSet::new();
        self.entries()
            .into_iter()
            .filter(|(path, _)| only.is_none_or(|prefix| path.starts_with(prefix)))
            .filter_map(|(_, ino)| self.node(ino).filter(|n| n.kind == Kind::File && seen.insert(ino)).map(|n| n.size))
            .sum()
    }

    /// One block, checked against its hash. Every copy found in the segments is tried.
    fn block(&mut self, hash: &Hash) -> Option<Vec<u8>> {
        let places = self.locations.get(hash)?.clone();
        for (seg, off) in places {
            if let Ok((header, data)) = self.reader.read(seg, off)
                && &header.hash == hash
            {
                return Some(data);
            }
        }
        None
    }

    /// Feed the content of file `ino` to `write(offset, bytes)`, block by block, skipping holes
    /// and unreadable blocks. Returns the number of unreadable blocks.
    pub fn read_file(&mut self, ino: u64, write: &mut dyn FnMut(u64, &[u8]) -> Result<()>) -> Result<u64> {
        let Some(node) = self.node(ino) else { return Err(Error::Integrity(format!("inode {ino} is missing"))) };
        let size = node.size;
        let blocks: Vec<(u64, Hash)> = node.blocks.iter().map(|(i, h)| (*i, *h)).collect();
        let bs = self.block_size();
        let mut bad = 0;
        for (index, hash) in blocks {
            let start = index * bs;
            if start >= size {
                break;
            }
            match self.block(&hash) {
                Some(data) => {
                    let len = (data.len() as u64).min(size - start).min(bs) as usize;
                    write(start, &data[..len])?;
                }
                None => bad += 1,
            }
        }
        Ok(bad)
    }

    /// Read every block of every file without writing anything.
    pub fn verify(&mut self, progress: Progress<'_>) -> Result<Report> {
        let mut report = Report::default();
        let mut seen = BTreeSet::new();
        for (components, ino) in self.entries() {
            let Some(node) = self.node(ino) else { continue };
            if node.kind != Kind::File || !seen.insert(ino) {
                continue;
            }
            let path = relative(&components);
            let mut bytes = 0;
            let bad = self.read_file(ino, &mut |_, data| {
                bytes += data.len() as u64;
                Ok(())
            })?;
            report.files += 1;
            report.bytes += bytes;
            if bad > 0 {
                report.damaged.push(Damaged { path: path.clone(), bad_blocks: bad });
            }
            progress(report.bytes, &path);
        }
        Ok(report)
    }

    /// Write the tree (or the part below `only`) into `dest`, which must be absent or empty.
    pub fn extract(&mut self, dest: &Path, only: Option<&[Vec<u8>]>, progress: Progress<'_>) -> Result<Report> {
        if let Some(prefix) = only
            && !self.entries().iter().any(|(path, _)| path.as_slice() == prefix)
        {
            return Err(Error::NotFound(format!("{} is not in this store", relative(prefix).display())));
        }
        prepare_destination(dest)?;
        let mut report = Report::default();
        let mut first_path: HashMap<u64, PathBuf> = HashMap::new();
        let mut dirs = Vec::new();
        for (components, ino) in self.entries() {
            // Below `only`, or one of its ancestors (created, but left with default metadata).
            let inside = only.is_none_or(|prefix| components.starts_with(prefix));
            let ancestor = only.is_some_and(|prefix| prefix.starts_with(&components) && prefix.len() > components.len());
            if !inside && !ancestor {
                continue;
            }
            let Some(node) = self.node(ino).cloned() else { continue };
            let path = dest.join(relative(&components));
            if node.kind == Kind::Dir {
                if !components.is_empty() {
                    std::fs::create_dir(&path).at(&path)?;
                }
                // Stay writable until the children exist; the real mode comes at the end.
                meta::set_mode(&path, 0o700).at(&path)?;
                if inside {
                    dirs.push((path.clone(), node));
                    report.dirs += u64::from(!components.is_empty());
                }
                continue;
            }
            match node.kind {
                Kind::File => {
                    if let Some(existing) = first_path.get(&ino) {
                        std::fs::hard_link(existing, &path).at(&path)?;
                        report.hardlinks += 1;
                        progress(report.bytes, &path);
                        continue;
                    }
                    let bad = self.write_file(ino, &path, &mut report.bytes)?;
                    if bad > 0 {
                        report.damaged.push(Damaged { path: relative(&components), bad_blocks: bad });
                    }
                    if node.nlink > 1 {
                        first_path.insert(ino, path.clone());
                    }
                    report.files += 1;
                }
                Kind::Symlink => {
                    meta::symlink(node.target.as_deref().unwrap_or_default(), &path).at(&path)?;
                    report.symlinks += 1;
                }
                Kind::Fifo => {
                    meta::mkfifo(&path, node.mode).at(&path)?;
                    report.special += 1;
                }
                Kind::Socket | Kind::Char | Kind::Block | Kind::Dir => {
                    report.special += 1;
                    report.warnings.push(format!("{}: sockets and device nodes are not recreated", relative(&components).display()));
                    continue;
                }
            }
            meta::apply(&path, &node, &mut report.warnings);
            progress(report.bytes, &path);
        }
        // Deepest first, so a read-only directory never blocks a later step.
        for (path, node) in dirs.into_iter().rev() {
            meta::apply(&path, &node, &mut report.warnings);
        }
        Ok(report)
    }

    fn write_file(&mut self, ino: u64, path: &Path, total: &mut u64) -> Result<u64> {
        let size = self.node(ino).map(|n| n.size).unwrap_or(0);
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).at(path)?;
        let bad = self.read_file(ino, &mut |offset, data| {
            // Keep holes as holes: skip runs of zeros, one filesystem page at a time.
            for (i, piece) in data.chunks(4096).enumerate() {
                if piece.iter().any(|b| *b != 0) {
                    meta::write_at(&file, piece, offset + (i * 4096) as u64).at(path)?;
                }
            }
            *total += data.len() as u64;
            Ok(())
        })?;
        file.set_len(size).at(path)?;
        file.sync_all().at(path)?;
        Ok(bad)
    }
}

/// Create `dest` if needed and make sure it is empty: the rescue tool never overwrites.
fn prepare_destination(dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest).at(dest)?;
    if std::fs::read_dir(dest).at(dest)?.next().is_some() {
        return Err(Error::Invalid(format!("{} is not empty", dest.display())));
    }
    Ok(())
}

/// Refuse a destination inside the store or its container: the store is never written to.
pub fn check_destination(located: &Located, dest: &Path) -> Result<()> {
    let absolute = |p: &Path| -> PathBuf {
        // The destination may not exist yet: resolve its deepest existing ancestor.
        let mut existing = p.to_path_buf();
        let mut rest = Vec::new();
        while !existing.exists() {
            match (existing.file_name().map(|n| n.to_os_string()), existing.parent()) {
                (Some(name), Some(parent)) => {
                    rest.push(name);
                    existing = parent.to_path_buf();
                }
                _ => break,
            }
        }
        let mut out = slimmy_core::paths::canonical(&existing).unwrap_or(existing);
        out.extend(rest.iter().rev());
        out
    };
    let dest = absolute(dest);
    let protected = located.container.as_deref().unwrap_or(&located.store);
    if dest.starts_with(absolute(protected)) {
        return Err(Error::Refused(format!("{} is inside the store; choose a folder outside it", dest.display())));
    }
    Ok(())
}

/// A path inside the store, as log components.
pub fn components(path: &Path) -> Vec<Vec<u8>> {
    path.components()
        .filter_map(|c| match c {
            std::path::Component::Normal(name) => Some(name.as_encoded_bytes().to_vec()),
            _ => None,
        })
        .collect()
}

#[cfg(unix)]
mod meta {
    use slimmy_storage::tree::Node;
    use std::ffi::{CString, OsStr};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    fn c(path: &Path) -> std::io::Result<CString> {
        CString::new(path.as_os_str().as_bytes()).map_err(|_| std::io::ErrorKind::InvalidInput.into())
    }

    fn check(result: libc::c_int) -> std::io::Result<()> {
        if result == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }

    pub fn set_mode(path: &Path, mode: u32) -> std::io::Result<()> {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode & 0o7777))
    }

    pub fn symlink(target: &[u8], path: &Path) -> std::io::Result<()> {
        std::os::unix::fs::symlink(OsStr::from_bytes(target), path)
    }

    pub fn mkfifo(path: &Path, mode: u32) -> std::io::Result<()> {
        let cpath = c(path)?;
        // SAFETY: the path is NUL-terminated.
        check(unsafe { libc::mkfifo(cpath.as_ptr(), (mode & 0o777) as libc::mode_t) })
    }

    pub fn write_at(file: &std::fs::File, data: &[u8], offset: u64) -> std::io::Result<()> {
        std::os::unix::fs::FileExt::write_all_at(file, data, offset)
    }

    fn set_xattr(path: &Path, name: &[u8], value: &[u8]) -> std::io::Result<()> {
        #[cfg(target_os = "linux")]
        {
            let (cpath, cname) = (c(path)?, CString::new(name).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?);
            // SAFETY: both strings are NUL-terminated and `value` is valid for its length.
            check(unsafe { libc::lsetxattr(cpath.as_ptr(), cname.as_ptr(), value.as_ptr().cast(), value.len(), 0) })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (path, name, value);
            Err(std::io::ErrorKind::Unsupported.into())
        }
    }

    /// Attributes, owner (only when running as root), mode, then times, in that order so
    /// that none undoes another. Problems become warnings: the content matters most.
    pub fn apply(path: &Path, node: &Node, warnings: &mut Vec<String>) {
        let is_link = node.kind == slimmy_storage::format::Kind::Symlink;
        for (name, value) in &node.xattrs {
            if let Err(e) = set_xattr(path, name, value) {
                warnings.push(format!("{}: attribute {}: {e}", path.display(), String::from_utf8_lossy(name)));
            }
        }
        // SAFETY: geteuid has no preconditions.
        if unsafe { libc::geteuid() } == 0
            && let Ok(cpath) = c(path)
            // SAFETY: the path is NUL-terminated.
            && let Err(e) = check(unsafe { libc::lchown(cpath.as_ptr(), node.uid, node.gid) })
        {
            warnings.push(format!("{}: owner: {e}", path.display()));
        }
        if !is_link && let Err(e) = set_mode(path, node.mode) {
            warnings.push(format!("{}: permissions: {e}", path.display()));
        }
        let spec = |ns: i64| libc::timespec { tv_sec: ns.div_euclid(1_000_000_000) as _, tv_nsec: ns.rem_euclid(1_000_000_000) as _ };
        let times = [spec(node.atime), spec(node.mtime)];
        if let Ok(cpath) = c(path)
            // SAFETY: the path is NUL-terminated and `times` holds the two entries expected.
            && let Err(e) = check(unsafe { libc::utimensat(libc::AT_FDCWD, cpath.as_ptr(), times.as_ptr(), libc::AT_SYMLINK_NOFOLLOW) })
        {
            warnings.push(format!("{}: times: {e}", path.display()));
        }
    }
}

#[cfg(not(unix))]
mod meta {
    use slimmy_storage::tree::Node;
    use std::path::Path;

    pub fn set_mode(_path: &Path, _mode: u32) -> std::io::Result<()> {
        Ok(())
    }

    pub fn symlink(target: &[u8], path: &Path) -> std::io::Result<()> {
        // Without privileges Windows refuses symbolic links: leave a note in their place.
        std::fs::write(path.with_extension("symlink.txt"), target)
    }

    pub fn mkfifo(_path: &Path, _mode: u32) -> std::io::Result<()> {
        Err(std::io::ErrorKind::Unsupported.into())
    }

    pub fn write_at(file: &std::fs::File, data: &[u8], offset: u64) -> std::io::Result<()> {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < data.len() {
            done += file.seek_write(&data[done..], offset + done as u64)?;
        }
        Ok(())
    }

    pub fn apply(path: &Path, node: &Node, warnings: &mut Vec<String>) {
        let mtime = std::time::UNIX_EPOCH + std::time::Duration::from_nanos(node.mtime.max(0) as u64);
        if let Ok(file) = std::fs::File::options().write(true).open(path)
            && let Err(e) = file.set_modified(mtime)
        {
            warnings.push(format!("{}: times: {e}", path.display()));
        }
    }
}
