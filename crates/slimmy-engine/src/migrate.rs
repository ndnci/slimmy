//! Moving a directory into a compressed store served at the same path, and back.
//!
//! Invariants, in the order they matter:
//!
//! 1. At every instant a complete, verified copy of the data exists: the original directory is
//!    only removed after the store was compared with it byte for byte and is serving the path.
//! 2. The path never shows an empty directory in place of the data. Between the two renames it
//!    either does not exist or is a sealed placeholder that answers "permission denied".
//! 3. Nothing is moved from under a running process: a directory with open files, mapped
//!    files or a working directory inside is refused, and a tree that changed while it was
//!    being copied is put back exactly as it was.
//! 4. Every step is announced in a journal on disk before it is taken, so an interrupted
//!    migration is finished or undone at the next start, never left in between.
//!
//! Adoption moves a directory in one of two ways ([`Migration`]). `Copy` copies it whole into
//! the store, compares, then switches: the directory stays usable until the switch, and the
//! volume needs room for the store. `InPlace` sets the directory aside behind the sealed
//! placeholder first, then moves its files one batch at a time, each batch made durable and
//! compared before its originals are deleted: every file is always complete in one of the two
//! places, the volume needs room for one batch only, and the directory is unavailable until
//! the store serves it. An interrupted in-place move is finished, not undone (ADR 0013).

use crate::fingerprint::fingerprint;
use crate::layout::Layout;
use crate::managed::{self, Journal, Managed, ORIGIN_FILE, Operation, Origin, STORE_DIR, Stage};

/// Where an in-place move keeps the original times of the directories it empties.
const DRAIN_TIMES: &str = "drain-times.json";
use slimmy_compression::{Codec, Settings};
use slimmy_core::config::Config;
use slimmy_core::error::IoContext;
use slimmy_core::model::Volume;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink, Throttle};
use slimmy_core::{Error, Result};
use slimmy_fuse::mount::{self, MountRequest, MountState};
use slimmy_platform::activity::Snapshot;
use slimmy_platform::fsmeta::FileMeta;
use slimmy_platform::{safefs, volumes};
use slimmy_storage::backend::BackendId;
use slimmy_storage::{Store, StoreOptions, transfer};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) mod detached;
#[cfg(target_os = "linux")]
pub(crate) mod members;

/// Free space that must remain on the volume while a migration writes to it.
/// Free space every move leaves on the volume: 1 % of it, between 64 MiB and 2 GiB.
pub fn reserve(volume_total: u64) -> u64 {
    (volume_total / 100).clamp(64 << 20, 2 << 30)
}

pub struct Context<'a> {
    pub layout: &'a Layout,
    pub config: &'a Config,
    pub volumes: &'a [Volume],
    pub uid: u32,
    /// The `slimmy-fs` executable; found next to the current one or in `PATH` when unset.
    pub helper: Option<PathBuf>,
    pub home: Option<PathBuf>,
}

/// How a directory moves into its store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Migration {
    /// Copied whole and compared, then switched. Usable meanwhile; needs room for the store.
    Copy,
    /// Moved one verified batch at a time. Needs little room; unavailable meanwhile.
    InPlace,
}

impl Migration {
    /// `copy` or `in-place`; anything else (`auto`) is `None`: decided by the free space.
    pub fn parse(text: &str) -> Option<Migration> {
        match text {
            "copy" => Some(Migration::Copy),
            "in-place" => Some(Migration::InPlace),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Migration::Copy => "copy",
            Migration::InPlace => "in-place",
        }
    }
}

/// The free space a copy of a directory needs, for a store of `store_bytes`: the store, the
/// reserve, and a margin for an estimate that proves optimistic.
pub fn copy_needs(store_bytes: u64, volume_total: u64) -> u64 {
    store_bytes + store_bytes / 5 + reserve(volume_total)
}

/// Whether there is room to copy, and what `auto` picks: always the in-place move. Its point is
/// to free space, and a copy first takes as much again, which alarms people watching their disk
/// fill up; the in-place move is just as safe (each batch is copied, made durable and compared
/// before its originals go, under a journal). A copy stays available when asked for.
pub fn choose(store_bytes: u64, volume_total: u64, available: u64) -> (bool, Migration) {
    (available >= copy_needs(store_bytes, volume_total), Migration::InPlace)
}

/// The free space an in-place move needs: room for one batch, and the reserve.
pub fn in_place_needs(volume_total: u64) -> u64 {
    reserve(volume_total) + IN_PLACE_BATCH.bytes
}

/// Free space an in-place move must leave, beyond the reserve, before each batch.
const IN_PLACE_BATCH: transfer::Batch = transfer::Batch { bytes: 256 << 20, files: 4096 };

#[derive(Debug, Clone, Default)]
pub struct AdoptOptions {
    pub rule: Option<String>,
    pub ecosystem: Option<String>,
    /// Compression level; the configured warm level when unset.
    pub level: Option<i32>,
    /// The caller vouches that nothing uses the directory, where the platform cannot tell.
    pub assume_idle: bool,
    /// How to move it; `compression.migration` from the configuration when unset.
    pub migration: Option<Migration>,
    /// The expected size of the store, from the scan's estimate; the directory's own size
    /// (no compression at all) when unknown.
    pub expected_store: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MigrationReport {
    pub path: PathBuf,
    pub files: u64,
    pub logical_bytes: u64,
    /// Allocated bytes before and after, both measured on disk.
    pub physical_before: u64,
    pub physical_after: u64,
    pub duration_ms: u64,
    /// Things that could not be reproduced exactly; empty in the normal case.
    pub warnings: Vec<String>,
}

impl MigrationReport {
    pub fn saved(&self) -> u64 {
        self.physical_before.saturating_sub(self.physical_after)
    }
}

/// What recovery did about one interrupted migration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    pub path: PathBuf,
    pub operation: Operation,
    /// `rolled-back` (as before the migration), `completed`, or `returned-incomplete` (the
    /// original is back, but some of its files were lost before this was repaired).
    pub outcome: &'static str,
}

