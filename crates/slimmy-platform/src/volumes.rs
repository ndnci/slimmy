//! Mounted filesystems and the capabilities probed on them.

use slimmy_core::model::{Capabilities, Volume};
use std::path::{Path, PathBuf};

/// Pseudo filesystems that never hold user data on disk.
const VIRTUAL: &[&str] = &[
    "proc",
    "sysfs",
    "devtmpfs",
    "devpts",
    "tmpfs",
    "ramfs",
    "cgroup",
    "cgroup2",
    "pstore",
    "bpf",
    "debugfs",
    "tracefs",
    "securityfs",
    "configfs",
    "fusectl",
    "mqueue",
    "hugetlbfs",
    "autofs",
    "binfmt_misc",
    "efivarfs",
    "nsfs",
    "rpc_pipefs",
    "selinuxfs",
    "squashfs",
    "overlay",
    "erofs",
    "devfs",
    "fuse.portal",
    "fuse.gvfsd-fuse",
    "fuse.snapfuse",
    "fuse.lxcfs",
];

const NETWORK: &[&str] =
    &["nfs", "nfs4", "cifs", "smb3", "smbfs", "9p", "ceph", "glusterfs", "afs", "afpfs", "webdav", "davfs", "fuse.sshfs", "fuse.rclone", "fuse.s3fs"];

pub fn is_virtual_fs(fs_type: &str) -> bool {
    VIRTUAL.contains(&fs_type)
}

pub fn is_network_fs(fs_type: &str) -> bool {
    NETWORK.contains(&fs_type)
}

/// Filesystem type reported for mounts served by Slimmy's own FUSE backend.
pub const SLIMMY_FUSE_TYPE: &str = "fuse.slimmy";

/// What a filesystem type is known to support. `reflink` on XFS, ZFS and APFS depends on how the
/// volume was created, so it is confirmed with [`probe_reflink`] before it is relied on.
pub fn capabilities_for(fs_type: &str) -> Capabilities {
    let mut caps = Capabilities { hardlinks: true, sparse: true, fuse: fuse_available(), ..Default::default() };
    match fs_type {
        "btrfs" => {
            caps.native_compression = true;
            caps.per_directory_compression = true;
            caps.reflink = true;
            caps.dedupe_range = true;
        }
        "bcachefs" => {
            caps.native_compression = true;
            caps.per_directory_compression = true;
            caps.reflink = true;
        }
        "zfs" => caps.native_compression = true,
        "xfs" => {
            caps.reflink = true;
            caps.dedupe_range = true;
        }
        "apfs" => caps.reflink = true,
        "ntfs" | "NTFS" => {
            caps.native_compression = true;
            caps.per_directory_compression = true;
        }
        "vfat" | "exfat" | "msdos" | "FAT32" | "exFAT" => {
            caps.hardlinks = false;
            caps.sparse = false;
        }
        _ => {}
    }
    caps
}

/// True when this user can create FUSE mounts: the device exists and a setuid helper is present.
pub fn fuse_available() -> bool {
    cfg!(target_os = "linux") && Path::new("/dev/fuse").exists() && (crate::which("fusermount3").is_some() || crate::which("fusermount").is_some())
}

/// Clone a scratch file inside `dir` to find out whether copy-on-write clones really work there.
/// Creates and removes two small files in `dir`; never call it on a path the user did not
/// approve for modification.
pub fn probe_reflink(dir: &Path) -> bool {
    let a = dir.join(format!(".slimmy-probe-{}-a", std::process::id()));
    let b = dir.join(format!(".slimmy-probe-{}-b", std::process::id()));
    let ok = std::fs::write(&a, [0x5au8; 8192]).is_ok() && crate::safefs::reflink_file(&a, &b).is_ok();
    let _ = std::fs::remove_file(&a);
    let _ = std::fs::remove_file(&b);
    ok
}

/// The volume containing `path`: the one with the longest matching mount point.
pub fn volume_for<'a>(volumes: &'a [Volume], path: &Path) -> Option<&'a Volume> {
    volumes.iter().filter(|v| path.starts_with(&v.mount_point)).max_by_key(|v| v.mount_point.as_os_str().len())
}

