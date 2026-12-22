//! Diagnose and explicitly recover stores that can no longer be served at their recorded paths.

use super::{Context, sync_parent};
use crate::managed::{self, JOURNAL_FILE, Journal, Managed, ORIGIN_FILE, Operation, Origin, PlaceholderIdentity, Stage};
use crate::{Engine, Layout};
use serde::{Deserialize, Serialize};
use slimmy_core::error::IoContext;
use slimmy_core::model::Volume;
use slimmy_core::paths::{canonical, expand_tilde};
use slimmy_core::{Error, Result};
use slimmy_fuse::mount::{self, MountState};
use slimmy_platform::fsmeta::FileMeta;
use slimmy_platform::{safefs, volumes};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) const RELOCATION: &str = "RELOCATION.json";

#[derive(Debug, Clone, Serialize)]
pub struct RelocationCandidate {
    pub path: PathBuf,
    /// The sealed directory has the same filesystem identity as at adoption.
    pub matched_identity: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetachedStore {
    pub path: PathBuf,
    pub store: PathBuf,
    pub member: Option<String>,
    /// Allocated bytes attributed to this record. Shared blocks may remain after discarding it.
    pub disk_bytes: u64,
    pub state: &'static str,
    pub candidates: Vec<RelocationCandidate>,
    pub trash: Vec<PathBuf>,
    pub can_discard: bool,
    pub can_relocate: bool,
    pub can_export: bool,
}

/// Unique suggestions suitable for a batch preview. Destinations shared by several
/// stores are left for individual review.
pub fn suggested_relocations(stores: &[DetachedStore]) -> Vec<(PathBuf, PathBuf)> {
    let pairs: Vec<_> = stores
        .iter()
        .filter(|store| store.can_relocate)
        .filter_map(|store| match store.candidates.as_slice() {
            [only] => Some((store.path.clone(), only.path.clone())),
            _ => None,
        })
        .collect();
    let mut counts = HashMap::new();
    for (_, destination) in &pairs {
        *counts.entry(destination.clone()).or_insert(0_u32) += 1;
    }
    pairs.into_iter().filter(|(_, destination)| counts[destination] == 1).collect()
}

#[derive(Serialize, Deserialize)]
struct Relocation {
    previous: PathBuf,
    origin: Origin,
    create_placeholder: bool,
}

/// Every path the records of a container name: where its directory is, and where an unfinished
/// relocation takes it.
pub(super) fn recorded_paths(container: &Path) -> Vec<PathBuf> {
    let relocation = managed::read_json::<Relocation>(&container.join(RELOCATION)).ok();
    let origin = managed::read_json::<Origin>(&container.join(ORIGIN_FILE)).ok();
    let journal = Journal::load(container);
    let moved = relocation.into_iter().flat_map(|r| [r.previous, r.origin.path]);
    moved.chain(origin.map(|o| o.path)).chain(journal.map(|j| j.path)).collect()
}

fn absent(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e).at(path),
    }
}

