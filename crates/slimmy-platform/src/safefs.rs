//! Filesystem primitives that stay safe when the tree changes underneath them: no symbolic
//! link is followed, no mount boundary is crossed and the identity of what is about to be
//! modified is re-checked at the last moment (TOCTOU protection).

use slimmy_core::error::IoContext;
use slimmy_core::{Error, Result};
use std::path::Path;

use crate::fsmeta::{FileId, FileMeta};

/// Bytes available to unprivileged users on the filesystem holding `path`.
pub fn free_space(path: &Path) -> Result<u64> {
    #[cfg(unix)]
    {
        let stat = rustix::fs::statvfs(path).map_err(|e| Error::io(path.display().to_string(), e.into()))?;
        Ok(stat.f_bavail * stat.f_frsize)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut free = 0u64;
        // SAFETY: `wide` is NUL-terminated; the output pointer is valid, the others may be null.
        let ok = unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
        };
        if ok == 0 { Err(Error::io(path.display().to_string(), std::io::Error::last_os_error())) } else { Ok(free) }
    }
}

/// Flush a directory entry change (create, rename, unlink) to stable storage.
pub fn fsync_dir(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        std::fs::File::open(dir).and_then(|f| f.sync_all()).at(dir)
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

/// Create a directory only its owner can enter.
pub fn create_private_dir(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).at(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).at(dir)?;
    }
    Ok(())
}

/// Swap two directories of one filesystem in a single step.
#[cfg(target_os = "linux")]
pub fn exchange(a: &Path, b: &Path) -> Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, a, CWD, b, RenameFlags::EXCHANGE).map_err(|e| Error::io(a.display().to_string(), e.into()))
}

#[cfg(not(target_os = "linux"))]
pub fn exchange(a: &Path, _: &Path) -> Result<()> {
    Err(Error::Unsupported(format!("{}: swapping two directories in one step", a.display())))
}

/// Make `dst` a copy-on-write clone of `src`. `dst` must not exist. Fails with `Unsupported`
/// when the filesystem cannot clone, in which case nothing is left behind.
pub fn reflink_file(src: &Path, dst: &Path) -> Result<()> {
    imp::reflink_file(src, dst)
}

/// Ask the kernel to share the storage of two files it verifies to be byte-identical. The
/// comparison and the remapping are one atomic kernel operation, so a file modified during the
/// call is simply left alone. Returns the number of bytes now shared.
pub fn dedupe_into(src: &std::fs::File, dst: &std::fs::File, len: u64) -> Result<u64> {
    imp::dedupe_into(src, dst, len)
}

/// Delete a directory tree that was identified earlier as `expected`.
///
/// The root is opened without following links and its inode compared with `expected` before
/// anything is removed; entries are then deleted relative to open directory handles, so a
/// component swapped for a symlink mid-way cannot redirect the deletion. Mount points inside
/// the tree abort the operation. Returns the number of entries removed.
pub fn remove_tree(path: &Path, expected: FileId) -> Result<u64> {
    let meta = FileMeta::of(path).at(path)?;
    if !meta.is_dir || meta.id != expected {
        return Err(Error::Refused(format!("{} changed since it was scanned", path.display())));
    }
    imp::remove_tree(path, expected)
}