/// Volumes holding data, virtual filesystems excluded.
pub fn list_volumes() -> Vec<Volume> {
    let mut volumes = imp::list();
    volumes.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
    volumes.dedup_by(|a, b| a.mount_point == b.mount_point);
    volumes
}

/// Every mount point, including virtual ones. Used to stop a scan at filesystem boundaries.
pub fn all_mount_points() -> Vec<(PathBuf, String)> {
    imp::mount_points()
}

/// `rotational`, `ssd` or `unknown` for the device backing `path` (benchmark metadata).
pub fn disk_kind(path: &Path) -> &'static str {
    imp::disk_kind(path)
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    pub struct Mount {
        pub dev: String,
        pub mount_point: PathBuf,
        pub fs_type: String,
        pub source: String,
        pub options: String,
    }

    fn unescape(field: &str) -> String {
        let bytes = field.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\\' && i + 3 < bytes.len() {
                if let Ok(code) = u8::from_str_radix(&field[i + 1..i + 4], 8) {
                    out.push(code);
                    i += 4;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    pub fn parse_mountinfo(text: &str) -> Vec<Mount> {
        text.lines()
            .filter_map(|line| {
                let (left, right) = line.split_once(" - ")?;
                let left: Vec<&str> = left.split(' ').collect();
                let right: Vec<&str> = right.split(' ').collect();
                Some(Mount {
                    dev: left.get(2)?.to_string(),
                    mount_point: PathBuf::from(unescape(left.get(4)?)),
                    options: left.get(5)?.to_string(),
                    fs_type: right.first()?.to_string(),
                    source: unescape(right.get(1)?),
                })
            })
            .collect()
    }

    fn mounts() -> Vec<Mount> {
        std::fs::read_to_string("/proc/self/mountinfo").map(|t| parse_mountinfo(&t)).unwrap_or_default()
    }

    pub fn mount_points() -> Vec<(PathBuf, String)> {
        mounts().into_iter().map(|m| (m.mount_point, m.fs_type)).collect()
    }

    fn block_dir(dev: &str) -> Option<PathBuf> {
        // Partitions link to their parent disk, where `removable` and `queue/` live.
        let link = std::fs::canonicalize(format!("/sys/dev/block/{dev}")).ok()?;
        if link.join("queue").exists() { Some(link) } else { link.parent().map(Path::to_path_buf) }
    }

    fn removable(m: &Mount) -> bool {
        let flagged = block_dir(&m.dev).and_then(|d| std::fs::read_to_string(d.join("removable")).ok()).is_some_and(|s| s.trim() == "1");
        flagged || m.mount_point.starts_with("/media") || m.mount_point.starts_with("/run/media")
    }

    pub fn disk_kind(path: &Path) -> &'static str {
        let Ok(md) = std::fs::metadata(path) else { return "unknown" };
        let dev = md.dev();
        let key = format!("{}:{}", libc::major(dev), libc::minor(dev));
        match block_dir(&key).and_then(|d| std::fs::read_to_string(d.join("queue/rotational")).ok()) {
            Some(s) if s.trim() == "1" => "rotational",
            Some(_) => "ssd",
            None => "unknown",
        }
    }

    pub fn list() -> Vec<Volume> {
        mounts()
            .into_iter()
            .filter(|m| !is_virtual_fs(&m.fs_type) || m.fs_type == SLIMMY_FUSE_TYPE)
            .filter(|m| !m.mount_point.starts_with("/snap") && !m.mount_point.starts_with("/var/lib/docker"))
            .filter_map(|m| {
                let stat = rustix::fs::statvfs(&m.mount_point).ok()?;
                let total = stat.f_blocks * stat.f_frsize;
                if total == 0 {
                    return None;
                }
                Some(Volume {
                    capabilities: capabilities_for(&m.fs_type),
                    total,
                    available: stat.f_bavail * stat.f_frsize,
                    read_only: m.options.split(',').any(|o| o == "ro"),
                    removable: removable(&m),
                    network: is_network_fs(&m.fs_type),
                    device: m.source,
                    fs_type: m.fs_type,
                    mount_point: m.mount_point,
                })
            })
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_mountinfo_with_escapes() {
            let text = "36 35 259:1 / /mnt/my\\040disk rw,relatime shared:1 - ext4 /dev/nvme0n1p1 rw\n\
                        40 36 0:35 / /proc ro,nosuid - proc proc rw\n";
            let mounts = parse_mountinfo(text);
            assert_eq!(mounts.len(), 2);
            assert_eq!(mounts[0].mount_point, PathBuf::from("/mnt/my disk"));
            assert_eq!(mounts[0].fs_type, "ext4");
            assert_eq!(mounts[0].dev, "259:1");
            assert!(is_virtual_fs(&mounts[1].fs_type));
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;

    fn disks() -> Vec<Volume> {
        sysinfo::Disks::new_with_refreshed_list()
            .iter()
            .map(|d| {
                let fs_type = d.file_system().to_string_lossy().to_string();
                Volume {
                    capabilities: capabilities_for(&fs_type),
                    mount_point: d.mount_point().to_path_buf(),
                    device: d.name().to_string_lossy().to_string(),
                    total: d.total_space(),
                    available: d.available_space(),
                    read_only: d.is_read_only(),
                    removable: d.is_removable(),
                    network: is_network_fs(&fs_type),
                    fs_type,
                }
            })
            .filter(|v| v.total > 0 && !is_virtual_fs(&v.fs_type))
            // macOS exposes system-owned APFS volumes that never hold user projects.
            .filter(|v| !v.mount_point.starts_with("/System/Volumes") || v.mount_point == Path::new("/System/Volumes/Data"))
            .collect()
    }

    pub fn list() -> Vec<Volume> {
        disks()
    }

    pub fn mount_points() -> Vec<(PathBuf, String)> {
        disks().into_iter().map(|v| (v.mount_point, v.fs_type)).collect()
    }

    pub fn disk_kind(path: &Path) -> &'static str {
        let disks = sysinfo::Disks::new_with_refreshed_list();
        let best = disks.iter().filter(|d| path.starts_with(d.mount_point())).max_by_key(|d| d.mount_point().as_os_str().len());
        match best.map(|d| d.kind()) {
            Some(sysinfo::DiskKind::HDD) => "rotational",
            Some(sysinfo::DiskKind::SSD) => "ssd",
            _ => "unknown",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_mount_point_wins() {
        let vol = |mp: &str| Volume {
            mount_point: PathBuf::from(mp),
            device: String::new(),
            fs_type: "ext4".into(),
            total: 1,
            available: 1,
            read_only: false,
            removable: false,
            network: false,
            capabilities: Capabilities::default(),
        };
        let volumes = vec![vol("/"), vol("/home"), vol("/home/user/data")];
        assert_eq!(volume_for(&volumes, Path::new("/home/user/data/x")).map(|v| v.mount_point.clone()), Some(PathBuf::from("/home/user/data")));
        assert_eq!(volume_for(&volumes, Path::new("/home/other")).map(|v| v.mount_point.clone()), Some(PathBuf::from("/home")));
        assert_eq!(volume_for(&volumes, Path::new("/etc")).map(|v| v.mount_point.clone()), Some(PathBuf::from("/")));
    }

    #[test]
    fn capabilities_follow_the_filesystem_not_the_os() {
        assert!(capabilities_for("btrfs").native_compression && capabilities_for("btrfs").reflink);
        assert!(!capabilities_for("ext4").native_compression && !capabilities_for("ext4").reflink);
        assert!(!capabilities_for("zfs").per_directory_compression);
        assert!(!capabilities_for("vfat").hardlinks);
    }

    #[test]
    fn lists_the_root_volume() {
        let volumes = list_volumes();
        assert!(!volumes.is_empty(), "at least one data volume is mounted");
        assert!(volumes.iter().all(|v| !is_virtual_fs(&v.fs_type) || v.fs_type == SLIMMY_FUSE_TYPE));
    }
}
