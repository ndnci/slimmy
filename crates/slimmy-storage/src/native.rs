//! Native filesystem compression: Btrfs on Linux and NTFS on Windows.
//!
//! Only the directory the user selected is touched. Nothing here changes a mount option or a
//! dataset property.

#[cfg_attr(windows, allow(unused_imports))]
use slimmy_core::{Error, Result};
use std::path::Path;

/// Called for each file with its size; an error aborts the run at that safe point.
pub type Progress<'a> = &'a mut dyn FnMut(u64, &Path) -> Result<()>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NativeReport {
    pub files: u64,
    pub bytes: u64,
    /// Files that could not be recompressed (in use, no permission). They stay as they were.
    pub skipped: u64,
}

/// Compress `dir` with the filesystem's own mechanism: mark it so that new files are compressed
/// as they are written, then recompress the files already there. Content is never modified.
pub fn enable(dir: &Path, algorithm: &str, progress: Progress<'_>) -> Result<NativeReport> {
    imp::enable(dir, algorithm, progress)
}

/// Stop compressing new files in `dir`. Existing files stay compressed until rewritten.
pub fn disable(dir: &Path) -> Result<()> {
    imp::disable(dir)
}

/// The compression algorithm set on `dir`, if any.
pub fn status(dir: &Path) -> Option<String> {
    imp::status(dir)
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use slimmy_core::error::IoContext;
    use std::ffi::CString;
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;

    const PROPERTY: &[u8] = b"btrfs.compression\0";
    // _IOW(0x94, 16, struct btrfs_ioctl_defrag_range_args), from <linux/btrfs.h>.
    const BTRFS_IOC_DEFRAG_RANGE: libc::c_ulong = 0x4030_9410;
    const BTRFS_DEFRAG_RANGE_COMPRESS: u64 = 1;
    const BTRFS_SUPER_MAGIC: i64 = 0x9123_683E;

    #[repr(C)]
    struct DefragRange {
        start: u64,
        len: u64,
        flags: u64,
        extent_thresh: u32,
        compress_type: u32,
        unused: [u32; 4],
    }

    fn compress_type(algorithm: &str) -> Result<u32> {
        match algorithm {
            "zlib" => Ok(1),
            "lzo" => Ok(2),
            "zstd" => Ok(3),
            other => Err(Error::Invalid(format!("Btrfs does not support the {other:?} algorithm"))),
        }
    }

    fn cpath(path: &Path) -> Result<CString> {
        CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::Invalid("path contains NUL".into()))
    }

    fn require_btrfs(dir: &Path) -> Result<()> {
        let c = cpath(dir)?;
        // SAFETY: a plain C structure of integers, for which all-zero bytes are a valid value.
        let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
        // SAFETY: the path is NUL-terminated and `stat` is a writable statfs structure.
        if unsafe { libc::statfs(c.as_ptr(), &mut stat) } != 0 {
            return Err(Error::io(dir.display().to_string(), std::io::Error::last_os_error()));
        }
        if stat.f_type as i64 != BTRFS_SUPER_MAGIC {
            return Err(Error::Unsupported(format!("{} is not on a Btrfs filesystem", dir.display())));
        }
        Ok(())
    }

    fn set_property(path: &Path, value: &[u8]) -> std::io::Result<()> {
        let c = CString::new(path.as_os_str().as_bytes()).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
        // SAFETY: both strings are NUL-terminated and `value` is valid for its length.
        let rc = unsafe { libc::lsetxattr(c.as_ptr(), PROPERTY.as_ptr().cast(), value.as_ptr().cast(), value.len(), 0) };
        if rc == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }

    fn recompress(path: &Path, compress: u32) -> std::io::Result<()> {
        let file = std::fs::OpenOptions::new().read(true).write(true).open(path)?;
        let args =
            DefragRange { start: 0, len: u64::MAX, flags: BTRFS_DEFRAG_RANGE_COMPRESS, extent_thresh: 0, compress_type: compress, unused: [0; 4] };
        // SAFETY: `args` matches the kernel's structure and the descriptor is open for writing.
        let rc = unsafe { libc::ioctl(file.as_raw_fd(), BTRFS_IOC_DEFRAG_RANGE as _, &args) };
        if rc == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }

    pub fn enable(dir: &Path, algorithm: &str, progress: Progress<'_>) -> Result<NativeReport> {
        let compress = compress_type(algorithm)?;
        require_btrfs(dir)?;
        let device = std::fs::symlink_metadata(dir).at(dir)?.dev();
        let mut report = NativeReport::default();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(current) = stack.pop() {
            // New files inherit the property from their directory.
            set_property(&current, algorithm.as_bytes()).at(&current)?;
            for entry in std::fs::read_dir(&current).at(&current)?.flatten() {
                let path = entry.path();
                let Ok(md) = std::fs::symlink_metadata(&path) else { continue };
                if md.dev() != device {
                    continue;
                }
                if md.is_dir() {
                    stack.push(path);
                } else if md.is_file() {
                    progress(md.len(), &path)?;
                    if set_property(&path, algorithm.as_bytes()).and_then(|_| recompress(&path, compress)).is_ok() {
                        report.files += 1;
                        report.bytes += md.len();
                    } else {
                        report.skipped += 1;
                    }
                }
            }
        }
        Ok(report)
    }

    pub fn disable(dir: &Path) -> Result<()> {
        require_btrfs(dir)?;
        // An empty value clears the property; files already compressed stay readable as is.
        set_property(dir, b"").at(dir)
    }

    pub fn status(dir: &Path) -> Option<String> {
        let c = CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut value = [0u8; 32];
        // SAFETY: strings are NUL-terminated; the buffer is valid for its length.
        let n = unsafe { libc::lgetxattr(c.as_ptr(), PROPERTY.as_ptr().cast(), value.as_mut_ptr().cast(), value.len()) };
        (n > 0).then(|| String::from_utf8_lossy(&value[..n as usize]).into_owned())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn refuses_to_act_outside_btrfs() {
            let dir = tempfile::tempdir().unwrap();
            if require_btrfs(dir.path()).is_ok() {
                return; // The temporary directory happens to be on Btrfs; covered by the CI job.
            }
            assert!(matches!(enable(dir.path(), "zstd", &mut |_, _| Ok(())), Err(Error::Unsupported(_))));
            assert!(matches!(disable(dir.path()), Err(Error::Unsupported(_))));
            assert_eq!(status(dir.path()), None);
        }

        #[test]
        fn rejects_unknown_algorithms_before_touching_anything() {
            let dir = tempfile::tempdir().unwrap();
            assert!(matches!(enable(dir.path(), "brotli", &mut |_, _| Ok(())), Err(Error::Invalid(_))));
        }

        /// Runs only where `SLIMMY_TEST_BTRFS_DIR` points to a writable directory on a real
        /// Btrfs filesystem (the CI filesystem job creates one on a loop device).
        #[test]
        fn compresses_a_directory_on_real_btrfs() {
            let Some(base) = std::env::var_os("SLIMMY_TEST_BTRFS_DIR") else { return };
            let dir = tempfile::tempdir_in(base).unwrap();
            let existing = dir.path().join("existing.txt");
            let data = "compressible line of text\n".repeat(200_000);
            std::fs::write(&existing, &data).unwrap();
            let report = enable(dir.path(), "zstd", &mut |_, _| Ok(())).unwrap();
            assert_eq!((report.files, report.skipped), (1, 0));
            assert_eq!(status(dir.path()).as_deref(), Some("zstd"));
            assert_eq!(std::fs::read_to_string(&existing).unwrap(), data, "content is untouched");
            // A file created afterwards inherits the property.
            let fresh = dir.path().join("fresh.txt");
            std::fs::write(&fresh, &data).unwrap();
            assert_eq!(status(&fresh).as_deref(), Some("zstd"));
            disable(dir.path()).unwrap();
            assert_eq!(status(dir.path()), None);
            assert_eq!(std::fs::read_to_string(&existing).unwrap(), data);
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use slimmy_core::error::IoContext;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::IO::DeviceIoControl;

    const FSCTL_SET_COMPRESSION: u32 = 0x0009_C040;
    const FSCTL_GET_COMPRESSION: u32 = 0x0009_003C;
    const COMPRESSION_FORMAT_NONE: u16 = 0;
    const COMPRESSION_FORMAT_DEFAULT: u16 = 1;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    fn set(path: &Path, format: u16) -> std::io::Result<()> {
        let file = std::fs::OpenOptions::new().read(true).write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)?;
        let mut returned = 0u32;
        // SAFETY: the handle is open, the input buffer is a valid u16 and no output is expected.
        let ok = unsafe {
            DeviceIoControl(
                file.as_raw_handle() as _,
                FSCTL_SET_COMPRESSION,
                (&format as *const u16).cast(),
                2,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }

    pub fn enable(dir: &Path, _algorithm: &str, progress: Progress<'_>) -> Result<NativeReport> {
        let mut report = NativeReport::default();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(current) = stack.pop() {
            set(&current, COMPRESSION_FORMAT_DEFAULT).at(&current)?;
            for entry in std::fs::read_dir(&current).at(&current)?.flatten() {
                let path = entry.path();
                let Ok(md) = std::fs::symlink_metadata(&path) else { continue };
                if md.is_dir() {
                    stack.push(path);
                } else if md.is_file() {
                    progress(md.len(), &path)?;
                    if set(&path, COMPRESSION_FORMAT_DEFAULT).is_ok() {
                        report.files += 1;
                        report.bytes += md.len();
                    } else {
                        report.skipped += 1;
                    }
                }
            }
        }
        Ok(report)
    }

    pub fn disable(dir: &Path) -> Result<()> {
        set(dir, COMPRESSION_FORMAT_NONE).at(dir)
    }

    pub fn status(dir: &Path) -> Option<String> {
        let file = std::fs::OpenOptions::new().read(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(dir).ok()?;
        let mut format = 0u16;
        let mut returned = 0u32;
        // SAFETY: the handle is open and the output buffer is a valid, writable u16.
        let ok = unsafe {
            DeviceIoControl(
                file.as_raw_handle() as _,
                FSCTL_GET_COMPRESSION,
                std::ptr::null(),
                0,
                (&mut format as *mut u16).cast(),
                2,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        (ok != 0 && format != COMPRESSION_FORMAT_NONE).then(|| "lznt1".to_string())
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod imp {
    use super::*;

    pub fn enable(dir: &Path, _algorithm: &str, _progress: Progress<'_>) -> Result<NativeReport> {
        Err(Error::Unsupported(format!("native compression of {} on this platform", dir.display())))
    }

    pub fn disable(dir: &Path) -> Result<()> {
        Err(Error::Unsupported(format!("native compression of {} on this platform", dir.display())))
    }

    pub fn status(_dir: &Path) -> Option<String> {
        None
    }
}
