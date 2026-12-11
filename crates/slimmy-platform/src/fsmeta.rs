//! File identity and on-disk size, without following symbolic links.

use std::fs::Metadata;
use std::path::Path;

/// Identity of an inode. Two paths with the same `FileId` are the same file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId {
    pub dev: u64,
    pub ino: u64,
}

/// Open `path` for reading without changing its access time where the system allows it (on
/// Linux, for files this user owns). Tools that tell what is still used from access times,
/// and Slimmy itself when it looks for superseded builds, must not see a scan as a use.
pub fn open_unnoticed(path: &Path) -> std::io::Result<std::fs::File> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        match std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOATIME).open(path) {
            // Only the owner (or an administrator) may ask for it.
            Err(e) if e.raw_os_error() == Some(libc::EPERM) => {}
            other => return other,
        }
    }
    std::fs::File::open(path)
}

#[derive(Debug, Clone, Copy)]
pub struct FileMeta {
    pub id: FileId,
    pub logical: u64,
    /// Bytes allocated on disk. Smaller than `logical` for sparse or natively compressed files.
    pub physical: u64,
    pub nlink: u64,
    pub uid: u32,
    /// Modification time, seconds since the Unix epoch.
    pub mtime: i64,
    pub is_dir: bool,
    pub is_file: bool,
    pub is_symlink: bool,
}

impl FileMeta {
    pub fn of(path: &Path) -> std::io::Result<FileMeta> {
        let md = std::fs::symlink_metadata(path)?;
        Ok(Self::from_metadata(path, &md))
    }

    #[cfg(unix)]
    pub fn from_metadata(_path: &Path, md: &Metadata) -> FileMeta {
        use std::os::unix::fs::MetadataExt;
        let ft = md.file_type();
        FileMeta {
            id: FileId { dev: md.dev(), ino: md.ino() },
            logical: if ft.is_file() { md.len() } else { 0 },
            physical: md.blocks() * 512,
            nlink: md.nlink(),
            uid: md.uid(),
            mtime: md.mtime(),
            is_dir: ft.is_dir(),
            is_file: ft.is_file(),
            is_symlink: ft.is_symlink(),
        }
    }

    #[cfg(windows)]
    pub fn from_metadata(path: &Path, md: &Metadata) -> FileMeta {
        let ft = md.file_type();
        let (id, nlink) = windows::identity(path).unwrap_or((FileId { dev: 0, ino: 0 }, 1));
        let mtime = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
        FileMeta {
            id,
            logical: if ft.is_file() { md.len() } else { 0 },
            physical: if ft.is_file() { windows::allocated(path).unwrap_or(md.len()) } else { 0 },
            nlink,
            uid: 0,
            mtime,
            is_dir: ft.is_dir(),
            is_file: ft.is_file(),
            is_symlink: ft.is_symlink(),
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::FileId;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetCompressedFileSizeW, GetFileInformationByHandle, INVALID_FILE_SIZE,
    };

    /// Volume serial + file index identify a file; the link count comes with them.
    pub fn identity(path: &Path) -> Option<(FileId, u64)> {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_BACKUP_SEMANTICS (directories) | FILE_FLAG_OPEN_REPARSE_POINT (no follow).
        let file = std::fs::OpenOptions::new().access_mode(0).custom_flags(0x0200_0000 | 0x0020_0000).open(path).ok()?;
        // SAFETY: a plain C structure of integers, for which all-zero bytes are a valid value.
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: the handle is valid for the duration of the call and `info` is writable.
        let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle() as _, &mut info) };
        if ok == 0 {
            return None;
        }
        let ino = ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64;
        Some((FileId { dev: info.dwVolumeSerialNumber as u64, ino }, info.nNumberOfLinks as u64))
    }

    /// Size on disk, which accounts for NTFS compression and sparse ranges.
    pub fn allocated(path: &Path) -> Option<u64> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut high = 0u32;
        // SAFETY: `wide` is NUL-terminated and outlives the call.
        let low = unsafe { GetCompressedFileSizeW(wide.as_ptr(), &mut high) };
        if low == INVALID_FILE_SIZE && std::io::Error::last_os_error().raw_os_error() != Some(0) {
            return None;
        }
        Some(((high as u64) << 32) | low as u64)
    }
}

/// File formats whose content is already compressed. Sampling confirms this at scan time; the
/// list only decides what is counted as "already compressed" in reports.
pub fn is_precompressed_name(name: &str) -> bool {
    const EXT: &[&str] = &[
        "zip", "gz", "tgz", "bz2", "xz", "zst", "lz4", "br", "7z", "rar", "jar", "war", "apk", "aar", "whl", "nupkg", "crate", "gem", "png", "jpg",
        "jpeg", "gif", "webp", "avif", "heic", "mp3", "mp4", "mkv", "mov", "webm", "ogg", "flac", "woff", "woff2", "pdf", "deb", "rpm", "dmg", "msi",
    ];
    name.rsplit_once('.').is_some_and(|(_, ext)| EXT.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hard_links_share_an_identity() {
        let dir = tempfile::tempdir().expect("tempdir");
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        std::fs::write(&a, b"hello").expect("write");
        std::fs::hard_link(&a, &b).expect("link");
        let (ma, mb) = (FileMeta::of(&a).expect("a"), FileMeta::of(&b).expect("b"));
        assert_eq!(ma.id, mb.id);
        assert_eq!(ma.nlink, 2);
        assert_eq!(ma.logical, 5);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_not_followed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("big");
        std::fs::write(&target, vec![7u8; 100_000]).expect("write");
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        let meta = FileMeta::of(&link).expect("meta");
        assert!(meta.is_symlink);
        assert_eq!(meta.logical, 0);
    }

    #[test]
    fn precompressed_names() {
        assert!(is_precompressed_name("lib.tar.GZ"));
        assert!(is_precompressed_name("photo.jpeg"));
        assert!(!is_precompressed_name("main.rs"));
        assert!(!is_precompressed_name("Makefile"));
    }
}