/// Permission errors, replaced parents and offline volumes do not establish absence.
fn missing_on_store_volume(m: &Managed) -> bool {
    if !matches!(absent(&m.origin.path), Ok(true)) {
        return false;
    }
    let Ok(store) = FileMeta::of(&m.location) else { return false };
    for ancestor in m.origin.path.ancestors().skip(1) {
        match fs::symlink_metadata(ancestor) {
            Ok(md) => {
                return md.is_dir()
                    && canonical(ancestor).is_ok_and(|path| path == ancestor)
                    && FileMeta::of(ancestor).is_ok_and(|parent| parent.id.dev == store.id.dev);
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(_) => return false,
        }
    }
    false
}

fn busy(m: &Managed) -> bool {
    [JOURNAL_FILE, RELOCATION, "original"].iter().any(|name| !matches!(absent(&m.location.join(name)), Ok(true)))
}

impl Engine {
    /// Inspect detached stores and look for candidates under approved or explicitly supplied roots.
    pub fn detached_stores(&self, roots: &[PathBuf]) -> Vec<DetachedStore> {
        let volumes = self.volumes();
        let ctx = self.context(&volumes);
        let all = ctx.managed();
        let shares = crate::store_shares(&all, &Default::default());
        let detached: Vec<_> = all.into_iter().filter(|m| m.is_store() && mount::state(&m.origin.path) != MountState::Mounted).collect();
        let search = if roots.is_empty() { &self.config.automation.approved_paths } else { roots };
        let targets = ctx.candidates(&detached, search);
        let trash = trash_entries(&self.env.home, &volumes, self.uid);
        detached
            .into_iter()
            .zip(targets)
            .map(|(m, candidates)| {
                let trash = trash_for(&m.origin.path, &trash);
                let state = match (mount::state(&m.origin.path), absent(&m.origin.path)) {
                    (MountState::Stale, _) => "stale",
                    (_, _) if busy(&m) => "interrupted",
                    (_, Ok(true)) if !trash.is_empty() => "trashed",
                    (_, Ok(true)) if missing_on_store_volume(&m) => "missing",
                    (_, Ok(true) | Err(_)) => "unavailable",
                    (_, Ok(false)) if mount::is_placeholder(&m.origin.path) => "offline",
                    _ => "occupied",
                };
                let store = m.store_dir();
                let member = m.origin.group.as_ref().map(|_| m.origin.id.clone());
                let can_discard =
                    state == "missing" && candidates.iter().all(|candidate| !candidate.matched_identity) && !self.config.is_protected(&m.origin.path);
                let can_relocate = trash.is_empty() && ctx.check_relocation_source(&m).is_ok();
                let can_export = !busy(&m) && !self.config.is_protected(&m.origin.path) && mount::state(&m.origin.path) == MountState::NotMounted;
                let disk_bytes = shares.get(&m.origin.path).copied().unwrap_or(0);
                DetachedStore { path: m.origin.path, store, member, disk_bytes, state, candidates, trash, can_discard, can_relocate, can_export }
            })
            .collect()
    }

    /// Attach one store to a user-selected path. Registration is durable before mounting.
    pub fn relocate_store(&self, old: &Path, new: &Path) -> Result<()> {
        self.relocate_at(old, new, false)
    }

    /// Apply a reviewed suggestion only while its mount point still matches the discovery.
    pub fn relocate_suggestion(&self, old: &Path, new: &Path) -> Result<()> {
        self.relocate_at(old, new, true)
    }

    fn relocate_at(&self, old: &Path, new: &Path, suggested: bool) -> Result<()> {
        let _lock = self.job_lock("slimmy projects relocate")?;
        let all = self.volumes();
        let m = self.find_managed(&all, old)?;
        self.context(&all).relocate(m, new, suggested)
    }

    /// Ask the installed standalone rescue tool for a separate, verified copy.
    pub fn export_detached_copy(&self, entry: &DetachedStore, dest: &Path) -> Result<()> {
        let _lock = self.job_lock("slimmy repair: export")?;
        let all = self.volumes();
        let m = self.find_managed(&all, &entry.path)?;
        let parent = dest
            .parent()
            .filter(|_| dest.is_absolute() && dest.file_name().is_some())
            .ok_or_else(|| Error::Invalid("give an absolute destination below an existing directory".into()))?;
        if !m.is_store()
            || m.store_dir() != entry.store
            || native_member(&m) != entry.member.as_deref()
            || busy(&m)
            || self.config.is_protected(&entry.path)
            || mount::state(&entry.path) != MountState::NotMounted
            || self.config.is_protected(dest)
            || canonical(parent).at(parent)? != parent
            || !absent(dest)?
            || dest.starts_with(&self.layout.data_dir)
            || volumes::volume_for(&all, dest)
                .is_none_or(|v| v.network || v.removable || v.read_only || dest.starts_with(Layout::volume_stores_dir(&v.mount_point, self.uid)))
            || managed::list(&self.layout, &all, self.uid).iter().any(|other| dest.starts_with(&other.origin.path))
        {
            return Err(Error::Refused(format!("{} is not a safe export destination for {}", dest.display(), entry.path.display())));
        }
        let tool = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join(format!("slimmy-rescue{}", std::env::consts::EXE_SUFFIX))))
            .filter(|path| path.is_file())
            .or_else(|| slimmy_platform::which("slimmy-rescue"))
            .ok_or_else(|| Error::NotFound("slimmy-rescue".into()))?;
        let mut command = std::process::Command::new(tool);
        command.args(["--json", "extract"]).arg(&entry.store).arg(dest).stdin(std::process::Stdio::null());
        if let Some(member) = &entry.member {
            command.arg("--only").arg(member);
        }
        let output = command.output().map_err(|error| Error::io("starting slimmy-rescue", error))?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr);
            let response = serde_json::from_slice::<serde_json::Value>(&output.stderr).ok();
            let reason =
                response.as_ref().and_then(|value| value.pointer("/error/message")).and_then(serde_json::Value::as_str).unwrap_or(detail.trim());
            return Err(Error::Refused(format!("extraction to {} did not finish successfully ({}): {}", dest.display(), output.status, reason)));
        }
        Ok(())
    }

    /// Permanently discard one explicitly selected detached store or shared member.
    pub fn discard_detached_store(&self, path: &Path, confirm: impl FnOnce(&Managed) -> bool) -> Result<()> {
        let _lock = self.job_lock("slimmy projects discard")?;
        let all = self.volumes();
        let m = self.find_managed(&all, path)?;
        let context = self.context(&all);
        context.check_discard(&m)?;
        if !confirm(&m) {
            return Err(Error::Cancelled);
        }
        context.check_discard(&m)?;
        context.discard_detached(&m)
    }
}

