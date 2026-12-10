//! The storage backends Slimmy can use and what each one offers on a given volume.
//!
//! A backend is only offered when its capability was detected on the volume, and it is only
//! called *validated* when its end-to-end tests have run on that kind of filesystem. Everything
//! else is labelled experimental or unavailable; nothing is promised on assumption.

use serde::{Deserialize, Serialize};
use slimmy_core::model::Volume;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stability {
    /// Covered by end-to-end tests that ran on this kind of filesystem.
    Validated,
    /// Implemented, but not yet proven on real workloads. Opt-in only.
    Experimental,
    /// Not implemented, or not possible on this volume.
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackendId {
    /// Btrfs per-directory compression property, plus recompression of existing files.
    BtrfsCompression,
    /// ZFS dataset compression. Reported and advised on, never changed by Slimmy.
    ZfsCompression,
    /// NTFS file compression.
    NtfsCompression,
    /// Slimmy's own compressed store, served through FUSE at the original path.
    SlimstoreFuse,
    /// Copy-on-write sharing of identical files (Btrfs, XFS, APFS...).
    ReflinkDedup,
}

impl BackendId {
    pub fn id(&self) -> &'static str {
        match self {
            BackendId::BtrfsCompression => "btrfs-compression",
            BackendId::ZfsCompression => "zfs-compression",
            BackendId::NtfsCompression => "ntfs-compression",
            BackendId::SlimstoreFuse => "slimstore-fuse",
            BackendId::ReflinkDedup => "reflink-dedup",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendInfo {
    pub backend: BackendId,
    pub stability: Stability,
    /// Stable identifier of why the backend is not usable here, when it is not.
    pub reason: Option<String>,
    /// New files are optimized as they are written, with no further action.
    pub transparent: bool,
    /// Bringing an existing directory under this backend needs it to be idle.
    pub needs_downtime: bool,
}

/// Every backend with its status on `volume`.
pub fn describe(volume: &Volume) -> Vec<BackendInfo> {
    let caps = &volume.capabilities;
    let unavailable = |backend, reason: &str| BackendInfo {
        backend,
        stability: Stability::Unavailable,
        reason: Some(reason.to_string()),
        transparent: false,
        needs_downtime: false,
    };
    let writable = !volume.read_only && !volume.network;
    let mut out = Vec::new();

    out.push(if volume.fs_type == "btrfs" && writable {
        BackendInfo {
            backend: BackendId::BtrfsCompression,
            stability: Stability::Experimental,
            reason: None,
            transparent: true,
            needs_downtime: false,
        }
    } else {
        unavailable(BackendId::BtrfsCompression, if volume.fs_type == "btrfs" { "volume-not-writable" } else { "not-btrfs" })
    });

    out.push(if volume.fs_type == "zfs" {
        // Compression is a dataset property: changing it affects everything in the dataset, so
        // Slimmy reports it and leaves the decision to the administrator.
        unavailable(BackendId::ZfsCompression, "dataset-wide-setting")
    } else {
        unavailable(BackendId::ZfsCompression, "not-zfs")
    });

    out.push(if volume.fs_type.eq_ignore_ascii_case("ntfs") && cfg!(windows) && writable {
        BackendInfo {
            backend: BackendId::NtfsCompression,
            stability: Stability::Experimental,
            reason: None,
            transparent: true,
            needs_downtime: false,
        }
    } else {
        unavailable(BackendId::NtfsCompression, "not-ntfs")
    });

    out.push(if !cfg!(target_os = "linux") {
        unavailable(BackendId::SlimstoreFuse, "linux-only")
    } else if !caps.fuse {
        unavailable(BackendId::SlimstoreFuse, "fuse-not-available")
    } else if !writable {
        unavailable(BackendId::SlimstoreFuse, "volume-not-writable")
    } else if caps.native_compression {
        // The filesystem already compresses: stacking a store on top would only add overhead.
        unavailable(BackendId::SlimstoreFuse, "native-compression-preferred")
    } else {
        BackendInfo { backend: BackendId::SlimstoreFuse, stability: Stability::Validated, reason: None, transparent: true, needs_downtime: true }
    });

    out.push(if caps.reflink && writable {
        let stability = if caps.dedupe_range { Stability::Experimental } else { Stability::Unavailable };
        let reason = (!caps.dedupe_range).then(|| "no-atomic-extent-sharing".to_string());
        BackendInfo { backend: BackendId::ReflinkDedup, stability, reason, transparent: false, needs_downtime: false }
    } else {
        unavailable(BackendId::ReflinkDedup, "no-copy-on-write")
    });
    out
}

/// The backend to use for transparent compression on `volume`, if any is usable.
pub fn compression_backend(volume: &Volume, allow_experimental: bool) -> Option<BackendId> {
    describe(volume)
        .into_iter()
        .filter(|b| matches!(b.backend, BackendId::BtrfsCompression | BackendId::NtfsCompression | BackendId::SlimstoreFuse))
        .find(|b| b.stability == Stability::Validated || (allow_experimental && b.stability == Stability::Experimental))
        .map(|b| b.backend)
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimmy_core::model::Capabilities;

    fn volume(fs: &str, caps: Capabilities) -> Volume {
        Volume {
            mount_point: "/".into(),
            device: String::new(),
            fs_type: fs.into(),
            total: 1,
            available: 1,
            read_only: false,
            removable: false,
            network: false,
            capabilities: caps,
        }
    }

    #[test]
    fn ext4_gets_the_fuse_store_only_when_fuse_is_usable() {
        let with_fuse = volume("ext4", Capabilities { fuse: true, ..Default::default() });
        assert_eq!(compression_backend(&with_fuse, false), if cfg!(target_os = "linux") { Some(BackendId::SlimstoreFuse) } else { None });
        let without = volume("ext4", Capabilities::default());
        assert_eq!(compression_backend(&without, true), None);
    }

    #[test]
    fn btrfs_prefers_native_compression_and_is_opt_in_while_experimental() {
        let caps = Capabilities {
            fuse: true,
            native_compression: true,
            per_directory_compression: true,
            reflink: true,
            dedupe_range: true,
            ..Default::default()
        };
        let v = volume("btrfs", caps);
        assert_eq!(compression_backend(&v, false), None, "experimental backends are never picked by default");
        assert_eq!(compression_backend(&v, true), Some(BackendId::BtrfsCompression));
        let fuse = describe(&v).into_iter().find(|b| b.backend == BackendId::SlimstoreFuse).unwrap();
        let reason = if cfg!(target_os = "linux") { "native-compression-preferred" } else { "linux-only" };
        assert_eq!(fuse.reason.as_deref(), Some(reason));
    }

    #[test]
    fn zfs_is_never_modified() {
        let v = volume("zfs", Capabilities { native_compression: true, fuse: true, ..Default::default() });
        assert_eq!(compression_backend(&v, true), None);
    }

    #[test]
    fn read_only_and_network_volumes_get_nothing() {
        let mut v = volume("ext4", Capabilities { fuse: true, reflink: true, dedupe_range: true, ..Default::default() });
        v.read_only = true;
        assert!(describe(&v).iter().all(|b| b.stability == Stability::Unavailable));
    }
}
