//! Savings estimates. Every figure produced here comes from compressing real blocks of the
//! target with the settings the store would use; it is still an estimate and is labelled so.

use crate::measure::SamplePoint;
use slimmy_compression::Settings;
use slimmy_compression::estimate::Sample;
use slimmy_core::model::{SizeInfo, Volume};
use std::io::{Read, Seek, SeekFrom};

/// Bookkeeping the compressed store adds, per file, per directory and per stored block
/// (chunk header, log record, index rows). Checked against real stores by the engine's tests.
const STORE_BYTES_PER_FILE: u64 = 360;
const STORE_BYTES_PER_DIR: u64 = 260;
const STORE_BYTES_PER_BLOCK: u64 = 96;

/// How a target on a given volume would be optimized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// The filesystem compresses in place.
    Native,
    /// The tree moves into a compressed store served through FUSE.
    Store,
    /// Nothing applies here.
    None,
}

/// `native` says whether the filesystem's own compression may be used; it is off until that
/// backend is validated on the platform. A store is never stacked on a filesystem that
/// compresses by itself, so such a volume then gets no estimate at all.
pub fn backend_for(volume: Option<&Volume>, link_source: bool, native: bool) -> Backend {
    match volume {
        Some(v) if v.read_only => Backend::None,
        Some(v) if v.capabilities.native_compression => {
            if native && v.capabilities.per_directory_compression {
                Backend::Native
            } else {
                Backend::None
            }
        }
        // A tree other trees link into cannot move to another filesystem.
        Some(v) if v.capabilities.fuse && !link_source => Backend::Store,
        _ => Backend::None,
    }
}