fn native_member(m: &Managed) -> Option<&str> {
    m.origin.group.as_ref().map(|_| m.origin.id.as_str())
}

impl Context<'_> {
    fn candidates(&self, detached: &[Managed], roots: &[PathBuf]) -> Vec<Vec<RelocationCandidate>> {
        let mut results: Vec<Vec<_>> = detached.iter().map(|_| Vec::new()).collect();
        let mut names: HashMap<_, Vec<_>> = HashMap::new();
        let mut identities: HashMap<_, Vec<_>> = HashMap::new();
        for (index, m) in detached.iter().enumerate() {
            if !matches!(absent(&m.origin.path), Ok(true)) {
                continue;
            }
            if let Some(identity) = m.origin.placeholder {
                identities.entry(identity).or_default().push(index);
            } else if let Some(name) = m.origin.path.file_name() {
                names.entry(name).or_default().push(index);
            }
        }
        if names.is_empty() && identities.is_empty() {
            return results;
        }
        let mounts: HashSet<_> = volumes::all_mount_points().into_iter().map(|(path, _)| path).collect();
        let trash = self.home.as_ref().map_or_else(Vec::new, |home| trash_roots(home, self.volumes, self.uid));
        let mut seen = HashSet::new();
        let mut stack: Vec<_> = roots.iter().filter_map(|p| canonical(&expand_tilde(p)).ok()).collect();
        // Never scan beyond the supplied roots or cross a nested mount.
        let roots: HashSet<_> = stack.iter().cloned().collect();
        while let Some(path) = stack.pop() {
            let Some(volume) = volumes::volume_for(self.volumes, &path) else { continue };
            if volume.network
                || volume.removable
                || volume.fs_type == volumes::SLIMMY_FUSE_TYPE
                || (mounts.contains(&path) && !roots.contains(&path))
                || path.starts_with(&self.layout.data_dir)
                || path.starts_with(Layout::volume_stores_dir(&volume.mount_point, self.uid))
                || trash.iter().any(|(root, _)| path.starts_with(root))
                || self.config.is_protected(&path)
                || !seen.insert(path.clone())
            {
                continue;
            }
            if let Some(identity) = PlaceholderIdentity::read(&path)
                && let Some(indices) = identities.get(&identity)
            {
                for &index in indices {
                    results[index].push(RelocationCandidate { path: path.clone(), matched_identity: true });
                }
                continue;
            }
            if let Some(indices) = path.file_name().and_then(|name| names.get(name))
                && mount::is_placeholder(&path)
            {
                for &index in indices {
                    let origin = &detached[index].origin;
                    // Legacy records have no identity. A shared suffix is only a suggestion.
                    if origin.path.parent().and_then(Path::file_name) == path.parent().and_then(Path::file_name) {
                        results[index].push(RelocationCandidate { path: path.clone(), matched_identity: false });
                    }
                }
                continue;
            }
            if let Ok(entries) = fs::read_dir(&path) {
                stack.extend(entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
            }
        }
        for (candidates, m) in results.iter_mut().zip(detached) {
            let score = |candidate: &RelocationCandidate| (candidate.matched_identity, suffix_depth(&m.origin.path, &candidate.path));
            candidates.sort_by(|a, b| score(b).cmp(&score(a)).then_with(|| a.path.cmp(&b.path)));
            if let Some(best) = candidates.first().map(score) {
                candidates.retain(|candidate| score(candidate) == best);
            }
        }
        results
    }

    fn check_relocation_source(&self, m: &Managed) -> Result<()> {
        let old = &m.origin.path;
        if !m.is_store() || mount::state(old) != MountState::NotMounted || self.config.is_protected(old) {
            return Err(Error::Refused(format!("{} is not a detached store", old.display())));
        }
        if !absent(old)? && mount::is_placeholder(old) {
            return Err(Error::Refused(format!("{} still has its mount point", old.display())));
        }
        if !absent(&m.location.join(RELOCATION))? {
            return Err(Error::Busy(format!("repair the interrupted relocation of {} first", old.display())));
        }
        if let Some(journal) = Journal::load(&m.location) {
            if journal.operation != Operation::Adopt || journal.stage != Stage::Draining || absent(&journal.sidecar)? {
                return Err(Error::Busy(format!("repair the interrupted operation on {} first", old.display())));
            }
        } else if busy(m) {
            return Err(Error::Busy(format!("repair the interrupted operation on {} first", old.display())));
        }
        Ok(())
    }

    fn relocate(&self, mut m: Managed, new: &Path, suggested: bool) -> Result<()> {
        self.check_relocation_source(&m)?;
        let parent = new
            .parent()
            .filter(|p| new.is_absolute() && new.file_name().is_some() && *p != new)
            .ok_or_else(|| Error::Invalid("give an absolute destination below an existing directory".into()))?;
        if canonical(parent).at(parent)? != parent
            || self.config.is_protected(new)
            || new.starts_with(&self.layout.data_dir)
            || self.managed().iter().any(|other| other.origin.path.starts_with(new) || new.starts_with(&other.origin.path))
            || volumes::all_mount_points()
                .iter()
                .any(|(path, kind)| path.starts_with(new) || kind == volumes::SLIMMY_FUSE_TYPE && new.starts_with(path))
            || volumes::volume_for(self.volumes, new)
                .is_none_or(|v| v.network || v.removable || v.read_only || new.starts_with(Layout::volume_stores_dir(&v.mount_point, self.uid)))
            || trash_roots(self.home.as_deref().unwrap_or(parent), self.volumes, self.uid).iter().any(|(p, _)| new.starts_with(p))
        {
            return Err(Error::Refused(format!("{} is not a safe destination for this store", new.display())));
        }
        let create_placeholder = absent(new)?;
        if !create_placeholder && !mount::is_placeholder(new) {
            return Err(Error::Refused(format!("{} already exists; choose an empty mount point", new.display())));
        }
        let identity = PlaceholderIdentity::read(new);
        if suggested
            && (create_placeholder
                || m.origin.placeholder.map_or_else(|| suffix_depth(&m.origin.path, new) < 2, |expected| identity != Some(expected)))
        {
            return Err(Error::Refused(format!("the suggested mount point at {} changed; search again", new.display())));
        }
        let previous = m.origin.path.clone();
        m.origin.path = new.to_path_buf();
        m.origin.placeholder = identity;
        managed::write_json(&m.location.join(RELOCATION), &Relocation { previous, origin: m.origin.clone(), create_placeholder })?;
        m.origin = self.finish_relocation(&m.location)?;
        if let Some(journal) = Journal::load(&m.location) {
            self.recover_any(&journal, &m.location)?;
        } else {
            self.ensure_mounted(&m)?;
        }
        Ok(())
    }

    /// Complete a metadata-only change before any interrupted migration is resumed.
    pub(super) fn finish_relocation(&self, container: &Path) -> Result<Origin> {
        let record = container.join(RELOCATION);
        let mut change: Relocation = managed::read_json(&record)?;
        let old: Origin = managed::read_json(&container.join(ORIGIN_FILE))?;
        if old.id != change.origin.id || (old.path != change.previous && old.path != change.origin.path) {
            return Err(Error::Integrity(format!("relocation record does not match {}", container.display())));
        }
        let new = &change.origin.path;
        if new.parent().is_none_or(|parent| !canonical(parent).is_ok_and(|path| path == parent))
            || volumes::all_mount_points().iter().any(|(path, _)| path == new)
        {
            return Err(Error::Refused(format!("the new mount point at {} changed during relocation", new.display())));
        }
        if change.create_placeholder && absent(new)? {
            mount::create_placeholder(new)?;
            sync_parent(new)?;
        }
        if !mount::is_placeholder(new) || change.origin.placeholder.is_some() && PlaceholderIdentity::read(new) != change.origin.placeholder {
            return Err(Error::Refused(format!("the new mount point at {} changed during relocation", new.display())));
        }
        change.origin.placeholder = PlaceholderIdentity::read(new);
        let journal_path = container.join(JOURNAL_FILE);
        if !absent(&journal_path)? {
            let mut journal: Journal = managed::read_json(&journal_path)?;
            if journal.id != change.origin.id || journal.operation != Operation::Adopt || journal.stage != Stage::Draining {
                return Err(Error::Integrity(format!("relocation record does not match the journal in {}", container.display())));
            }
            if journal.path == change.previous {
                journal.path = change.origin.path.clone();
                journal.advance(container, journal.stage)?;
            } else if journal.path != change.origin.path {
                return Err(Error::Integrity(format!("relocation record does not match the journal in {}", container.display())));
            }
        }
        managed::write_json(&container.join(ORIGIN_FILE), &change.origin)?;
        fs::remove_file(&record).at(&record)?;
        safefs::fsync_dir(container)?;
        Ok(change.origin)
    }

    fn check_discard(&self, m: &Managed) -> Result<()> {
        let path = &m.origin.path;
        if !m.is_store() || self.config.is_protected(path) || busy(m) || !missing_on_store_volume(m) || mount::state(path) != MountState::NotMounted {
            return Err(Error::Refused(format!("{} is no longer an eligible missing directory", path.display())));
        }
        if self.home.as_ref().is_some_and(|home| !trash_for(path, &trash_entries(home, self.volumes, self.uid)).is_empty())
            || self
                .candidates(std::slice::from_ref(m), &self.config.automation.approved_paths)
                .iter()
                .flatten()
                .any(|candidate| candidate.matched_identity)
        {
            return Err(Error::Refused(format!("a possible location for {} was found; inspect the detached store first", path.display())));
        }
        Ok(())
    }

    fn discard_detached(&self, m: &Managed) -> Result<()> {
        let path = &m.origin.path;
        #[cfg(target_os = "linux")]
        if m.origin.group.is_some() {
            return self.discard_member(&m.location);
        }
        // Hold the lock through deletion so a helper cannot open the store after our check.
        let lock = m.store_dir().join("LOCK");
        let file = fs::OpenOptions::new().write(true).open(&lock).at(&lock)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(fs::TryLockError::WouldBlock) => return Err(Error::Busy(format!("the store of {} is in use", path.display()))),
            Err(fs::TryLockError::Error(error)) => return Err(error).at(&lock),
        }
        let md = FileMeta::of(&m.location).at(&m.location)?;
        safefs::remove_tree(&m.location, md.id)?;
        sync_parent(&m.location)
    }
}

