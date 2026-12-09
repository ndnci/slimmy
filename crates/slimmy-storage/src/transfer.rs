//! Moving directory trees into and out of a store, and proving both sides are identical.
//!
//! Nothing here follows symbolic links or leaves the source filesystem. A source file that
//! changes while it is being copied aborts the import, because a store that silently diverges
//! from the directory it replaces is worse than no store.

use crate::format::{Kind, ROOT_INO};
use crate::store::{SetAttr, Store};
use serde::{Deserialize, Serialize};
use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::Metadata;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransferReport {
    pub files: u64,
    pub dirs: u64,
    pub symlinks: u64,
    pub special: u64,
    pub hardlinks: u64,
    pub bytes: u64,
    /// Things that could not be reproduced exactly (ownership needing privileges, sockets).
    pub warnings: Vec<String>,
}

/// Called after each entry with the bytes transferred so far; an error aborts the transfer.
pub type Progress<'a> = &'a mut dyn FnMut(u64, &Path) -> Result<()>;

fn mtime_ns(md: &Metadata) -> i64 {
    md.mtime() * 1_000_000_000 + md.mtime_nsec()
}

fn atime_ns(md: &Metadata) -> i64 {
    md.atime() * 1_000_000_000 + md.atime_nsec()
}

fn kind_of(md: &Metadata) -> Kind {
    let ft = md.file_type();
    if ft.is_dir() {
        Kind::Dir
    } else if ft.is_symlink() {
        Kind::Symlink
    } else if ft.is_fifo() {
        Kind::Fifo
    } else if ft.is_socket() {
        Kind::Socket
    } else if ft.is_char_device() {
        Kind::Char
    } else if ft.is_block_device() {
        Kind::Block
    } else {
        Kind::File
    }
}

#[cfg(target_os = "linux")]
mod xattr {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    fn c(path: &Path) -> Option<CString> {
        CString::new(path.as_os_str().as_bytes()).ok()
    }

