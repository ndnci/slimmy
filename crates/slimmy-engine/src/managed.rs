//! The on-disk record of what Slimmy manages.
//!
//! Each managed directory has a *container*: a directory holding the compressed store, an
//! `ORIGIN.json` saying where the store belongs, and, while a migration is in flight, a
//! `JOURNAL.json`. These plain files are the source of truth. The SQLite state database only
//! holds history and caches, so losing it never loses track of anyone's data.
//!
//! Folders that share a store (the same build directory in the worktrees of one Git
//! repository, ADR 0015) live in a *group container* instead: its `GROUP.json` says what the
//! group is for, `store/` holds one top-level directory per folder, and `members/<id>/` holds
//! each folder's own `ORIGIN.json`, `JOURNAL.json` and migration leftovers, exactly as a
//! container of its own would.

use crate::layout::Layout;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use slimmy_core::error::IoContext;
use slimmy_core::model::Volume;
use slimmy_core::{Error, Result};
use slimmy_platform::safefs;
use slimmy_storage::backend::BackendId;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const ORIGIN_FILE: &str = "ORIGIN.json";
pub const JOURNAL_FILE: &str = "JOURNAL.json";
/// The path a container was made for, written before anything else: a container that lost its
/// journal and its origin still knows where its content belongs.
pub const TARGET_FILE: &str = "TARGET.json";
/// The store proper, inside its container.
pub const STORE_DIR: &str = "store";
pub const MOUNT_LOG: &str = "mount.log";
/// What a group container is for; its presence makes a container a group.
pub const GROUP_FILE: &str = "GROUP.json";
/// The folder records of a group, one directory per member.
pub const MEMBERS_DIR: &str = "members";
const FORMAT_VERSION: u32 = 1;

/// Where a store came from and how it was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub version: u32,
    pub id: String,
    /// The directory the store is served at.
    pub path: PathBuf,
    pub backend: BackendId,
    /// Seconds since the Unix epoch.
    pub created_at: i64,
    pub rule: Option<String>,
    pub ecosystem: Option<String>,
    pub files: u64,
    pub logical_bytes: u64,
    /// Bytes allocated by the directory before it was adopted, and by its container right
    /// after. Both measured on disk.
    pub physical_before: u64,
    pub physical_after: u64,
    pub codec: String,
    pub level: i32,
    /// The group whose store holds this directory, next to the same directory of the other
    /// worktrees of its repository. `None`: the directory has a store of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Identity of the underlying mount point, recorded before it is covered by FUSE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<PlaceholderIdentity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlaceholderIdentity {
    device: u64,
    inode: u64,
    created: std::time::SystemTime,
}

impl PlaceholderIdentity {
    #[cfg(unix)]
    pub(crate) fn read(path: &Path) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let md = std::fs::symlink_metadata(path).ok()?;
        if !md.is_dir() || md.mode() & 0o777 != 0 || md.uid() != slimmy_platform::current_uid() {
            return None;
        }
        Some(Self { device: md.dev(), inode: md.ino(), created: md.created().ok()? })
    }

    #[cfg(not(unix))]
    pub(crate) fn read(_: &Path) -> Option<Self> {
        None
    }
}

/// What a group container is for: one directory (`relative`) of the checkouts of one Git
/// repository (`repository`, its main working tree).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupRecord {
    pub version: u32,
    pub id: String,
    pub repository: PathBuf,
    pub relative: PathBuf,
    /// Seconds since the Unix epoch.
    pub created_at: i64,
    pub codec: String,
    pub level: i32,
}

/// A managed directory and the place its record lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Managed {
    pub origin: Origin,
    /// The container directory (store backend) or the record file (native backend).
    pub location: PathBuf,
}

impl Managed {
    pub fn store_dir(&self) -> PathBuf {
        self.group_dir().unwrap_or_else(|| self.location.clone()).join(STORE_DIR)
    }

    pub fn mount_log(&self) -> PathBuf {
        self.group_dir().unwrap_or_else(|| self.location.clone()).join(MOUNT_LOG)
    }

    /// The group container, for a directory that shares its store.
    pub fn group_dir(&self) -> Option<PathBuf> {
        self.origin.group.as_ref()?;
        group_of_member(&self.location)
    }