fn suffix_depth(old: &Path, new: &Path) -> usize {
    old.components().rev().zip(new.components().rev()).take_while(|(a, b)| a == b).count()
}

fn trash_for(path: &Path, entries: &[(PathBuf, PathBuf)]) -> Vec<PathBuf> {
    let mut found: Vec<_> = entries.iter().filter(|(old, _)| path.starts_with(old)).map(|(_, item)| item.clone()).collect();
    found.sort();
    found.dedup();
    found
}

fn trash_roots(home: &Path, volumes: &[Volume], uid: u32) -> Vec<(PathBuf, PathBuf)> {
    let data = home.join(".local/share");
    let mut roots = vec![(data.join("Trash"), data)];
    if let Some(data) = std::env::var_os("XDG_DATA_HOME").filter(|p| Path::new(p).is_absolute()) {
        let data = PathBuf::from(data);
        roots.push((data.join("Trash"), data));
    }
    for volume in volumes.iter().filter(|v| !v.network && !v.removable) {
        let top = &volume.mount_point;
        roots.push((top.join(".Trash").join(uid.to_string()), top.clone()));
        roots.push((top.join(format!(".Trash-{uid}")), top.clone()));
    }
    roots
}

#[cfg(unix)]
fn trash_entries(home: &Path, volumes: &[Volume], uid: u32) -> Vec<(PathBuf, PathBuf)> {
    let mut found = Vec::new();
    for (root, base) in trash_roots(home, volumes, uid) {
        if !FileMeta::of(&root).is_ok_and(|meta| meta.is_dir && meta.uid == uid) {
            continue;
        }
        let info = root.join("info");
        if canonical(&info).ok().as_ref() != Some(&info) {
            continue;
        }
        let Ok(entries) = fs::read_dir(info) else { continue };
        for entry in entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file())) {
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != "trashinfo") {
                continue;
            }
            let Some(name) = path.file_stem() else { continue };
            if !entry.metadata().is_ok_and(|meta| meta.len() <= 16 * 1024) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else { continue };
            let mut lines = text.lines();
            if lines.next() != Some("[Trash Info]") {
                continue;
            }
            let Some(original) = lines.find_map(|line| line.strip_prefix("Path=")).and_then(decode_path) else { continue };
            let old = if original.is_absolute() { original } else { base.join(original) };
            let item = root.join("files").join(name);
            if matches!(absent(&item), Ok(false)) {
                found.push((old, item));
            }
        }
    }
    found
}

#[cfg(not(unix))]
fn trash_entries(_: &Path, _: &[Volume], _: u32) -> Vec<(PathBuf, PathBuf)> {
    Vec::new()
}

#[cfg(unix)]
fn decode_path(encoded: &str) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    use std::path::Component;
    let mut bytes = encoded.bytes();
    let mut decoded = Vec::new();
    while let Some(byte) = bytes.next() {
        let value = if byte == b'%' {
            let high = char::from(bytes.next()?).to_digit(16)?;
            let low = char::from(bytes.next()?).to_digit(16)?;
            (high * 16 + low) as u8
        } else {
            byte
        };
        if value == 0 {
            return None;
        }
        decoded.push(value);
    }
    let path = PathBuf::from(std::ffi::OsString::from_vec(decoded));
    (!path.as_os_str().is_empty() && path.components().all(|c| c != Component::ParentDir)).then_some(path)
}