    /// Extended attributes of `path` itself (links are not followed), sorted by name.
    pub fn list(path: &Path) -> Vec<(Vec<u8>, Vec<u8>)> {
        let Some(cpath) = c(path) else { return Vec::new() };
        let mut names = vec![0u8; 4096];
        // SAFETY: the buffer is valid for `names.len()` bytes and the path is NUL-terminated.
        let mut n = unsafe { libc::llistxattr(cpath.as_ptr(), names.as_mut_ptr().cast(), names.len()) };
        if n < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ERANGE) {
            names = vec![0u8; 65536];
            // SAFETY: as above, with the larger buffer.
            n = unsafe { libc::llistxattr(cpath.as_ptr(), names.as_mut_ptr().cast(), names.len()) };
        }
        if n <= 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for name in names[..n as usize].split(|b| *b == 0).filter(|n| !n.is_empty()) {
            let Ok(cname) = CString::new(name) else { continue };
            let mut value = vec![0u8; 65536];
            // SAFETY: both strings are NUL-terminated; the buffer is valid for its length.
            let len = unsafe { libc::lgetxattr(cpath.as_ptr(), cname.as_ptr(), value.as_mut_ptr().cast(), value.len()) };
            if len >= 0 {
                value.truncate(len as usize);
                out.push((name.to_vec(), value));
            }
        }
        out.sort();
        out
    }

    pub fn set(path: &Path, name: &[u8], value: &[u8]) -> std::io::Result<()> {
        let (Some(cpath), Ok(cname)) = (c(path), CString::new(name)) else { return Err(std::io::ErrorKind::InvalidInput.into()) };
        // SAFETY: both strings are NUL-terminated and `value` is valid for its length.
        if unsafe { libc::lsetxattr(cpath.as_ptr(), cname.as_ptr(), value.as_ptr().cast(), value.len(), 0) } == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod xattr {
    use std::path::Path;

    pub fn list(_path: &Path) -> Vec<(Vec<u8>, Vec<u8>)> {
        Vec::new()
    }

    pub fn set(_path: &Path, _name: &[u8], _value: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
}

fn set_times(path: &Path, atime: i64, mtime: i64) -> std::io::Result<()> {
    let cpath = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    let spec = |ns: i64| libc::timespec { tv_sec: ns.div_euclid(1_000_000_000) as _, tv_nsec: ns.rem_euclid(1_000_000_000) as _ };
    let times = [spec(atime), spec(mtime)];
    // SAFETY: the path is NUL-terminated and `times` holds the two entries utimensat expects.
    if unsafe { libc::utimensat(libc::AT_FDCWD, cpath.as_ptr(), times.as_ptr(), libc::AT_SYMLINK_NOFOLLOW) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

fn copy_xattrs_in(store: &mut Store, ino: u64, path: &Path) -> Result<()> {
    for (name, value) in xattr::list(path) {
        store.setxattr(ino, &name, &value, false, false).map_err(Error::from)?;
    }
    Ok(())
}

/// Copy the tree at `src` into an empty store. The store's root takes the attributes of `src`.
pub fn import_tree(store: &mut Store, src: &Path, progress: Progress<'_>) -> Result<TransferReport> {
    let root_md = std::fs::symlink_metadata(src).at(src)?;
    if !root_md.is_dir() {
        return Err(Error::Invalid(format!("{} is not a directory", src.display())));
    }
    if !store.list(ROOT_INO).map_err(Error::from)?.is_empty() {
        return Err(Error::Invalid("the destination store is not empty".into()));
    }
    let device = root_md.dev();
    let mut report = TransferReport::default();
    let mut links: HashMap<(u64, u64), u64> = HashMap::new();
    let mut dir_times: Vec<(u64, i64, i64)> = vec![(ROOT_INO, atime_ns(&root_md), mtime_ns(&root_md))];
    store
        .setattr(ROOT_INO, SetAttr { mode: Some(root_md.mode()), uid: Some(root_md.uid()), gid: Some(root_md.gid()), ..Default::default() })
        .map_err(Error::from)?;
    copy_xattrs_in(store, ROOT_INO, src)?;
    let mut buffer = vec![0u8; 1 << 20];
    let mut stack: Vec<(PathBuf, u64)> = vec![(src.to_path_buf(), ROOT_INO)];
    while let Some((dir, parent)) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir).at(&dir)?.collect::<std::io::Result<_>>().at(&dir)?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.as_bytes();
            let md = std::fs::symlink_metadata(&path).at(&path)?;
            let kind = kind_of(&md);
            let (mode, uid, gid) = (md.mode() & 0o7777, md.uid(), md.gid());
            let ino = match kind {
                Kind::Dir => {
                    if md.dev() != device {
                        return Err(Error::Refused(format!("{} is a mount point", path.display())));
                    }
                    let ino = store.mknod(parent, name, Kind::Dir, mode, uid, gid, 0, None).map_err(Error::from)?.ino;
                    dir_times.push((ino, atime_ns(&md), mtime_ns(&md)));
                    stack.push((path.clone(), ino));
                    report.dirs += 1;
                    ino
                }
                Kind::Symlink => {
                    let target = std::fs::read_link(&path).at(&path)?;
                    report.symlinks += 1;
                    store.mknod(parent, name, Kind::Symlink, mode, uid, gid, 0, Some(target.as_os_str().as_bytes())).map_err(Error::from)?.ino
                }
                Kind::File => {
                    if md.nlink() > 1 {
                        if let Some(existing) = links.get(&(md.dev(), md.ino())) {
                            store.link(*existing, parent, name).map_err(Error::from)?;
                            report.hardlinks += 1;
                            progress(report.bytes, &path)?;
                            continue;
                        }
                    }
                    let ino = store.mknod(parent, name, Kind::File, mode, uid, gid, 0, None).map_err(Error::from)?.ino;
                    let mut file = std::fs::File::open(&path).at(&path)?;
                    let mut offset = 0u64;
                    loop {
                        let n = match file.read(&mut buffer) {
                            Ok(0) => break,
                            Ok(n) => n,
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                            Err(e) => return Err(Error::io(path.display().to_string(), e)),
                        };
                        store.write(ino, offset, &buffer[..n]).map_err(Error::from)?;
                        offset += n as u64;
                        report.bytes += n as u64;
                    }
                    if offset < md.len() {
                        // A trailing hole.
                        store.setattr(ino, SetAttr { size: Some(md.len()), ..Default::default() }).map_err(Error::from)?;
                    }
                    let after = file.metadata().at(&path)?;
                    if after.len() != md.len() || mtime_ns(&after) != mtime_ns(&md) || offset != md.len() {
                        return Err(Error::Busy(format!("{} changed while it was being copied", path.display())));
                    }
                    store.flush_inode(ino).map_err(Error::from)?;
                    if md.nlink() > 1 {
                        links.insert((md.dev(), md.ino()), ino);
                    }
                    report.files += 1;
                    ino
                }
                special => {
                    report.special += 1;
                    store.mknod(parent, name, special, mode, uid, gid, md.rdev() as u32, None).map_err(Error::from)?.ino
                }
            };
            copy_xattrs_in(store, ino, &path)?;
            if kind != Kind::Dir {
                store.setattr(ino, SetAttr { atime: Some(atime_ns(&md)), mtime: Some(mtime_ns(&md)), ..Default::default() }).map_err(Error::from)?;
            }
            progress(report.bytes, &path)?;
        }
    }
    // Directory times last: creating children touched them.
    for (ino, atime, mtime) in dir_times {
        store.setattr(ino, SetAttr { atime: Some(atime), mtime: Some(mtime), ..Default::default() }).map_err(Error::from)?;
    }
    store.sync()?;
    Ok(report)
}

fn join(base: &Path, components: &[Vec<u8>]) -> PathBuf {
    let mut path = base.to_path_buf();
    for c in components {
        path.push(OsStr::from_bytes(c));
    }
    path
}

fn apply_owner(path: &Path, uid: u32, gid: u32, report: &mut TransferReport) {
    if let Err(e) = std::os::unix::fs::lchown(path, Some(uid), Some(gid)) {
        if report.warnings.len() < 50 {
            report.warnings.push(format!("ownership of {}: {e}", path.display()));
        }
    }
}

/// Write the whole tree of a store into `dst`, which must be an empty or absent directory.
pub fn export_tree(store: &mut Store, dst: &Path, progress: Progress<'_>) -> Result<TransferReport> {
    std::fs::create_dir_all(dst).at(dst)?;
    if std::fs::read_dir(dst).at(dst)?.next().is_some() {
        return Err(Error::Invalid(format!("{} is not empty", dst.display())));
    }
    let mut entries = Vec::new();
    store.walk(&mut |path, attr| {
        entries.push((path.to_vec(), *attr));
        Ok(())
    })?;
    let mut report = TransferReport::default();
    let mut first_path: HashMap<u64, PathBuf> = HashMap::new();
    let mut dirs = Vec::new();
    let me = slimmy_platform::current_uid();
    let step = (store.block_size() * 8) as usize;
    for (components, attr) in entries {
        let path = join(dst, &components);
        match attr.kind {
            Kind::Dir => {
                if !components.is_empty() {
                    std::fs::create_dir(&path).at(&path)?;
                }
                // Stay writable until the children exist; real permissions come at the end.
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).at(&path)?;
                dirs.push((path.clone(), attr));
                report.dirs += 1;
            }
            Kind::Symlink => {
                let target = store.readlink(attr.ino).map_err(Error::from)?;
                std::os::unix::fs::symlink(OsStr::from_bytes(&target), &path).at(&path)?;
                report.symlinks += 1;
            }
            Kind::File => {
                if let Some(existing) = first_path.get(&attr.ino) {
                    std::fs::hard_link(existing, &path).at(&path)?;
                    report.hardlinks += 1;
                    progress(report.bytes, &path)?;
                    continue;
                }
                let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).at(&path)?;
                let mut offset = 0;
                while offset < attr.size {
                    let data = store.read(attr.ino, offset, step).map_err(Error::from)?;
                    if data.is_empty() {
                        break;
                    }
                    // Keep holes as holes, one filesystem block at a time.
                    for piece in data.chunks(4096) {
                        if piece.iter().all(|b| *b == 0) {
                            file.seek(SeekFrom::Current(piece.len() as i64)).at(&path)?;
                        } else {
                            file.write_all(piece).at(&path)?;
                        }
                    }
                    offset += data.len() as u64;
                    report.bytes += data.len() as u64;
                }
                file.set_len(attr.size).at(&path)?;
                file.set_permissions(std::fs::Permissions::from_mode(attr.mode)).at(&path)?;
                file.sync_all().at(&path)?;
                if attr.nlink > 1 {
                    first_path.insert(attr.ino, path.clone());
                }
                report.files += 1;
            }
            Kind::Fifo => {
                let cpath = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::Invalid("path contains NUL".into()))?;
                // SAFETY: the path is NUL-terminated.
                if unsafe { libc::mkfifo(cpath.as_ptr(), attr.mode as libc::mode_t) } != 0 {
                    return Err(Error::io(path.display().to_string(), std::io::Error::last_os_error()));
                }
                report.special += 1;
            }
            Kind::Socket | Kind::Char | Kind::Block => {
                report.special += 1;
                report.warnings.push(format!("{} is a socket or device node and was not recreated", path.display()));
                continue;
            }
        }
        if attr.kind != Kind::Dir {
            for name in store.listxattr(attr.ino).map_err(Error::from)? {
                let value = store.getxattr(attr.ino, &name).map_err(Error::from)?;
                if let Err(e) = xattr::set(&path, &name, &value) {
                    report.warnings.push(format!("attribute {} of {}: {e}", String::from_utf8_lossy(&name), path.display()));
                }
            }
            if attr.uid != me || attr.kind != Kind::Symlink {
                apply_owner(&path, attr.uid, attr.gid, &mut report);
            }
            if attr.kind == Kind::File {
                // chown may clear setuid/setgid bits.
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(attr.mode)).at(&path)?;
            }
            set_times(&path, attr.atime, attr.mtime).at(&path)?;
        }
        progress(report.bytes, &path)?;
    }
    // Deepest directories first, so restoring a read-only mode never blocks a later step.
    for (path, attr) in dirs.into_iter().rev() {
        for name in store.listxattr(attr.ino).map_err(Error::from)? {
            let value = store.getxattr(attr.ino, &name).map_err(Error::from)?;
            if let Err(e) = xattr::set(&path, &name, &value) {
                report.warnings.push(format!("attribute {} of {}: {e}", String::from_utf8_lossy(&name), path.display()));
            }
        }
        apply_owner(&path, attr.uid, attr.gid, &mut report);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(attr.mode)).at(&path)?;
        set_times(&path, attr.atime, attr.mtime).at(&path)?;
        if let Ok(dir) = std::fs::File::open(&path) {
            let _ = dir.sync_all();
        }
    }
    Ok(report)
}