/// A container that holds a set-aside original and nothing that says what to do with it: no
/// journal, no origin, no store. Left by deletions that removed the rest of a container in the
/// middle of a move (fixed since; the containers they left are repaired).
fn is_orphan(container: &Path) -> bool {
    container.join("original").is_dir()
        && !container.join(managed::JOURNAL_FILE).exists()
        && !container.join(ORIGIN_FILE).exists()
        && !container.join(STORE_DIR).exists()
}

/// When the inode at `path` last changed (its creation, for a placeholder nobody touches).
#[cfg(unix)]
fn changed_at(path: &Path) -> Option<std::time::SystemTime> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::symlink_metadata(path).ok()?;
    Some(std::time::UNIX_EPOCH + Duration::new(md.ctime().max(0) as u64, md.ctime_nsec().clamp(0, 999_999_999) as u32))
}

#[cfg(not(unix))]
fn changed_at(_: &Path) -> Option<std::time::SystemTime> {
    None
}

/// Where a migration keeps the directory it set aside, or the one it is building: inside the
/// store's container, which is on the same filesystem (renames stay atomic) and out of the
/// project, where Git, editors and build tools would see it for as long as the move lasts.
fn sidecar(container: &Path, role: &str) -> PathBuf {
    container.join(role)
}

fn sync_parent(path: &Path) -> Result<()> {
    path.parent().map_or(Ok(()), safefs::fsync_dir)
}

/// How many times a directory is looked at before it is called busy.
const IDLE_LOOKS: usize = 3;

/// Processes using `dir`, as an error. An answer that cannot be complete is an error too
/// unless the caller vouched for the directory.
pub(crate) fn ensure_idle(dir: &Path, assume_idle: bool) -> Result<()> {
    // A process forked by anyone holding files in `dir` holds them too until it executes its
    // program, a few milliseconds at most: busy means busy in every one of a few looks.
    let mut activity = Snapshot::take().holders_of(dir);
    for _ in 1..IDLE_LOOKS {
        if activity.holders.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        activity = Snapshot::take().holders_of(dir);
    }
    if let Some(holder) = activity.holders.first() {
        let others = activity.holders.len() - 1;
        let more = if others > 0 { format!(" and {others} more") } else { String::new() };
        return Err(Error::Busy(format!("{} is in use by {} (pid {}){more}", dir.display(), holder.name, holder.pid)));
    }
    if !activity.complete && !assume_idle && writable_by_others(dir) {
        // Processes of other users cannot be inspected. That is tolerated for a directory only
        // its owner can write to; one that others may write into needs an explicit go-ahead.
        return Err(Error::Busy(format!("cannot tell whether {} is in use by other users; confirm that it is idle", dir.display())));
    }
    Ok(())
}

#[cfg(unix)]
fn writable_by_others(dir: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(md) = std::fs::symlink_metadata(dir) else { return true };
    md.mode() & 0o002 != 0 || (md.mode() & 0o020 != 0 && !group_is_private(md.gid(), md.uid()))
}

/// True when the group `gid` provably has no member but the user `uid`: the "user private
/// group" most distributions create, which makes a group-writable directory (umask 002) no
/// more shared than a private one. Any doubt answers no.
#[cfg(unix)]
fn group_is_private(gid: u32, uid: u32) -> bool {
    let read = |file: &str| std::fs::read_to_string(file).ok();
    let (Some(passwd), Some(group)) = (read("/etc/passwd"), read("/etc/group")) else { return false };
    // The local files must say so, and so must the name service, which also knows the
    // members a directory service adds to a local group.
    private_group(&passwd, &group, gid, uid) && name_service_members(gid).is_some_and(|members| members.len() <= 1)
}

/// Members of `gid` as the system's name service lists them, or `None` when it cannot say.
#[cfg(unix)]
fn name_service_members(gid: u32) -> Option<Vec<String>> {
    let mut buffer = vec![0 as libc::c_char; 16 << 10];
    loop {
        // SAFETY: `entry` and `buffer` outlive the call, the length passed is the buffer's,
        // and the member list is read before either is dropped or reused.
        unsafe {
            let mut entry: libc::group = std::mem::zeroed();
            let mut found: *mut libc::group = std::ptr::null_mut();
            let status = libc::getgrgid_r(gid, &mut entry, buffer.as_mut_ptr(), buffer.len(), &mut found);
            if status == libc::ERANGE && buffer.len() < 4 << 20 {
                buffer.resize(buffer.len() * 4, 0);
                continue;
            }
            if status != 0 || found.is_null() {
                return None;
            }
            let mut members = Vec::new();
            let mut member = entry.gr_mem;
            while !member.is_null() && !(*member).is_null() {
                members.push(std::ffi::CStr::from_ptr(*member).to_string_lossy().into_owned());
                member = member.add(1);
            }
            return Some(members);
        }
    }
}

#[cfg(unix)]
fn private_group(passwd: &str, group: &str, gid: u32, uid: u32) -> bool {
    let mut owner = None;
    for line in passwd.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        let (Some(name), Some(Ok(user)), Some(Ok(primary))) =
            (fields.first(), fields.get(2).map(|f| f.parse::<u32>()), fields.get(3).map(|f| f.parse::<u32>()))
        else {
            continue;
        };
        if user == uid {
            owner = Some(*name);
        } else if primary == gid {
            return false;
        }
    }
    let Some(owner) = owner else { return false };
    let mut known = false;
    for line in group.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        if fields.get(2).and_then(|f| f.parse::<u32>().ok()) != Some(gid) {
            continue;
        }
        known = true;
        if fields.get(3).is_some_and(|members| members.split(',').map(str::trim).any(|member| !member.is_empty() && member != owner)) {
            return false;
        }
    }
    known
}

