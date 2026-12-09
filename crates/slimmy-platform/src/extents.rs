//! Physical extents of a file: which parts of it share storage with other files (reflinks,
//! kernel deduplication, snapshots). Used to avoid counting already-shared data as a saving.

use std::fs::File;

/// One run of a file's data on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    /// Offset in the file.
    pub logical: u64,
    /// Offset on the device. Two files whose extents have the same physical offset share them.
    pub physical: u64,
    pub length: u64,
    /// The filesystem reports this extent as referenced by more than one file.
    pub shared: bool,
}

/// The extent map of an open file, or `None` when the filesystem cannot report one.
pub fn extents(file: &File) -> Option<Vec<Extent>> {
    imp::extents(file)
}

/// Bytes of the file stored in extents shared with something else.
pub fn shared_bytes(file: &File) -> Option<u64> {
    Some(extents(file)?.iter().filter(|e| e.shared).map(|e| e.length).sum())
}

/// True when both files are entirely backed by the same physical extents: one is a clone of
/// the other and merging them again would free nothing.
pub fn same_storage(a: &File, b: &File) -> bool {
    match (extents(a), extents(b)) {
        (Some(a), Some(b)) => {
            !a.is_empty()
                && a.len() == b.len()
                && a.iter().zip(&b).all(|(x, y)| x.logical == y.logical && x.physical == y.physical && x.length == y.length)
        }
        _ => false,
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::Extent;
    use std::fs::File;
    use std::os::fd::AsRawFd;

    const FS_IOC_FIEMAP: libc::c_ulong = 0xC020_660B;
    const FIEMAP_EXTENT_LAST: u32 = 0x0001;
    const FIEMAP_EXTENT_UNKNOWN: u32 = 0x0002;
    const FIEMAP_EXTENT_DATA_INLINE: u32 = 0x0200;
    const FIEMAP_EXTENT_SHARED: u32 = 0x2000;
    const BATCH: usize = 128;
    /// A file fragmented beyond this is not worth mapping precisely.
    const MAX_EXTENTS: usize = 1 << 16;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FiemapExtent {
        fe_logical: u64,
        fe_physical: u64,
        fe_length: u64,
        fe_reserved64: [u64; 2],
        fe_flags: u32,
        fe_reserved: [u32; 3],
    }

    #[repr(C)]
    struct Fiemap {
        fm_start: u64,
        fm_length: u64,
        fm_flags: u32,
        fm_mapped_extents: u32,
        fm_extent_count: u32,
        fm_reserved: u32,
        fm_extents: [FiemapExtent; BATCH],
    }

    pub fn extents(file: &File) -> Option<Vec<Extent>> {
        let mut out = Vec::new();
        let mut start = 0u64;
        loop {
            let mut request = Fiemap {
                fm_start: start,
                fm_length: u64::MAX - start,
                fm_flags: 0,
                fm_mapped_extents: 0,
                fm_extent_count: BATCH as u32,
                fm_reserved: 0,
                fm_extents: [FiemapExtent::default(); BATCH],
            };
            // SAFETY: `request` is a properly laid out fiemap structure with room for the
            // `fm_extent_count` extents the kernel may write, and the descriptor is open.
            let rc = unsafe { libc::ioctl(file.as_raw_fd(), FS_IOC_FIEMAP, &mut request) };
            if rc != 0 {
                return None;
            }
            let mapped = (request.fm_mapped_extents as usize).min(BATCH);
            if mapped == 0 {
                return Some(out);
            }
            let mut last = false;
            for extent in &request.fm_extents[..mapped] {
                last |= extent.fe_flags & FIEMAP_EXTENT_LAST != 0;
                start = extent.fe_logical.saturating_add(extent.fe_length);
                // Inline and not-yet-allocated data has no meaningful device offset.
                if extent.fe_flags & (FIEMAP_EXTENT_UNKNOWN | FIEMAP_EXTENT_DATA_INLINE) != 0 {
                    continue;
                }
                out.push(Extent {
                    logical: extent.fe_logical,
                    physical: extent.fe_physical,
                    length: extent.fe_length,
                    shared: extent.fe_flags & FIEMAP_EXTENT_SHARED != 0,
                });
            }
            if last || out.len() > MAX_EXTENTS {
                return Some(out);
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::Extent;
    use std::fs::File;

    pub fn extents(_file: &File) -> Option<Vec<Extent>> {
        None
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn private_files_have_no_shared_extents() {
        // On the build tree's filesystem, not tmpfs, which has no extent map at all.
        let exe = std::env::current_exe().expect("test executable");
        let dir = tempfile::tempdir_in(exe.parent().expect("target directory")).expect("tempdir");
        let path = dir.path().join("data");
        let mut file = File::create(&path).expect("create");
        file.write_all(&vec![7u8; 256 * 1024]).expect("write");
        file.sync_all().expect("sync");
        let copy = dir.path().join("copy");
        std::fs::copy(&path, &copy).expect("copy");
        let a = File::open(&path).expect("open");
        match extents(&a) {
            Some(map) => {
                assert_eq!(map.iter().map(|e| e.length).sum::<u64>(), 256 * 1024);
                let reflinked = crate::safefs::reflink_file(&path, &dir.path().join("clone")).is_ok();
                if reflinked {
                    let clone = File::open(dir.path().join("clone")).expect("open clone");
                    assert!(same_storage(&a, &clone), "a clone shares every extent");
                    assert_eq!(shared_bytes(&a), Some(256 * 1024));
                } else {
                    assert_eq!(shared_bytes(&a), Some(0));
                }
                // `cp` may itself have cloned the file where the filesystem allows it.
                let b = File::open(&copy).expect("open copy");
                assert_eq!(same_storage(&a, &b), shared_bytes(&b) == Some(256 * 1024));
            }
            None => eprintln!("SKIPPED: this filesystem has no extent map"),
        }
    }
}