/// Compress the blocks around the sample points. Unreadable files are skipped: they simply do
/// not contribute to the ratio.
pub fn sample(points: &[SamplePoint], block_size: usize, settings: &Settings, mut tick: impl FnMut(u64) -> bool) -> Sample {
    let mut total = Sample::default();
    let mut buffer = vec![0u8; block_size];
    for point in points {
        let Ok(mut file) = slimmy_platform::fsmeta::open_unnoticed(&point.path) else { continue };
        let offset = point.offset / block_size as u64 * block_size as u64;
        if file.seek(SeekFrom::Start(offset)).is_err() {
            continue;
        }
        let mut filled = 0;
        while filled < block_size {
            match file.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        if filled == 0 {
            continue;
        }
        if let Ok((_, packed)) = slimmy_compression::compress(settings, &buffer[..filled]) {
            total.add(Sample { sampled: filled as u64, compressed: packed.len() as u64 });
        }
        if !tick(filled as u64) {
            break;
        }
    }
    total
}

/// Physical bytes compression is expected to free for a target, given the sampled ratio.
pub fn compression_savings(size: &SizeInfo, sample: Sample, backend: Backend, link_source: bool, block_size: u64) -> u64 {
    if sample.sampled == 0 || size.physical == 0 {
        return 0;
    }
    let ratio = sample.ratio().min(1.0);
    match backend {
        Backend::None => 0,
        Backend::Native => {
            // Compression happens per inode: for a tree others link into, every name benefits
            // and the whole allocation shrinks. Elsewhere only what the tree owns alone is
            // counted, so nothing is claimed twice and cloned extents are left shared.
            let base = if link_source { size.physical } else { size.exclusive() };
            (base as f64 * (1.0 - ratio)) as u64
        }
        Backend::Store => {
            // Everything the tree holds has to be written to the store, including data that
            // hard links keep alive elsewhere; only what the tree owned alone is freed.
            let blocks = size.files + size.logical / block_size.max(1);
            let stored = (size.logical as f64 * ratio) as u64
                + size.files * STORE_BYTES_PER_FILE
                + size.dirs * STORE_BYTES_PER_DIR
                + blocks * STORE_BYTES_PER_BLOCK;
            size.exclusive().saturating_sub(stored)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(logical: u64, physical: u64, shared: u64, files: u64) -> SizeInfo {
        SizeInfo { logical, physical, shared, files, dirs: files / 20 + 1, precompressed: 0 }
    }

    #[test]
    fn nothing_sampled_means_nothing_promised() {
        let s = size(1 << 30, 1 << 30, 0, 1000);
        assert_eq!(compression_savings(&s, Sample::default(), Backend::Store, false, 131072), 0);
        assert_eq!(compression_savings(&s, Sample { sampled: 100, compressed: 30 }, Backend::None, false, 131072), 0);
    }

    #[test]
    fn a_store_only_frees_what_the_tree_owned_alone() {
        let sample = Sample { sampled: 1000, compressed: 400 };
        let own = size(1 << 30, 1 << 30, 0, 10_000);
        let saved = compression_savings(&own, sample, Backend::Store, false, 131072);
        assert!(saved > (1u64 << 30) * 55 / 100 && saved < (1u64 << 30) * 60 / 100, "{saved}");
        // The same tree made almost entirely of hard links to a package store: copying it into
        // a store would cost more than it frees.
        let linked = size(1 << 30, 1 << 30, (1 << 30) - (1 << 20), 10_000);
        assert_eq!(compression_savings(&linked, sample, Backend::Store, false, 131072), 0);
    }

    #[test]
    fn incompressible_data_and_tiny_files_are_not_oversold() {
        let already = Sample { sampled: 1000, compressed: 1000 };
        let s = size(1 << 30, 1 << 30, 0, 100);
        assert_eq!(compression_savings(&s, already, Backend::Native, false, 131072), 0);
        assert_eq!(compression_savings(&s, already, Backend::Store, false, 131072), 0);
        // 100 000 files of 100 bytes: each occupies a 4 KiB block on disk. Packing them does
        // save space, but the store's own bookkeeping is charged against it.
        let tiny = size(10_000_000, 409_600_000, 0, 100_000);
        let saved = compression_savings(&tiny, Sample { sampled: 1000, compressed: 600 }, Backend::Store, false, 131072);
        assert!(saved > 300_000_000 && saved < 409_600_000 - 6_000_000 - 100_000 * 360, "{saved}");
    }

    #[test]
    fn native_compression_counts_link_sources_in_full() {
        let sample = Sample { sampled: 1000, compressed: 500 };
        let store = size(1 << 30, 1 << 30, 1 << 30, 1000);
        assert_eq!(compression_savings(&store, sample, Backend::Native, false, 131072), 0);
        assert_eq!(compression_savings(&store, sample, Backend::Native, true, 131072), 1 << 29);
    }

    #[test]
    fn backends_follow_volume_capabilities() {
        use slimmy_core::model::Capabilities;
        let volume = |caps: Capabilities, read_only: bool| Volume {
            mount_point: "/".into(),
            device: "d".into(),
            fs_type: "x".into(),
            total: 1,
            available: 1,
            read_only,
            removable: false,
            network: false,
            capabilities: caps,
        };
        let native = Capabilities { native_compression: true, per_directory_compression: true, fuse: true, ..Default::default() };
        let fuse = Capabilities { fuse: true, ..Default::default() };
        assert_eq!(backend_for(Some(&volume(native, false)), true, true), Backend::Native);
        assert_eq!(backend_for(Some(&volume(fuse, false)), false, true), Backend::Store);
        assert_eq!(backend_for(Some(&volume(fuse, false)), true, true), Backend::None);
        assert_eq!(backend_for(Some(&volume(fuse, true)), false, true), Backend::None);
        assert_eq!(backend_for(Some(&volume(Capabilities::default(), false)), false, true), Backend::None);
        assert_eq!(backend_for(None, false, true), Backend::None);
        assert_eq!(backend_for(Some(&volume(native, false)), false, false), Backend::None, "no store on top of native compression");
        assert_eq!(backend_for(Some(&volume(native, false)), true, false), Backend::None);
    }
}