    pub fn is_store(&self) -> bool {
        self.origin.backend == BackendId::SlimstoreFuse
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Operation {
    Adopt,
    Restore,
}

/// How far a migration got. Each stage is written durably *before* the step it announces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// Adopt: the directory is being copied into the store. The original is untouched.
    Importing,
    /// Adopt: the original is being set aside and the store mounted in its place.
    Switching,
    /// Adopt, in place: the original was set aside behind a sealed placeholder and its files
    /// are moving into the store one verified batch at a time. Each file is either still in
    /// the set-aside original or durably in the store; recovery finishes the move.
    Draining,
    /// Adopt: the store is serving the path; only the set-aside original remains to remove.
    Committed,
    /// Restore: the store is being written out next to the path. The store is untouched.
    Exporting,
    /// Restore: the exported copy is being moved into place.
    Replacing,
    /// Restore: the plain directory is back; only the store remains to remove.
    Restored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub version: u32,
    pub operation: Operation,
    pub stage: Stage,
    pub id: String,
    pub path: PathBuf,
    /// Adopt: where the original directory waits until the switch is committed.
    /// Restore: where the exported copy is built.
    pub sidecar: PathBuf,
    /// Seconds since the Unix epoch.
    pub started_at: i64,
}

impl Journal {
    pub fn new(operation: Operation, stage: Stage, id: &str, path: &Path, sidecar: &Path) -> Journal {
        Journal {
            version: FORMAT_VERSION,
            operation,
            stage,
            id: id.to_string(),
            path: path.to_path_buf(),
            sidecar: sidecar.to_path_buf(),
            started_at: slimmy_platform::now(),
        }
    }

    pub fn load(container: &Path) -> Option<Journal> {
        read_json(&container.join(JOURNAL_FILE)).ok()
    }

    /// Record `stage` durably. Returns only once it would survive a power cut.
    pub fn advance(&mut self, container: &Path, stage: Stage) -> Result<()> {
        self.stage = stage;
        write_json(&container.join(JOURNAL_FILE), self)
    }

    pub fn finish(container: &Path) -> Result<()> {
        let path = container.join(JOURNAL_FILE);
        match std::fs::remove_file(&path) {
            Ok(()) => safefs::fsync_dir(container),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(Error::io(path.display().to_string(), e)),
        }
    }
}

impl Origin {
    #[allow(clippy::too_many_arguments)]
    pub fn new(id: &str, path: &Path, backend: BackendId, rule: Option<String>, ecosystem: Option<String>, codec: &str, level: i32) -> Origin {
        Origin {
            version: FORMAT_VERSION,
            id: id.to_string(),
            path: path.to_path_buf(),
            backend,
            created_at: slimmy_platform::now(),
            rule,
            ecosystem,
            files: 0,
            logical_bytes: 0,
            physical_before: 0,
            physical_after: 0,
            codec: codec.to_string(),
            level,
            group: None,
            placeholder: None,
        }
    }
}

/// Write JSON so that the file is either the old version or the new one, never a torn mix:
/// temporary file, fsync, rename, fsync of the directory.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let dir = path.parent().ok_or_else(|| Error::Invalid(format!("{} has no parent", path.display())))?;
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_vec_pretty(value)?;
    let mut file = std::fs::File::create(&tmp).at(&tmp)?;
    file.write_all(&text).at(&tmp)?;
    file.write_all(b"\n").at(&tmp)?;
    file.sync_all().at(&tmp)?;
    std::fs::rename(&tmp, path).at(path)?;
    safefs::fsync_dir(dir)
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read(path).at(path)?;
    serde_json::from_slice(&text).map_err(|e| Error::Integrity(format!("{}: {e}", path.display())))
}

/// A short identifier, unique per adoption.
pub fn new_id(path: &Path) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(path.as_os_str().as_encoded_bytes());
    hasher.update(&std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0).to_le_bytes());
    hasher.update(&std::process::id().to_le_bytes());
    hasher.finalize().to_hex()[..16].to_string()
}