#[cfg(unix)]
mod unix_tree {
    use super::*;
    use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, fchmod, fstat, openat, statat, unlinkat};
    use std::ffi::CStr;
    use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

    fn err(path: &Path, e: rustix::io::Errno) -> Error {
        Error::io(path.display().to_string(), e.into())
    }

    /// The device number as `std` reports it (`MetadataExt::dev`): `st_dev` is 64 bits on
    /// Linux but 32 bits, signed, on macOS.
    #[allow(clippy::unnecessary_cast)]
    fn device(st: &rustix::fs::Stat) -> u64 {
        st.st_dev as u64
    }

    fn open_dir(at: BorrowedFd<'_>, name: &CStr, path: &Path) -> Result<OwnedFd> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        openat(at, name, flags, Mode::empty()).map_err(|e| err(path, e))
    }

    fn clear(dir: &OwnedFd, dev: u64, path: &Path, removed: &mut u64) -> Result<()> {
        // Read-only directories (Go's module cache) must be made writable to be emptied.
        let st = fstat(dir).map_err(|e| err(path, e))?;
        if st.st_mode & 0o300 != 0o300 {
            let _ = fchmod(dir, Mode::from_raw_mode(st.st_mode & 0o7777 | 0o700));
        }
        let names: Vec<std::ffi::CString> = Dir::read_from(dir)
            .map_err(|e| err(path, e))?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_owned())
            .filter(|n| n.as_bytes() != b"." && n.as_bytes() != b"..")
            .collect();
        for name in names {
            let child_path = path.join(String::from_utf8_lossy(name.as_bytes()).as_ref());
            let st = match statat(dir, &name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(st) => st,
                Err(rustix::io::Errno::NOENT) => continue,
                Err(e) => return Err(err(&child_path, e)),
            };
            if FileType::from_raw_mode(st.st_mode) == FileType::Directory {
                if device(&st) != dev {
                    return Err(Error::Refused(format!("{} is a mount point", child_path.display())));
                }
                let child = open_dir(dir.as_fd(), &name, &child_path)?;
                // The entry may have been replaced between `statat` and `openat`.
                let opened = fstat(&child).map_err(|e| err(&child_path, e))?;
                if device(&opened) != dev || opened.st_ino != st.st_ino {
                    return Err(Error::Refused(format!("{} changed during removal", child_path.display())));
                }
                clear(&child, dev, &child_path, removed)?;
                unlinkat(dir, &name, AtFlags::REMOVEDIR).map_err(|e| err(&child_path, e))?;
            } else {
                unlinkat(dir, &name, AtFlags::empty()).map_err(|e| err(&child_path, e))?;
            }
            *removed += 1;
        }
        Ok(())
    }

    pub fn remove_tree(path: &Path, expected: FileId) -> Result<u64> {
        let parent = path.parent().ok_or_else(|| Error::Refused("refusing to remove a filesystem root".into()))?;
        let name = path.file_name().ok_or_else(|| Error::Invalid(format!("{} has no final component", path.display())))?;
        let name = std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(name)).map_err(|_| Error::Invalid("path contains NUL".into()))?;
        let parent_fd = std::fs::File::open(parent).at(parent)?;
        let root = open_dir(parent_fd.as_fd(), &name, path)?;
        let st = fstat(&root).map_err(|e| err(path, e))?;
        if device(&st) != expected.dev || st.st_ino != expected.ino {
            return Err(Error::Refused(format!("{} changed since it was scanned", path.display())));
        }
        let mut removed = 0;
        clear(&root, device(&st), path, &mut removed)?;
        drop(root);
        unlinkat(&parent_fd, &name, AtFlags::REMOVEDIR).map_err(|e| err(path, e))?;
        Ok(removed + 1)
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::os::fd::AsRawFd;

    pub use super::unix_tree::remove_tree;

    // _IOW(0x94, 9, int) and _IOWR(0x94, 54, struct file_dedupe_range) from <linux/fs.h>.
    const FICLONE: libc::c_ulong = 0x4004_9409;
    const FIDEDUPERANGE: libc::c_ulong = 0xC018_9436;
    const FILE_DEDUPE_RANGE_SAME: i32 = 0;

    #[repr(C)]
    struct DedupeInfo {
        dest_fd: i64,
        dest_offset: u64,
        bytes_deduped: u64,
        status: i32,
        reserved: u32,
    }

    #[repr(C)]
    struct DedupeRange {
        src_offset: u64,
        src_length: u64,
        dest_count: u16,
        reserved1: u16,
        reserved2: u32,
        info: [DedupeInfo; 1],
    }

    fn unsupported(e: &std::io::Error) -> bool {
        matches!(e.raw_os_error(), Some(libc::EOPNOTSUPP) | Some(libc::ENOTTY) | Some(libc::EXDEV) | Some(libc::EINVAL) | Some(libc::ENOSYS))
    }

    pub fn reflink_file(src: &Path, dst: &Path) -> Result<()> {
        let from = std::fs::File::open(src).at(src)?;
        let to = std::fs::OpenOptions::new().write(true).create_new(true).open(dst).at(dst)?;
        // SAFETY: both descriptors are open for the duration of the call; FICLONE takes an int.
        let rc = unsafe { libc::ioctl(to.as_raw_fd(), FICLONE as _, from.as_raw_fd()) };
        if rc == 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error();
        drop(to);
        let _ = std::fs::remove_file(dst);
        if unsupported(&e) {
            Err(Error::Unsupported(format!("copy-on-write clones on {}", dst.display())))
        } else {
            Err(Error::io(dst.display().to_string(), e))
        }
    }

    pub fn dedupe_into(src: &std::fs::File, dst: &std::fs::File, len: u64) -> Result<u64> {
        // The kernel caps one request; 16 MiB is accepted by every implementation.
        const STEP: u64 = 16 * 1024 * 1024;
        let mut offset = 0;
        let mut shared = 0;
        while offset < len {
            let mut range = DedupeRange {
                src_offset: offset,
                src_length: STEP.min(len - offset),
                dest_count: 1,
                reserved1: 0,
                reserved2: 0,
                info: [DedupeInfo { dest_fd: dst.as_raw_fd() as i64, dest_offset: offset, bytes_deduped: 0, status: 0, reserved: 0 }],
            };
            // SAFETY: `range` is a properly initialised, writable `file_dedupe_range` with one
            // destination, and both descriptors stay open across the call.
            let rc = unsafe { libc::ioctl(src.as_raw_fd(), FIDEDUPERANGE as _, &mut range) };
            if rc != 0 {
                let e = std::io::Error::last_os_error();
                return if unsupported(&e) {
                    Err(Error::Unsupported("extent sharing on this filesystem".into()))
                } else {
                    Err(Error::io("dedupe", e))
                };
            }
            let info = &range.info[0];
            if info.status == FILE_DEDUPE_RANGE_SAME {
                if info.bytes_deduped == 0 {
                    break;
                }
                shared += info.bytes_deduped;
                offset += info.bytes_deduped;
            } else if info.status > 0 {
                // FILE_DEDUPE_RANGE_DIFFERS: the content changed after it was hashed.
                return Err(Error::Refused("files differ; nothing was shared".into()));
            } else {
                let e = std::io::Error::from_raw_os_error(-info.status);
                return if unsupported(&e) {
                    Err(Error::Unsupported("extent sharing on this filesystem".into()))
                } else {
                    Err(Error::io("dedupe", e))
                };
            }
        }
        Ok(shared)
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    pub use super::unix_tree::remove_tree;

    pub fn reflink_file(src: &Path, dst: &Path) -> Result<()> {
        let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| Error::Invalid("path contains NUL".into()));
        let (from, to) = (c(src)?, c(dst)?);
        // SAFETY: both strings are NUL-terminated and live across the call. CLONE_NOFOLLOW (1).
        if unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 1) } == 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error();
        match e.raw_os_error() {
            Some(libc::ENOTSUP) | Some(libc::EXDEV) => Err(Error::Unsupported(format!("copy-on-write clones on {}", dst.display()))),
            _ => Err(Error::io(dst.display().to_string(), e)),
        }
    }

    pub fn dedupe_into(_src: &std::fs::File, _dst: &std::fs::File, _len: u64) -> Result<u64> {
        Err(Error::Unsupported("atomic extent sharing is not available on macOS".into()))
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod imp {
    use super::*;

    pub fn reflink_file(_src: &Path, dst: &Path) -> Result<()> {
        Err(Error::Unsupported(format!("copy-on-write clones on {}", dst.display())))
    }

    pub fn dedupe_into(_src: &std::fs::File, _dst: &std::fs::File, _len: u64) -> Result<u64> {
        Err(Error::Unsupported("extent sharing on this platform".into()))
    }

    #[cfg(unix)]
    pub use super::unix_tree::remove_tree;

    /// The standard library's removal does not follow reparse points on Windows.
    #[cfg(not(unix))]
    pub fn remove_tree(path: &Path, _expected: FileId) -> Result<u64> {
        std::fs::remove_dir_all(path).at(path)?;
        Ok(1)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn removes_a_tree_without_following_links() {
        let dir = tempfile::tempdir().expect("tempdir");
        let keep = dir.path().join("keep");
        std::fs::create_dir(&keep).expect("mkdir");
        std::fs::write(keep.join("precious"), b"data").expect("write");
        let victim = dir.path().join("victim");
        std::fs::create_dir_all(victim.join("a/b")).expect("mkdir");
        std::fs::write(victim.join("a/b/file"), b"x").expect("write");
        std::os::unix::fs::symlink(&keep, victim.join("a/link-to-keep")).expect("symlink");
        // A read-only directory, as found in Go's module cache.
        let ro = victim.join("ro");
        std::fs::create_dir(&ro).expect("mkdir");
        std::fs::write(ro.join("f"), b"x").expect("write");
        std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o555)).expect("chmod");

        let id = FileMeta::of(&victim).expect("meta").id;
        let removed = remove_tree(&victim, id).expect("remove");
        assert_eq!(removed, 7);
        assert!(!victim.exists());
        assert!(keep.join("precious").exists(), "the symlink target is untouched");
    }

    #[test]
    fn refuses_when_the_directory_was_swapped() {
        let dir = tempfile::tempdir().expect("tempdir");
        let victim = dir.path().join("victim");
        std::fs::create_dir(&victim).expect("mkdir");
        let id = FileMeta::of(&victim).expect("meta").id;
        let other = dir.path().join("other");
        std::fs::create_dir(&other).expect("mkdir");
        std::fs::write(other.join("important"), b"data").expect("write");
        std::fs::remove_dir(&victim).expect("rmdir");
        std::fs::rename(&other, &victim).expect("swap");
        assert!(matches!(remove_tree(&victim, id), Err(Error::Refused(_))));
        assert!(victim.join("important").exists());

        // A symlink at the same path is refused as well.
        let real = dir.path().join("real");
        std::fs::create_dir(&real).expect("mkdir");
        let id = FileMeta::of(&real).expect("meta").id;
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).expect("symlink");
        assert!(remove_tree(&link, id).is_err());
        assert!(real.exists());
    }

    #[test]
    fn reflink_reports_unsupported_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        let (a, b) = (dir.path().join("a"), dir.path().join("b"));
        std::fs::write(&a, b"content").expect("write");
        match reflink_file(&a, &b) {
            Ok(()) => assert_eq!(std::fs::read(&b).expect("read"), b"content"),
            Err(Error::Unsupported(_)) => assert!(!b.exists(), "a failed clone leaves nothing behind"),
            Err(e) => panic!("unexpected error: {e}"),
        }
    }

    #[test]
    fn free_space_is_reported() {
        assert!(free_space(Path::new("/")).expect("statvfs") > 0);
    }
}