fn file_hash(path: &Path) -> Result<[u8; 32]> {
    let mut hasher = blake3::Hasher::new();
    let mut file = std::fs::File::open(path).at(path)?;
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                hasher.update(&buffer[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(Error::io(path.display().to_string(), e)),
        }
    }
    Ok(*hasher.finalize().as_bytes())
}

/// Compare a store with a directory: names, types, permissions, ownership, modification times,
/// link targets, hard-link structure, extended attributes and the full content of every file.
/// Returns the differences found (at most 100); an empty list means the two are identical.
pub fn compare_tree(store: &mut Store, dir: &Path, progress: Progress<'_>) -> Result<Vec<String>> {
    let mut entries = Vec::new();
    store.walk(&mut |path, attr| {
        entries.push((path.to_vec(), *attr));
        Ok(())
    })?;
    let mut diffs: Vec<String> = Vec::new();
    let mut bytes = 0u64;
    let mut link_groups: HashMap<u64, (u64, u64)> = HashMap::new();
    for (components, attr) in entries {
        if diffs.len() >= 100 {
            break;
        }
        let path = join(dir, &components);
        let shown = path.display().to_string();
        let md = match std::fs::symlink_metadata(&path) {
            Ok(md) => md,
            Err(_) => {
                diffs.push(format!("{shown}: missing on disk"));
                continue;
            }
        };
        let mut differ = |what: &str| diffs.push(format!("{shown}: {what} differs"));
        if kind_of(&md) != attr.kind {
            differ("type");
            continue;
        }
        if md.mode() & 0o7777 != attr.mode {
            differ("mode");
        }
        if md.uid() != attr.uid || md.gid() != attr.gid {
            differ("ownership");
        }
        if attr.kind != Kind::Symlink && mtime_ns(&md) != attr.mtime {
            differ("modification time");
        }
        let store_xattrs: Vec<(Vec<u8>, Vec<u8>)> = {
            let mut list = Vec::new();
            for name in store.listxattr(attr.ino).map_err(Error::from)? {
                let value = store.getxattr(attr.ino, &name).map_err(Error::from)?;
                list.push((name, value));
            }
            list
        };
        if cfg!(target_os = "linux") && xattr::list(&path) != store_xattrs {
            differ("extended attributes");
        }
        match attr.kind {
            Kind::Dir => {
                let mut on_disk: Vec<Vec<u8>> = std::fs::read_dir(&path).at(&path)?.flatten().map(|e| e.file_name().as_bytes().to_vec()).collect();
                on_disk.sort();
                let in_store: Vec<Vec<u8>> = store.list(attr.ino).map_err(Error::from)?.into_iter().map(|(n, _, _)| n).collect();
                if on_disk != in_store {
                    differ("list of entries");
                }
            }
            Kind::Symlink => {
                let target = std::fs::read_link(&path).at(&path)?;
                if target.as_os_str().as_bytes() != store.readlink(attr.ino).map_err(Error::from)?.as_slice() {
                    differ("link target");
                }
            }
            Kind::File => {
                if md.len() != attr.size {
                    differ("size");
                } else if file_hash(&path)? != store.content_hash(attr.ino).map_err(Error::from)? {
                    differ("content");
                }
                bytes += attr.size;
                // Names sharing an inode in the store must share one on disk, and only those.
                let disk_id = (md.dev(), md.ino());
                match link_groups.get(&attr.ino) {
                    Some(known) if *known != disk_id => differ("hard-link structure"),
                    None => {
                        if link_groups.values().any(|v| *v == disk_id) {
                            differ("hard-link structure");
                        }
                        link_groups.insert(attr.ino, disk_id);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        progress(bytes, &path)?;
    }
    Ok(diffs)
}