/// Every directory that may hold containers: the data directory's own, plus one per volume.
pub fn store_roots(layout: &Layout, volumes: &[Volume], uid: u32) -> Vec<PathBuf> {
    let mut roots = vec![layout.stores_dir()];
    for volume in volumes {
        let root = Layout::volume_stores_dir(&volume.mount_point, uid);
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    roots
}

/// Containers found below the store roots, whatever their state, and the member records of
/// group containers: everything that may hold a journal or an origin.
pub fn containers(layout: &Layout, volumes: &[Volume], uid: u32) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in store_roots(layout, volumes, uid) {
        let Ok(entries) = std::fs::read_dir(&root) else { continue };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let container = entry.path();
            if container.join(GROUP_FILE).exists() {
                out.extend(members_of(&container));
            } else {
                out.push(container);
            }
        }
    }
    out.sort();
    out
}

/// Group containers below the store roots, with what each is for.
pub fn groups(layout: &Layout, volumes: &[Volume], uid: u32) -> Vec<(PathBuf, GroupRecord)> {
    let mut out = Vec::new();
    for root in store_roots(layout, volumes, uid) {
        let Ok(entries) = std::fs::read_dir(&root) else { continue };
        for entry in entries.flatten() {
            let container = entry.path();
            if let Ok(record) = read_json::<GroupRecord>(&container.join(GROUP_FILE)) {
                out.push((container, record));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The member record directories of a group container.
pub fn members_of(group: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(group.join(MEMBERS_DIR)) else { return Vec::new() };
    let mut out: Vec<PathBuf> = entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect();
    out.sort();
    out
}

/// The group container a member record directory belongs to.
pub fn group_of_member(member: &Path) -> Option<PathBuf> {
    let members = member.parent()?;
    let group = members.parent()?;
    (members.file_name().is_some_and(|n| n == MEMBERS_DIR) && group.join(GROUP_FILE).exists()).then(|| group.to_path_buf())
}

/// Everything Slimmy manages, read from the containers and native records themselves.
pub fn list(layout: &Layout, volumes: &[Volume], uid: u32) -> Vec<Managed> {
    let mut out: Vec<Managed> = containers(layout, volumes, uid)
        .into_iter()
        .filter_map(|container| read_json::<Origin>(&container.join(ORIGIN_FILE)).ok().map(|origin| Managed { origin, location: container }))
        .collect();
    if let Ok(entries) = std::fs::read_dir(layout.native_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|x| x == "json")
                && let Ok(origin) = read_json::<Origin>(&path)
            {
                out.push(Managed { origin, location: path });
            }
        }
    }
    out.sort_by(|a, b| a.origin.path.cmp(&b.origin.path));
    out
}

pub fn find(layout: &Layout, volumes: &[Volume], uid: u32, path: &Path) -> Option<Managed> {
    list(layout, volumes, uid).into_iter().find(|m| m.origin.path == path)
}

#[cfg(unix)]
fn device_of(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|md| md.dev())
}

#[cfg(not(unix))]
fn device_of(path: &Path) -> Option<u64> {
    slimmy_platform::fsmeta::FileMeta::of(path).ok().map(|md| md.id.dev)
}

/// Create the container for a new store of `target`, on the filesystem `target` is on: that is
/// the disk whose space is to be saved, and renames between the two must stay atomic.
pub fn create_container(layout: &Layout, volumes: &[Volume], uid: u32, target: &Path, id: &str) -> Result<PathBuf> {
    let root = store_root_for(layout, volumes, uid, target)?;
    let container = root.join(id);
    std::fs::create_dir(&container).at(&container)?;
    safefs::create_private_dir(&container)?;
    write_json(&container.join(TARGET_FILE), &TargetRecord { path: target.to_path_buf() })?;
    Ok(container)
}

/// Create an empty group container for `record`, where the stores of `target` belong.
pub fn create_group(layout: &Layout, volumes: &[Volume], uid: u32, target: &Path, record: &GroupRecord) -> Result<PathBuf> {
    let root = store_root_for(layout, volumes, uid, target)?;
    let container = root.join(&record.id);
    std::fs::create_dir(&container).at(&container)?;
    safefs::create_private_dir(&container)?;
    safefs::create_private_dir(&container.join(MEMBERS_DIR))?;
    write_json(&container.join(GROUP_FILE), record)?;
    Ok(container)
}

/// Create the record directory of a new member of `group`, for the folder `target`.
pub fn create_member_dir(group: &Path, id: &str, target: &Path) -> Result<PathBuf> {
    let dir = group.join(MEMBERS_DIR).join(id);
    std::fs::create_dir(&dir).at(&dir)?;
    safefs::create_private_dir(&dir)?;
    write_json(&dir.join(TARGET_FILE), &TargetRecord { path: target.to_path_buf() })?;
    Ok(dir)
}

/// The directory below which the containers of `target`'s stores live: on the filesystem
/// `target` is on.
pub fn store_root_for(layout: &Layout, volumes: &[Volume], uid: u32, target: &Path) -> Result<PathBuf> {
    let parent = target.parent().ok_or_else(|| Error::Refused("a filesystem root cannot be managed".into()))?;
    let device = device_of(parent).ok_or_else(|| Error::NotFound(parent.display().to_string()))?;
    safefs::create_private_dir(&layout.stores_dir())?;
    let root = if device_of(&layout.stores_dir()) == Some(device) {
        layout.stores_dir()
    } else {
        let volume = slimmy_platform::volumes::volume_for(volumes, target)
            .ok_or_else(|| Error::Unsupported(format!("no known volume holds {}", target.display())))?;
        let root = Layout::volume_stores_dir(&volume.mount_point, uid);
        safefs::create_private_dir(&root)
            .map_err(|e| Error::Unsupported(format!("no place for a store on the volume of {}: {e}", target.display())))?;
        if device_of(&root) != Some(device) {
            return Err(Error::Unsupported(format!("no place for a store on the filesystem of {}", target.display())));
        }
        root
    };
    Ok(root)
}

/// The content of `TARGET.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetRecord {
    pub path: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_records_are_replaced_whole_and_garbage_is_an_integrity_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut journal = Journal::new(Operation::Adopt, Stage::Importing, "abc", Path::new("/p/target"), Path::new("/p/.target.orig"));
        journal.advance(tmp.path(), Stage::Importing).expect("write");
        journal.advance(tmp.path(), Stage::Switching).expect("write");
        assert_eq!(Journal::load(tmp.path()).map(|j| j.stage), Some(Stage::Switching));
        assert!(!tmp.path().join("JOURNAL.json.tmp").exists());
        std::fs::write(tmp.path().join(JOURNAL_FILE), b"{ torn").expect("corrupt");
        assert_eq!(Journal::load(tmp.path()), None);
        assert_eq!(read_json::<Journal>(&tmp.path().join(JOURNAL_FILE)).unwrap_err().code(), "integrity");
        Journal::finish(tmp.path()).expect("finish");
        Journal::finish(tmp.path()).expect("finishing twice is fine");
        assert!(!tmp.path().join(JOURNAL_FILE).exists());
    }

    #[test]
    fn containers_live_with_their_data_and_are_listed_from_disk() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let layout = Layout::under(&tmp.path().join("slimmy"));
        let target = tmp.path().join("project/target");
        std::fs::create_dir_all(&target).expect("mkdir");
        let id = new_id(&target);
        assert_ne!(id, new_id(&target), "identifiers are not reused");
        let container = create_container(&layout, &[], 1000, &target, &id).expect("container");
        assert_eq!(container, layout.stores_dir().join(&id));
        assert!(list(&layout, &[], 1000).is_empty(), "no origin yet: not managed yet");
        let origin = Origin::new(&id, &target, BackendId::SlimstoreFuse, Some("rust.target".into()), Some("rust".into()), "zstd", 3);
        write_json(&container.join(ORIGIN_FILE), &origin).expect("origin");
        let managed = list(&layout, &[], 1000);
        assert_eq!(managed.len(), 1);
        assert_eq!(managed[0].origin, origin);
        assert_eq!(managed[0].store_dir(), container.join("store"));
        assert_eq!(find(&layout, &[], 1000, &target).map(|m| m.location), Some(container));
        assert!(find(&layout, &[], 1000, Path::new("/elsewhere")).is_none());
    }
}