#[cfg(not(unix))]
fn writable_by_others(_dir: &Path) -> bool {
    true
}

impl Context<'_> {
    fn managed(&self) -> Vec<Managed> {
        managed::list(self.layout, self.volumes, self.uid)
    }

    fn mount_request(&self, container: &Path, path: &Path, level: i32) -> MountRequest {
        MountRequest {
            store: container.join(STORE_DIR),
            mount_point: path.to_path_buf(),
            codec: Some(self.config.compression.codec.clone()),
            level: Some(level),
            cache_mib: Some(self.config.compression.cache_mib),
            guard: true,
            log_file: Some(container.join(managed::MOUNT_LOG)),
            helper: self.helper.clone(),
            extra_args: Vec::new(),
        }
    }

    fn store_options(&self, level: i32) -> Result<StoreOptions> {
        let codec = Codec::from_name(&self.config.compression.codec)?;
        Ok(StoreOptions {
            block_size: self.config.compression.block_size_kib * 1024,
            compression: Settings { codec, level, min_gain_percent: self.config.compression.min_gain_percent },
            ..StoreOptions::default()
        })
    }

    /// Everything that must hold before a directory may be adopted. Nothing is modified.
    pub fn check_adoptable(&self, path: &Path) -> Result<()> {
        let refuse = |why: &str| Err(Error::Refused(format!("{}: {why}", path.display())));
        if !path.is_absolute() || slimmy_core::paths::canonical(path).at(path)? != path {
            return refuse("give the real, absolute path (no symbolic link on the way)");
        }
        let md = FileMeta::of(path).at(path)?;
        if !md.is_dir {
            return refuse("not a directory");
        }
        if md.uid != self.uid {
            return Err(Error::PermissionDenied(format!("{} belongs to another user", path.display())));
        }
        if path.parent().is_none() || self.home.as_ref().is_some_and(|home| home.starts_with(path)) {
            return refuse("too broad to be managed as one unit");
        }
        if self.layout.data_dir.starts_with(path) || path.starts_with(&self.layout.data_dir) || self.layout.config_file.starts_with(path) {
            return refuse("Slimmy's own files cannot be managed");
        }
        if self.config.is_protected(path) {
            return refuse("protected by the configuration");
        }
        if path.join(".git").exists() || path.components().any(|c| c.as_os_str() == ".git") {
            return refuse("a Git repository is never moved");
        }
        if volumes::all_mount_points().iter().any(|(mount, _)| mount.starts_with(path)) {
            return refuse("it is, or contains, a mount point");
        }
        if self.managed().iter().any(|m| m.origin.path.starts_with(path) || path.starts_with(&m.origin.path)) {
            return refuse("already managed, or overlapping a managed directory");
        }
        let volume =
            volumes::volume_for(self.volumes, path).ok_or_else(|| Error::Unsupported(format!("no known volume holds {}", path.display())))?;
        if volume.read_only || volume.network || volume.removable {
            return Err(Error::Unsupported(format!("{} is on a read-only, network or removable volume", path.display())));
        }
        if !volume.capabilities.fuse {
            return Err(Error::Unsupported("FUSE is not available to this user".into()));
        }
        Ok(())
    }

    /// Move `path` into a compressed store and serve it from there, at the same path.
    pub fn adopt(&self, path: &Path, options: &AdoptOptions, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<MigrationReport> {
        let started = Instant::now();
        let throttle = Throttle::new(sink);
        let mut progress = Progress { phase: "optimize.prepare".into(), current: Some(path.display().to_string()), ..Default::default() };
        throttle.force(&mut progress);

        self.check_adoptable(path)?;
        ensure_idle(path, options.assume_idle)?;
        // Everything that could stop the move halfway is checked while nothing has moved: a
        // copy removes the original at the end, an in-place move file by file.
        #[cfg(unix)]
        transfer::check_movable(path)?;
        let level = options.level.unwrap_or(self.config.compression.level_warm);
        let before = fingerprint(path, cancel)?;
        let volume = volumes::volume_for(self.volumes, path).ok_or_else(|| Error::Unsupported("unknown volume".into()))?;
        let reserve = reserve(volume.total);
        let available = safefs::free_space(path.parent().unwrap_or(path))?;
        let expected = options.expected_store.unwrap_or(before.logical).min(before.logical);
        let (copy_fits, automatic) = choose(expected, volume.total, available);
        let migration = options.migration.or_else(|| Migration::parse(&self.config.compression.migration)).unwrap_or(automatic);
        match migration {
            // Refused up front when the copy would not fit, rather than halfway through. The
            // reserve is then enforced continuously while writing, for estimates that prove
            // optimistic.
            Migration::Copy if !copy_fits => return Err(Error::NoSpace { needed: copy_needs(expected, volume.total), available }),
            Migration::InPlace if available < reserve + IN_PLACE_BATCH.bytes => {
                return Err(Error::NoSpace { needed: reserve + IN_PLACE_BATCH.bytes, available });
            }
            _ => {}
        }
        // The same directory of the other worktrees of its repository shares its store.
        #[cfg(target_os = "linux")]
        if self.config.compression.share_worktrees
            && let Some(key) = members::share_key(path)
        {
            return self.adopt_member(path, key, options, migration, before, reserve, &throttle, &mut progress, started, cancel);
        }
        if migration == Migration::InPlace {
            return self.adopt_in_place(path, options, level, before, reserve, &throttle, &mut progress, started, cancel);
        }

        let id = managed::new_id(path);
        let container = managed::create_container(self.layout, self.volumes, self.uid, path, &id)?;
        let backup = sidecar(&container, "original");
        let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, path, &backup);
        let mut origin =
            Origin::new(&id, path, BackendId::SlimstoreFuse, options.rule.clone(), options.ecosystem.clone(), &self.config.compression.codec, level);

        let result = (|| -> Result<Vec<String>> {
            journal.advance(&container, Stage::Importing)?;
            let mut store = Store::create(&container.join(STORE_DIR), self.store_options(level)?)?;

            progress.phase = "optimize.import".into();
            progress.bytes_total = Some(before.logical);
            let mut checked = 0u64;
            let report = transfer::import_tree(&mut store, path, &mut |bytes, current| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                progress.current = Some(current.display().to_string());
                throttle.tick(&mut progress);
                if bytes - checked >= 32 << 20 {
                    checked = bytes;
                    let available = safefs::free_space(&container)?;
                    if available < reserve {
                        return Err(Error::NoSpace { needed: reserve, available });
                    }
                }
                Ok(())
            })?;
            store.sync()?;

            progress.phase = "optimize.verify".into();
            progress.bytes_processed = 0;
            let differences = transfer::compare_tree(&mut store, path, &mut |bytes, current| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                progress.current = Some(current.display().to_string());
                throttle.tick(&mut progress);
                Ok(())
            })?;
            store.close()?;
            if let Some(first) = differences.first() {
                // Either the directory changed while it was copied, or the copy is wrong.
                // Both mean: leave everything as it is.
                return Err(Error::Busy(format!("{} changed while it was being copied ({first})", path.display())));
            }

            progress.phase = "optimize.switch".into();
            progress.bytes_total = None;
            throttle.force(&mut progress);
            cancel.checkpoint()?;
            ensure_idle(path, options.assume_idle)?;
            journal.advance(&container, Stage::Switching)?;
            std::fs::rename(path, &backup).at(path)?;
            sync_parent(path)?;
            // From here on nobody can reach the original through its path. If it is exactly
            // what was fingerprinted before the copy and nobody holds it, the store (compared
            // with it in between) is its faithful image.
            let after = fingerprint(&backup, &CancelToken::new())?;
            if after.digest != before.digest {
                return Err(Error::Busy(format!("{} changed while it was being copied", path.display())));
            }
            ensure_idle(&backup, options.assume_idle)?;
            mount::create_placeholder(path)?;
            origin.placeholder = managed::PlaceholderIdentity::read(path);
            sync_parent(path)?;
            mount::start(&self.mount_request(&container, path, level))?;
            if mount::state(path) != MountState::Mounted
                || std::fs::read_dir(path).at(path)?.count() != std::fs::read_dir(&backup).at(&backup)?.count()
            {
                return Err(Error::Integrity(format!("the store mounted at {} does not show the expected content", path.display())));
            }
            Ok(report.warnings)
        })();

        let warnings = match result {
            Ok(warnings) => warnings,
            Err(error) => {
                // Undo whatever was done; the original directory comes back under its name.
                if let Err(undo) = self.undo_adopt(&journal, &container) {
                    tracing::error!(path = %path.display(), error = %undo, "rollback incomplete; `slimmy repair` will finish it");
                }
                return Err(error);
            }
        };

        // Point of no return, reached only with a verified store serving the path.
        origin.files = before.files;
        origin.logical_bytes = before.logical;
        origin.physical_before = before.physical;
        managed::write_json(&container.join(ORIGIN_FILE), &origin)?;
        journal.advance(&container, Stage::Committed)?;
        progress.phase = "optimize.cleanup".into();
        throttle.force(&mut progress);
        self.finish_adopt(&journal, &container)?;
        origin.physical_after = fingerprint(&container, &CancelToken::new()).map(|f| f.physical).unwrap_or(0);
        managed::write_json(&container.join(ORIGIN_FILE), &origin)?;
        progress.bytes_saved = origin.physical_before.saturating_sub(origin.physical_after);
        throttle.force(&mut progress);
        Ok(MigrationReport {
            path: path.to_path_buf(),
            files: before.files,
            logical_bytes: before.logical,
            physical_before: origin.physical_before,
            physical_after: origin.physical_after,
            duration_ms: started.elapsed().as_millis() as u64,
            warnings,
        })
    }

    /// Adopt `path` in place: set it aside behind the sealed placeholder, move its files into
    /// the store one verified batch at a time, then serve the store at the path.
    #[allow(clippy::too_many_arguments)]
    fn adopt_in_place(
        &self,
        path: &Path,
        options: &AdoptOptions,
        level: i32,
        before: crate::fingerprint::Fingerprint,
        reserve: u64,
        throttle: &Throttle<'_>,
        progress: &mut Progress,
        started: Instant,
        cancel: &CancelToken,
    ) -> Result<MigrationReport> {
        let id = managed::new_id(path);
        let container = managed::create_container(self.layout, self.volumes, self.uid, path, &id)?;
        let backup = sidecar(&container, "original");
        let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, path, &backup);
        let entries = std::fs::read_dir(path).at(path)?.count();
        let set_aside = (|| -> Result<()> {
            journal.advance(&container, Stage::Importing)?;
            cancel.checkpoint()?;
            ensure_idle(path, options.assume_idle)?;
            journal.advance(&container, Stage::Draining)?;
            std::fs::rename(path, &backup).at(path)?;
            sync_parent(path)?;
            mount::create_placeholder(path)?;
            sync_parent(path)?;
            Ok(())
        })();
        if let Err(error) = set_aside {
            // Nothing moved yet: the original goes back under its name.
            journal.stage = Stage::Switching;
            if let Err(undo) = self.undo_adopt(&journal, &container) {
                tracing::error!(path = %path.display(), error = %undo, "rollback incomplete; `slimmy repair` will finish it");
            }
            return Err(error);
        }
        // Written before the move, so that a move finished by recovery keeps its rule.
        let mut origin =
            Origin::new(&id, path, BackendId::SlimstoreFuse, options.rule.clone(), options.ecosystem.clone(), &self.config.compression.codec, level);
        origin.placeholder = managed::PlaceholderIdentity::read(path);
        origin.files = before.files;
        origin.logical_bytes = before.logical;
        origin.physical_before = before.physical;
        managed::write_json(&container.join(ORIGIN_FILE), &origin)?;
        progress.phase = "optimize.move".into();
        progress.bytes_total = Some(before.logical);
        let warnings = self.drain(&journal, &container, level, reserve, &mut |bytes, current| {
            // Pausing waits here. Cancelling takes effect once this directory is done: from
            // here on, finishing is the way back to a usable directory.
            let _ = cancel.checkpoint();
            progress.bytes_processed = bytes;
            progress.current = Some(current.display().to_string());
            throttle.tick(progress);
            Ok(())
        })?;
        progress.phase = "optimize.switch".into();
        progress.bytes_total = None;
        throttle.force(progress);
        self.serve_drained(&journal, &container, level, Some(entries))?;
        journal.advance(&container, Stage::Committed)?;
        progress.phase = "optimize.cleanup".into();
        throttle.force(progress);
        self.finish_adopt(&journal, &container)?;
        origin.physical_after = fingerprint(&container, &CancelToken::new()).map(|f| f.physical).unwrap_or(0);
        managed::write_json(&container.join(ORIGIN_FILE), &origin)?;
        progress.bytes_saved = origin.physical_before.saturating_sub(origin.physical_after);
        throttle.force(progress);
        Ok(MigrationReport {
            path: path.to_path_buf(),
            files: before.files,
            logical_bytes: before.logical,
            physical_before: origin.physical_before,
            physical_after: origin.physical_after,
            duration_ms: started.elapsed().as_millis() as u64,
            warnings,
        })
    }

    /// Move what is left of the set-aside original into the store: the first time, or again
    /// after an interruption.
    fn drain(&self, journal: &Journal, container: &Path, level: i32, reserve: u64, progress: transfer::Progress<'_>) -> Result<Vec<String>> {
        let dir = container.join(STORE_DIR);
        let mut store = if dir.exists() { Store::open(&dir, self.store_options(level)?)? } else { Store::create(&dir, self.store_options(level)?)? };
        let times = container.join(DRAIN_TIMES);
        let report = transfer::drain_tree(
            &mut store,
            &journal.sidecar,
            &times,
            IN_PLACE_BATCH,
            &mut |batch| {
                let available = safefs::free_space(container)?;
                if available < reserve + batch {
                    return Err(Error::NoSpace { needed: reserve + batch, available });
                }
                Ok(())
            },
            progress,
        )?;
        store.close()?;
        let _ = std::fs::remove_file(&times);
        Ok(report.warnings)
    }

    /// Serve a drained store at the path, in place of the sealed placeholder.
    fn serve_drained(&self, journal: &Journal, container: &Path, level: i32, entries: Option<usize>) -> Result<()> {
        let path = &journal.path;
        if !mount::is_placeholder(path) {
            return Err(Error::Refused(format!(
                "{} is not Slimmy's placeholder any more; its data is safe in {}",
                path.display(),
                container.display()
            )));
        }
        mount::start(&self.mount_request(container, path, level))?;
        if mount::state(path) != MountState::Mounted || entries.is_some_and(|n| std::fs::read_dir(path).map(|d| d.count()).unwrap_or(usize::MAX) != n)
        {
            return Err(Error::Integrity(format!("the store mounted at {} does not show the expected content", path.display())));
        }
        Ok(())
    }

    /// Remove the set-aside original of a committed adoption.
    fn finish_adopt(&self, journal: &Journal, container: &Path) -> Result<()> {
        if let Ok(md) = FileMeta::of(&journal.sidecar) {
            safefs::remove_tree(&journal.sidecar, md.id)?;
            sync_parent(&journal.sidecar)?;
        }
        Journal::finish(container)
    }

    /// Put things back as they were before an adoption that did not reach its commit.
    fn undo_adopt(&self, journal: &Journal, container: &Path) -> Result<()> {
        let path = &journal.path;
        if journal.stage == Stage::Switching && journal.sidecar.exists() {
            match mount::state(path) {
                MountState::Mounted => mount::stop(path)?,
                MountState::Stale => mount::detach_stale(path)?,
                MountState::NotMounted => {}
            }
            if mount::is_placeholder(path) {
                mount::remove_placeholder(path)?;
            }
            if std::fs::symlink_metadata(path).is_ok() {
                return Err(Error::Refused(format!(
                    "{} reappeared during the migration; the original is kept at {}",
                    path.display(),
                    journal.sidecar.display()
                )));
            }
            std::fs::rename(&journal.sidecar, path).at(path)?;
            sync_parent(path)?;
        }
        self.discard_container(container)
    }

    /// Delete a container whose content is not needed any more. Waits for its helper first.
    fn discard_container(&self, container: &Path) -> Result<()> {
        // The set-aside original lives in the container: never deleted along with it.
        let original = sidecar(container, "original");
        if std::fs::symlink_metadata(&original).is_ok() {
            return Err(Error::Refused(format!("the original directory is still kept at {}; it was not deleted", original.display())));
        }
        mount::wait_store_released(&container.join(STORE_DIR), Duration::from_secs(30));
        let md = FileMeta::of(container).at(container)?;
        safefs::remove_tree(container, md.id)?;
        sync_parent(container)
    }

    /// Bring a managed directory back to a plain directory and delete its store.
    pub fn restore(&self, managed: &Managed, assume_idle: bool, sink: &dyn ProgressSink, cancel: &CancelToken) -> Result<MigrationReport> {
        let started = Instant::now();
        let throttle = Throttle::new(sink);
        let path = &managed.origin.path;
        let container = &managed.location;
        let mut progress = Progress { phase: "restore.prepare".into(), current: Some(path.display().to_string()), ..Default::default() };
        throttle.force(&mut progress);
        if !managed.is_store() {
            return Err(Error::Invalid("this directory is compressed by its filesystem, not held in a store".into()));
        }
        #[cfg(target_os = "linux")]
        if managed.origin.group.is_some() {
            return self.restore_member(managed, assume_idle, sink, cancel);
        }
        if Journal::load(container).is_some() {
            return Err(Error::Busy(format!("an interrupted operation on {} must be repaired first", path.display())));
        }
        let level = managed.origin.level;
        let request = self.mount_request(container, path, level);

        // The store can only be read by one process: stop serving it. That needs it idle.
        match mount::state(path) {
            MountState::Mounted => {
                ensure_idle(path, assume_idle)?;
                mount::stop(path)?;
            }
            MountState::Stale => mount::detach_stale(path)?,
            MountState::NotMounted => {}
        }
        if !mount::wait_store_released(&managed.store_dir(), Duration::from_secs(60)) {
            return Err(Error::Busy(format!("the store of {} is still in use", path.display())));
        }
        if std::fs::symlink_metadata(path).is_ok() && !mount::is_placeholder(path) {
            return Err(Error::Refused(format!("{} is no longer Slimmy's placeholder; move it away before restoring", path.display())));
        }
        let remount = |why: Error| -> Error {
            if let Err(e) = mount::start(&request) {
                tracing::error!(path = %path.display(), error = %e, "could not mount the store again");
            }
            why
        };

        let temp = sidecar(container, "restore");
        let mut journal = Journal::new(Operation::Restore, Stage::Exporting, &managed.origin.id, path, &temp);
        let result = (|| -> Result<(slimmy_storage::store::Stats, Vec<String>)> {
            let mut store = Store::open(&managed.store_dir(), self.store_options(level)?)?;
            let stats = store.stats()?;
            // Before anything is written: is there room for the uncompressed data?
            let volume_total = volumes::volume_for(self.volumes, path).map_or(0, |v| v.total);
            let needed = stats.logical_bytes + stats.files * 4096 + stats.dirs * 4096 + reserve(volume_total);
            let available = safefs::free_space(path.parent().unwrap_or(path))?;
            if available < needed {
                return Err(Error::NoSpace { needed, available });
            }
            journal.advance(container, Stage::Exporting)?;
            if let Ok(md) = FileMeta::of(&temp) {
                safefs::remove_tree(&temp, md.id)?;
            }
            progress.phase = "restore.export".into();
            progress.bytes_total = Some(stats.logical_bytes);
            let report = transfer::export_tree(&mut store, &temp, &mut |bytes, current| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                progress.current = Some(current.display().to_string());
                throttle.tick(&mut progress);
                Ok(())
            })?;
            progress.phase = "restore.verify".into();
            progress.bytes_processed = 0;
            let differences = transfer::compare_tree(&mut store, &temp, &mut |bytes, _| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                throttle.tick(&mut progress);
                Ok(())
            })?;
            store.close()?;
            if let Some(first) = differences.first() {
                return Err(Error::Integrity(format!("the restored copy of {} differs from the store ({first})", path.display())));
            }
            Ok((stats, report.warnings))
        })();
        let (stats, warnings) = match result {
            Ok(done) => done,
            Err(error) => {
                // The store is intact: drop the partial copy and serve the store again.
                if let Ok(md) = FileMeta::of(&temp) {
                    let _ = safefs::remove_tree(&temp, md.id);
                }
                let _ = Journal::finish(container);
                return Err(remount(error));
            }
        };

        progress.phase = "restore.switch".into();
        progress.bytes_total = None;
        throttle.force(&mut progress);
        journal.advance(container, Stage::Replacing)?;
        self.finish_restore(&journal, container)?;
        // Measured on the restored directory, the same way adoption measured the original
        // (the store counts names, a directory counts files: hard links make them differ).
        let after = fingerprint(path, &CancelToken::new()).ok();
        Ok(MigrationReport {
            path: path.clone(),
            files: after.map_or(stats.files, |f| f.files),
            logical_bytes: after.map_or(stats.logical_bytes, |f| f.logical),
            physical_before: managed.origin.physical_after,
            physical_after: after.map_or(0, |f| f.physical),
            duration_ms: started.elapsed().as_millis() as u64,
            warnings,
        })
    }

    /// Move the exported copy into place and delete the store. Safe to repeat.
    fn finish_restore(&self, journal: &Journal, container: &Path) -> Result<()> {
        let path = &journal.path;
        let mut journal = journal.clone();
        if journal.stage == Stage::Replacing {
            if journal.sidecar.exists() {
                if mount::is_placeholder(path) {
                    mount::remove_placeholder(path)?;
                }
                if std::fs::symlink_metadata(path).is_ok() {
                    return Err(Error::Refused(format!(
                        "{} is in the way; the restored data waits at {}",
                        path.display(),
                        journal.sidecar.display()
                    )));
                }
                std::fs::rename(&journal.sidecar, path).at(path)?;
                sync_parent(path)?;
            }
            journal.advance(container, Stage::Restored)?;
        }
        self.discard_container(container)
    }

    /// Finish or undo every migration that was interrupted (crash, power cut, kill), and put
    /// back any set-aside original that lost its journal. `candidates` are paths an adoption
    /// failed on (from the history): where such an original may belong. Only the directories
    /// that `scope` names are touched and reported ([`crate::in_scope`]).
    pub fn recover(&self, candidates: &[PathBuf], scope: &[PathBuf]) -> Vec<(PathBuf, Result<Recovered>)> {
        let mut out = Vec::new();
        let containers = managed::containers(self.layout, self.volumes, self.uid);
        for container in &containers {
            if !scope.is_empty() && !detached::recorded_paths(container).iter().any(|path| crate::in_scope(path, scope)) {
                continue;
            }
            if std::fs::symlink_metadata(container.join(detached::RELOCATION)).is_ok()
                && let Err(error) = self.finish_relocation(container)
            {
                let path = managed::read_json::<Origin>(&container.join(ORIGIN_FILE)).map_or_else(|_| container.clone(), |origin| origin.path);
                out.push((path, Err(error)));
                continue;
            }
            let Some(journal) = Journal::load(container) else { continue };
            let path = journal.path.clone();
            let operation = journal.operation;
            let outcome = self.recover_any(&journal, container).map(|outcome| Recovered { path: path.clone(), operation, outcome });
            out.push((path, outcome));
        }
        for container in &containers {
            if !is_orphan(container) {
                continue;
            }
            match self.orphan_home(container, candidates) {
                Some(path) if !crate::in_scope(&path, scope) => {}
                None if !scope.is_empty() => {}
                Some(path) => {
                    let group = managed::group_of_member(container);
                    let outcome =
                        self.return_orphan(container, &path).map(|outcome| Recovered { path: path.clone(), operation: Operation::Adopt, outcome });
                    // Whatever of it had reached a shared store goes too.
                    #[cfg(target_os = "linux")]
                    if outcome.is_ok()
                        && let (Some(group), Some(id)) = (group, container.file_name().and_then(|n| n.to_str()))
                    {
                        self.forget_member(&group, id);
                    }
                    #[cfg(not(target_os = "linux"))]
                    let _ = group;
                    out.push((path, outcome));
                }
                None => out.push((
                    container.clone(),
                    Err(Error::Integrity(format!(
                        "a directory set aside by an interrupted move is kept at {}; where it belongs could not be established",
                        sidecar(container, "original").display()
                    ))),
                )),
            }
        }
        out
    }

    /// Where the set-aside original of an orphaned container belongs: the path its container
    /// recorded, or else the one sealed placeholder among `candidates` that was made in the same
    /// moment the original was set aside. Never a guess between several.
    fn orphan_home(&self, container: &Path, candidates: &[PathBuf]) -> Option<PathBuf> {
        if let Ok(record) = managed::read_json::<managed::TargetRecord>(&container.join(managed::TARGET_FILE)) {
            return Some(record.path);
        }
        let times = std::fs::metadata(container.join(DRAIN_TIMES)).ok()?.modified().ok()?;
        let born = std::fs::metadata(container).ok().and_then(|md| md.created().ok()).unwrap_or(times - Duration::from_secs(5));
        let (from, to) = (born - Duration::from_secs(2), times + Duration::from_secs(2));
        let claimed: Vec<PathBuf> = self.managed().into_iter().map(|m| m.origin.path).collect();
        let mut matches = candidates
            .iter()
            .filter(|path| !claimed.contains(path) && mount::is_placeholder(path))
            .filter(|path| changed_at(path).is_some_and(|at| at >= from && at <= to));
        let first = matches.next()?.clone();
        matches.all(|other| *other == first).then_some(first)
    }

    /// Put an orphaned original back at `path` in place of its placeholder, then drop the
    /// container, which holds nothing else. Part of the files may have been lost with the store
    /// that held them: then the outcome says so.
    fn return_orphan(&self, container: &Path, path: &Path) -> Result<&'static str> {
        let original = sidecar(container, "original");
        match mount::state(path) {
            MountState::Mounted => {
                return Err(Error::Refused(format!("{} is served by a store; its original is kept at {}", path.display(), original.display())));
            }
            MountState::Stale => mount::detach_stale(path)?,
            MountState::NotMounted => {}
        }
        if mount::is_placeholder(path) {
            mount::remove_placeholder(path)?;
        }
        if std::fs::symlink_metadata(path).is_ok() {
            return Err(Error::Refused(format!("{} is in the way; its original is kept at {}", path.display(), original.display())));
        }
        std::fs::rename(&original, path).at(path)?;
        sync_parent(path)?;
        let drained = container.join(DRAIN_TIMES).exists();
        for name in [DRAIN_TIMES, managed::TARGET_FILE] {
            let _ = std::fs::remove_file(container.join(name));
        }
        std::fs::remove_dir(container).at(container)?;
        sync_parent(container)?;
        Ok(if drained { "returned-incomplete" } else { "rolled-back" })
    }

    fn recover_any(&self, journal: &Journal, container: &Path) -> Result<&'static str> {
        #[cfg(target_os = "linux")]
        if managed::group_of_member(container).is_some() {
            return self.recover_member(journal, container);
        }
        self.recover_one(journal, container)
    }

    fn recover_one(&self, journal: &Journal, container: &Path) -> Result<&'static str> {
        match (journal.operation, journal.stage) {
            // The original was never touched: the half-written store is simply dropped.
            (Operation::Adopt, Stage::Importing) => self.discard_container(container).map(|()| "rolled-back"),
            (Operation::Adopt, Stage::Switching) => {
                // The mount is only started after every check passed, so a store that is
                // serving the path is a completed switch that merely was not recorded yet.
                // Anything else goes back to the original.
                if mount::state(&journal.path) == MountState::Mounted && container.join(ORIGIN_FILE).exists() {
                    self.finish_adopt(journal, container).map(|()| "completed")
                } else {
                    self.undo_adopt(journal, container).map(|()| "rolled-back")
                }
            }
            (Operation::Adopt, Stage::Committed) => self.finish_adopt(journal, container).map(|()| "completed"),
            // Part of the files may already be in the store and gone from the original:
            // the move is finished, never undone.
            (Operation::Adopt, Stage::Draining) => {
                let origin = managed::read_json::<Origin>(&container.join(ORIGIN_FILE)).ok();
                let level = origin.as_ref().map(|o| o.level).unwrap_or(self.config.compression.level_warm);
                // The set-aside original is only removed after the commit: gone now, someone
                // deleted it by hand and the store holds a fragment. For something its tools
                // rebuild, a fragment is worse than nothing (a build cache half there): both go.
                if !journal.sidecar.exists()
                    && origin.as_ref().is_some_and(|o| o.rule.is_some())
                    && mount::state(&journal.path) != MountState::Mounted
                {
                    if !mount::is_placeholder(&journal.path) {
                        return Err(Error::Refused(format!("the files left from {} are kept in {}", journal.path.display(), container.display())));
                    }
                    mount::remove_placeholder(&journal.path)?;
                    sync_parent(&journal.path)?;
                    return self.discard_container(container).map(|()| "rolled-back");
                }
                if mount::state(&journal.path) != MountState::Mounted {
                    if journal.sidecar.exists() {
                        let total = volumes::volume_for(self.volumes, &journal.path).map_or(0, |v| v.total);
                        self.drain(journal, container, level, reserve(total), &mut |_, _| Ok(()))?;
                    }
                    if !container.join(ORIGIN_FILE).exists() {
                        let origin =
                            Origin::new(&journal.id, &journal.path, BackendId::SlimstoreFuse, None, None, &self.config.compression.codec, level);
                        managed::write_json(&container.join(ORIGIN_FILE), &origin)?;
                    }
                    self.serve_drained(journal, container, level, None)?;
                }
                let mut journal = journal.clone();
                journal.advance(container, Stage::Committed)?;
                self.finish_adopt(&journal, container).map(|()| "completed")
            }
            // The store is intact and still the only complete copy: drop the partial export.
            (Operation::Restore, Stage::Exporting) => {
                if let Ok(md) = FileMeta::of(&journal.sidecar) {
                    safefs::remove_tree(&journal.sidecar, md.id)?;
                }
                Journal::finish(container).map(|()| "rolled-back")
            }
            // The export was verified before this stage was written: finish the move.
            (Operation::Restore, Stage::Replacing | Stage::Restored) => self.finish_restore(journal, container).map(|()| "completed"),
            (operation, stage) => {
                Err(Error::Integrity(format!("journal of {} holds an impossible state ({operation:?}, {stage:?})", journal.path.display())))
            }
        }
    }

    /// Make sure a managed directory is being served. Returns its state after the attempt.
    pub fn ensure_mounted(&self, managed: &Managed) -> Result<MountState> {
        let path = &managed.origin.path;
        if !managed.is_store() || Journal::load(&managed.location).is_some() || managed.location.join(detached::RELOCATION).exists() {
            return Ok(MountState::NotMounted);
        }
        #[cfg(target_os = "linux")]
        if managed.origin.group.is_some() {
            return self.ensure_member_mounted(managed);
        }
        match mount::state(path) {
            MountState::Mounted => return Ok(MountState::Mounted),
            MountState::Stale => mount::detach_stale(path)?,
            MountState::NotMounted => {}
        }
        if !mount::is_placeholder(path) {
            return Err(Error::Refused(format!(
                "{} is not Slimmy's placeholder any more; its data is safe in {}",
                path.display(),
                managed.location.display()
            )));
        }
        mount::wait_store_released(&managed.store_dir(), Duration::from_secs(15));
        mount::start(&self.mount_request(&managed.location, path, managed.origin.level))?;
        Ok(MountState::Mounted)
    }

    /// Stop serving a managed directory (it must be idle). The data stays in its store.
    pub fn unmount(&self, managed: &Managed) -> Result<()> {
        mount::stop(&managed.origin.path)?;
        // The process serving a shared store stays for the other members.
        if managed.origin.group.is_none() {
            mount::wait_store_released(&managed.store_dir(), Duration::from_secs(60));
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::private_group;

    const PASSWD: &str =
        "root:x:0:0:root:/root:/bin/sh\nana:x:1000:1000::/home/ana:/bin/sh\nbob:x:1001:1001::/home/bob:/bin/sh\ncy:x:1002:100::/home/cy:/bin/sh\n";
    const GROUP: &str = "root:x:0:\nusers:x:100:\nana:x:1000:\nbob:x:1001:ana\ndev:x:2000:ana,bob\nsolo:x:2001:ana\n";

    #[test]
    fn only_a_group_with_no_other_member_counts_as_private() {
        assert!(private_group(PASSWD, GROUP, 1000, 1000), "the user's own group");
        assert!(private_group(PASSWD, GROUP, 2001, 1000), "a group ana is alone in");
        assert!(!private_group(PASSWD, GROUP, 1001, 1001), "bob's group has ana in it");
        assert!(!private_group(PASSWD, GROUP, 2000, 1000), "a shared group");
        assert!(!private_group(PASSWD, GROUP, 100, 1000), "the primary group of someone else");
        assert!(!private_group(PASSWD, GROUP, 4242, 1000), "an unknown group");
        assert!(!private_group(PASSWD, GROUP, 1000, 4242), "an unknown user");
    }
}
