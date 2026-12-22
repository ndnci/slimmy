//! Directories that share a store with the same directory of the other worktrees of their Git
//! repository (ADR 0015).
//!
//! The store of a group holds one top-level directory per member. A member moves in and out
//! with the guarantees of every other migration (ADR 0005, 0013): a journal written before each
//! step, a sealed placeholder at the path, every file verified before its original goes. What
//! differs is how the store is reached: through the process that serves the other members when
//! one is running, so that they stay mounted and in use, or opened directly when none is.

use super::{Context, DRAIN_TIMES, IN_PLACE_BATCH, Migration, MigrationReport, ensure_idle, reserve, sidecar, sync_parent};
use crate::fingerprint::{Fingerprint, fingerprint};
use crate::managed::{self, GroupRecord, Journal, Managed, ORIGIN_FILE, Operation, Origin, STORE_DIR, Stage};
use slimmy_core::error::IoContext;
use slimmy_core::progress::{CancelToken, Progress, ProgressSink, Throttle};
use slimmy_core::{Error, Result};
use slimmy_ecosystems::Listing;
use slimmy_fuse::control::{Client, Request};
use slimmy_fuse::mount::{self, GroupRequest, MountState};
use slimmy_platform::fsmeta::FileMeta;
use slimmy_platform::{safefs, volumes};
use slimmy_storage::backend::BackendId;
use slimmy_storage::shared::{MemberStats, SharedStore};
use slimmy_storage::store::{GcReport, Stats, VerifyReport};
use slimmy_storage::transfer::TransferReport;
use slimmy_storage::{Store, StoreOptions};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The repository (its main working tree) and the directory within its checkouts that `path`
/// is, when `path` lies in a Git checkout: what decides which store it shares.
pub(crate) fn share_key(path: &Path) -> Option<(PathBuf, PathBuf)> {
    for dir in path.ancestors().skip(1).take(32) {
        if std::fs::symlink_metadata(dir.join(".git")).is_err() {
            continue;
        }
        let listing = Listing::read(dir).ok()?;
        let info = slimmy_ecosystems::vcs::inspect(dir, &listing)?;
        let repository = if info.is_worktree { info.main_repository.clone()? } else { dir.to_path_buf() };
        let relative = path.strip_prefix(dir).ok()?.to_path_buf();
        return Some((repository, relative));
    }
    None
}

/// A shared store, reached through the process serving it or opened here.
pub(crate) enum Access {
    Remote(Client),
    Local(SharedStore),
}

impl Access {
    /// Reach the store in `dir`, creating it when it does not exist yet.
    pub(crate) fn open(dir: &Path, options: StoreOptions) -> Result<Access> {
        if let Some(client) = Client::connect(dir)? {
            return Ok(Access::Remote(client));
        }
        // A process that has just left may still be closing the store.
        if !mount::wait_store_released(dir, Duration::from_secs(30)) {
            return Err(Error::Busy(format!("the store {} is in use", dir.display())));
        }
        let store = if dir.exists() { Store::open(dir, options)? } else { Store::create(dir, options)? };
        Ok(Access::Local(SharedStore::new(store)))
    }

    pub(crate) fn call<T: serde::de::DeserializeOwned>(&mut self, request: Request, progress: slimmy_fuse::control::Progress<'_>) -> Result<T> {
        match self {
            Access::Remote(client) => client.call(&request, progress),
            Access::Local(store) => {
                let value = slimmy_fuse::control::execute(store, &request, progress)?;
                serde_json::from_value(value).map_err(|e| Error::Protocol(e.to_string()))
            }
        }
    }

    fn quiet<T: serde::de::DeserializeOwned>(&mut self, request: Request) -> Result<T> {
        self.call(request, &mut |_, _| Ok(()))
    }

    /// Release the store: closed when it was opened here.
    pub(crate) fn close(self) -> Result<()> {
        match self {
            Access::Remote(_) => Ok(()),
            Access::Local(store) => store.lock().take().map_or(Ok(()), Store::close),
        }
    }

    pub(crate) fn verify(mut self) -> Result<VerifyReport> {
        let report = self.quiet(Request::Verify);
        self.close().and(report)
    }

    pub(crate) fn stats(mut self) -> Result<Stats> {
        let stats = self.quiet(Request::Stats);
        self.close().and(stats)
    }

    pub(crate) fn compact(mut self, min_waste_percent: u8, progress: slimmy_fuse::control::CompactProgress<'_>) -> Result<GcReport> {
        let report = match &mut self {
            Access::Remote(client) => client.compact(min_waste_percent, progress),
            Access::Local(store) => slimmy_fuse::control::compact(store, min_waste_percent, progress),
        };
        self.close().and(report)
    }
}

/// What `GROUP.json` says about the group container of a member record directory.
fn group_of(member_dir: &Path) -> Result<(PathBuf, GroupRecord)> {
    let group = managed::group_of_member(member_dir).ok_or_else(|| Error::Integrity(format!("{} belongs to no group", member_dir.display())))?;
    let record = managed::read_json::<GroupRecord>(&group.join(managed::GROUP_FILE))?;
    Ok((group, record))
}

fn member_id(member_dir: &Path) -> Result<String> {
    member_dir
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string)
        .ok_or_else(|| Error::Integrity(format!("{} is not a member record", member_dir.display())))
}

impl Context<'_> {
    fn group_options(&self, record: &GroupRecord) -> Result<StoreOptions> {
        let mut options = self.store_options(record.level)?;
        options.compression.codec = slimmy_compression::Codec::from_name(&record.codec)?;
        Ok(options)
    }

    /// The group whose store `path` joins: the one made for the same directory of the same
    /// repository on the same filesystem, or a new one.
    fn group_for(&self, path: &Path, key: &(PathBuf, PathBuf), level: i32) -> Result<(PathBuf, GroupRecord)> {
        let root = managed::store_root_for(self.layout, self.volumes, self.uid, path)?;
        let existing = managed::groups(self.layout, self.volumes, self.uid)
            .into_iter()
            .find(|(container, record)| container.parent() == Some(root.as_path()) && record.repository == key.0 && record.relative == key.1);
        if let Some(found) = existing {
            return Ok(found);
        }
        let record = GroupRecord {
            version: 1,
            id: managed::new_id(path),
            repository: key.0.clone(),
            relative: key.1.clone(),
            created_at: slimmy_platform::now(),
            codec: self.config.compression.codec.clone(),
            level,
        };
        let container = managed::create_group(self.layout, self.volumes, self.uid, path, &record)?;
        Ok((container, record))
    }

    /// Serve `member` at `path`: by the process serving the group's store, or by a new one.
    pub(crate) fn mount_member(&self, group: &Path, record: &GroupRecord, member: &str, path: &Path) -> Result<()> {
        let store = group.join(STORE_DIR);
        if let Some(mut client) = Client::connect(&store)? {
            let () = client.call(&Request::Mount { member: member.to_string(), path: path.to_path_buf() }, &mut |_, _| Ok(()))?;
        } else {
            if !mount::wait_store_released(&store, Duration::from_secs(30)) {
                return Err(Error::Busy(format!("the store of {} is in use", path.display())));
            }
            mount::start_group(&GroupRequest {
                store,
                mounts: vec![(member.to_string(), path.to_path_buf())],
                codec: Some(record.codec.clone()),
                level: Some(record.level),
                cache_mib: Some(self.config.compression.cache_mib),
                log_file: Some(group.join(managed::MOUNT_LOG)),
                helper: self.helper.clone(),
            })?;
        }
        if mount::state(path) != MountState::Mounted {
            return Err(Error::Integrity(format!("the store of {} did not mount", path.display())));
        }
        Ok(())
    }

    /// Adopt `path` into the store it shares with the same directory of its repository's other
    /// worktrees. The checks of [`Context::adopt`] have passed and the way to move it is chosen.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn adopt_member(
        &self,
        path: &Path,
        key: (PathBuf, PathBuf),
        options: &super::AdoptOptions,
        migration: Migration,
        before: Fingerprint,
        reserve: u64,
        throttle: &Throttle<'_>,
        progress: &mut Progress,
        started: Instant,
        cancel: &CancelToken,
    ) -> Result<MigrationReport> {
        let level = options.level.unwrap_or(self.config.compression.level_warm);
        let (group, record) = self.group_for(path, &key, level)?;
        let store_dir = group.join(STORE_DIR);
        // What the group's store grows by is what this directory costs from now on.
        let group_before = fingerprint(&store_dir, &CancelToken::new()).map(|f| f.physical).unwrap_or(0);
        let id = managed::new_id(path);
        let member_dir = managed::create_member_dir(&group, &id, path)?;
        let backup = sidecar(&member_dir, "original");
        let mut journal = Journal::new(Operation::Adopt, Stage::Importing, &id, path, &backup);
        let mut origin =
            Origin::new(&id, path, BackendId::SlimstoreFuse, options.rule.clone(), options.ecosystem.clone(), &record.codec, record.level);
        origin.group = Some(record.id.clone());
        let md = std::fs::symlink_metadata(path).at(path)?;
        let (uid, gid) = (md.uid(), md.gid());
        let entries = std::fs::read_dir(path).at(path)?.count();

        let warnings = match migration {
            Migration::Copy => {
                let result = (|| -> Result<Vec<String>> {
                    journal.advance(&member_dir, Stage::Importing)?;
                    let mut access = Access::open(&store_dir, self.group_options(&record)?)?;
                    let _: u64 = access.quiet(Request::Create { member: id.clone(), uid, gid })?;
                    progress.phase = "optimize.import".into();
                    progress.bytes_total = Some(before.logical);
                    let mut checked = 0u64;
                    let report: TransferReport =
                        access.call(Request::Import { member: id.clone(), src: path.to_path_buf() }, &mut |bytes, current| {
                            cancel.checkpoint()?;
                            progress.bytes_processed = bytes;
                            progress.current = Some(current.display().to_string());
                            throttle.tick(progress);
                            if bytes - checked >= 32 << 20 {
                                checked = bytes;
                                let available = safefs::free_space(&group)?;
                                if available < reserve {
                                    return Err(Error::NoSpace { needed: reserve, available });
                                }
                            }
                            Ok(())
                        })?;
                    progress.phase = "optimize.verify".into();
                    progress.bytes_processed = 0;
                    let differences: Vec<String> =
                        access.call(Request::Compare { member: id.clone(), dir: path.to_path_buf() }, &mut |bytes, current| {
                            cancel.checkpoint()?;
                            progress.bytes_processed = bytes;
                            progress.current = Some(current.display().to_string());
                            throttle.tick(progress);
                            Ok(())
                        })?;
                    access.close()?;
                    if let Some(first) = differences.first() {
                        return Err(Error::Busy(format!("{} changed while it was being copied ({first})", path.display())));
                    }
                    progress.phase = "optimize.switch".into();
                    progress.bytes_total = None;
                    throttle.force(progress);
                    cancel.checkpoint()?;
                    ensure_idle(path, options.assume_idle)?;
                    journal.advance(&member_dir, Stage::Switching)?;
                    std::fs::rename(path, &backup).at(path)?;
                    sync_parent(path)?;
                    let after = fingerprint(&backup, &CancelToken::new())?;
                    if after.digest != before.digest {
                        return Err(Error::Busy(format!("{} changed while it was being copied", path.display())));
                    }
                    ensure_idle(&backup, options.assume_idle)?;
                    mount::create_placeholder(path)?;
                    origin.placeholder = managed::PlaceholderIdentity::read(path);
                    sync_parent(path)?;
                    self.mount_member(&group, &record, &id, path)?;
                    if std::fs::read_dir(path).at(path)?.count() != std::fs::read_dir(&backup).at(&backup)?.count() {
                        return Err(Error::Integrity(format!("the store mounted at {} does not show the expected content", path.display())));
                    }
                    Ok(report.warnings)
                })();
                match result {
                    Ok(warnings) => warnings,
                    Err(error) => {
                        if let Err(undo) = self.undo_member(&journal, &member_dir) {
                            tracing::error!(path = %path.display(), error = %undo, "rollback incomplete; `slimmy repair` will finish it");
                        }
                        return Err(error);
                    }
                }
            }
            Migration::InPlace => {
                let set_aside = (|| -> Result<()> {
                    journal.advance(&member_dir, Stage::Importing)?;
                    cancel.checkpoint()?;
                    ensure_idle(path, options.assume_idle)?;
                    journal.advance(&member_dir, Stage::Draining)?;
                    std::fs::rename(path, &backup).at(path)?;
                    sync_parent(path)?;
                    mount::create_placeholder(path)?;
                    sync_parent(path)
                })();
                if let Err(error) = set_aside {
                    journal.stage = Stage::Switching;
                    if let Err(undo) = self.undo_member(&journal, &member_dir) {
                        tracing::error!(path = %path.display(), error = %undo, "rollback incomplete; `slimmy repair` will finish it");
                    }
                    return Err(error);
                }
                // Written before the move, so that a move finished by recovery keeps its rule.
                origin.placeholder = managed::PlaceholderIdentity::read(path);
                origin.files = before.files;
                origin.logical_bytes = before.logical;
                origin.physical_before = before.physical;
                managed::write_json(&member_dir.join(ORIGIN_FILE), &origin)?;
                progress.phase = "optimize.move".into();
                progress.bytes_total = Some(before.logical);
                let warnings = self.drain_member(&journal, &member_dir, reserve, &mut |bytes, current| {
                    // Pausing waits here; cancelling takes effect once the directory is done.
                    let _ = cancel.checkpoint();
                    progress.bytes_processed = bytes;
                    progress.current = Some(current.display().to_string());
                    throttle.tick(progress);
                    Ok(())
                })?;
                progress.phase = "optimize.switch".into();
                progress.bytes_total = None;
                throttle.force(progress);
                self.serve_drained_member(&journal, &member_dir, Some(entries))?;
                warnings
            }
        };

        // Point of no return, reached only with a verified store serving the path.
        origin.files = before.files;
        origin.logical_bytes = before.logical;
        origin.physical_before = before.physical;
        managed::write_json(&member_dir.join(ORIGIN_FILE), &origin)?;
        journal.advance(&member_dir, Stage::Committed)?;
        progress.phase = "optimize.cleanup".into();
        throttle.force(progress);
        self.finish_adopt(&journal, &member_dir)?;
        let group_after = fingerprint(&store_dir, &CancelToken::new()).map(|f| f.physical).unwrap_or(0);
        origin.physical_after = group_after.saturating_sub(group_before);
        managed::write_json(&member_dir.join(ORIGIN_FILE), &origin)?;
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

    /// Move what is left of a member's set-aside original into the store.
    fn drain_member(&self, journal: &Journal, member_dir: &Path, reserve: u64, progress: slimmy_fuse::control::Progress<'_>) -> Result<Vec<String>> {
        let (group, record) = group_of(member_dir)?;
        let id = member_id(member_dir)?;
        let mut access = Access::open(&group.join(STORE_DIR), self.group_options(&record)?)?;
        let members: Vec<String> = access.quiet(Request::Members)?;
        if !members.contains(&id) {
            let md = std::fs::symlink_metadata(&journal.sidecar).at(&journal.sidecar)?;
            let _: u64 = access.quiet(Request::Create { member: id.clone(), uid: md.uid(), gid: md.gid() })?;
        }
        let times = member_dir.join(DRAIN_TIMES);
        let report: TransferReport = access.call(
            Request::Drain {
                member: id,
                src: journal.sidecar.clone(),
                times: times.clone(),
                batch_bytes: IN_PLACE_BATCH.bytes,
                batch_files: IN_PLACE_BATCH.files,
                reserve,
            },
            progress,
        )?;
        access.close()?;
        let _ = std::fs::remove_file(&times);
        Ok(report.warnings)
    }

    fn serve_drained_member(&self, journal: &Journal, member_dir: &Path, entries: Option<usize>) -> Result<()> {
        let path = &journal.path;
        if !mount::is_placeholder(path) {
            return Err(Error::Refused(format!(
                "{} is not Slimmy's placeholder any more; its data is safe in {}",
                path.display(),
                member_dir.display()
            )));
        }
        let (group, record) = group_of(member_dir)?;
        self.mount_member(&group, &record, &member_id(member_dir)?, path)?;
        if entries.is_some_and(|n| std::fs::read_dir(path).map(|d| d.count()).unwrap_or(usize::MAX) != n) {
            return Err(Error::Integrity(format!("the store mounted at {} does not show the expected content", path.display())));
        }
        Ok(())
    }

    /// Put things back as they were before a member's adoption that did not reach its commit.
    fn undo_member(&self, journal: &Journal, member_dir: &Path) -> Result<()> {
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
        self.discard_member(member_dir)
    }

    /// Take a member out of its group's store and delete its record. The group goes with its
    /// last member.
    pub(super) fn discard_member(&self, member_dir: &Path) -> Result<()> {
        // The set-aside original lives in the record directory: never deleted along with it.
        let original = sidecar(member_dir, "original");
        if std::fs::symlink_metadata(&original).is_ok() {
            return Err(Error::Refused(format!("the original directory is still kept at {}; it was not deleted", original.display())));
        }
        let (group, record) = group_of(member_dir)?;
        let id = member_id(member_dir)?;
        let store_dir = group.join(STORE_DIR);
        if store_dir.exists() {
            let mut access = Access::open(&store_dir, self.group_options(&record)?)?;
            let members: Vec<String> = access.quiet(Request::Members)?;
            if members.contains(&id) {
                let () = access.quiet(Request::Remove { member: id })?;
                // The blocks only this member used come back now.
                let _: GcReport = access.quiet(Request::Gc { min_waste_percent: None })?;
            }
            access.close()?;
        }
        let md = FileMeta::of(member_dir).at(member_dir)?;
        safefs::remove_tree(member_dir, md.id)?;
        sync_parent(member_dir)?;
        self.drop_group_if_empty(&group)
    }

    /// Delete a group container that has no member left.
    fn drop_group_if_empty(&self, group: &Path) -> Result<()> {
        if !managed::members_of(group).is_empty() {
            return Ok(());
        }
        let store_dir = group.join(STORE_DIR);
        if Client::connect(&store_dir)?.is_some() || !mount::wait_store_released(&store_dir, Duration::from_secs(30)) {
            return Ok(()); // still served by someone: removed by a later restore or repair
        }
        let md = FileMeta::of(group).at(group)?;
        safefs::remove_tree(group, md.id)?;
        sync_parent(group)
    }

    /// Bring a member back to a plain directory and take it out of its group's store.
    pub(crate) fn restore_member(
        &self,
        managed: &Managed,
        assume_idle: bool,
        sink: &dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<MigrationReport> {
        let started = Instant::now();
        let throttle = Throttle::new(sink);
        let path = &managed.origin.path;
        let member_dir = &managed.location;
        let mut progress = Progress { phase: "restore.prepare".into(), current: Some(path.display().to_string()), ..Default::default() };
        throttle.force(&mut progress);
        if Journal::load(member_dir).is_some() {
            return Err(Error::Busy(format!("an interrupted operation on {} must be repaired first", path.display())));
        }
        let (group, record) = group_of(member_dir)?;
        let id = member_id(member_dir)?;
        // Only this member stops being served; the others stay mounted.
        match mount::state(path) {
            MountState::Mounted => {
                ensure_idle(path, assume_idle)?;
                mount::stop(path)?;
            }
            MountState::Stale => mount::detach_stale(path)?,
            MountState::NotMounted => {}
        }
        if std::fs::symlink_metadata(path).is_ok() && !mount::is_placeholder(path) {
            return Err(Error::Refused(format!("{} is no longer Slimmy's placeholder; move it away before restoring", path.display())));
        }
        let remount = |why: Error| -> Error {
            if let Err(e) = self.mount_member(&group, &record, &id, path) {
                tracing::error!(path = %path.display(), error = %e, "could not mount the store again");
            }
            why
        };
        let temp = sidecar(member_dir, "restore");
        let mut journal = Journal::new(Operation::Restore, Stage::Exporting, &managed.origin.id, path, &temp);
        let result = (|| -> Result<(MemberStats, Vec<String>)> {
            let mut access = Access::open(&group.join(STORE_DIR), self.group_options(&record)?)?;
            let stats: MemberStats = access.quiet(Request::MemberStats { member: id.clone() })?;
            let volume_total = volumes::volume_for(self.volumes, path).map_or(0, |v| v.total);
            let needed = stats.logical_bytes + stats.files * 4096 + stats.dirs * 4096 + reserve(volume_total);
            let available = safefs::free_space(path.parent().unwrap_or(path))?;
            if available < needed {
                return Err(Error::NoSpace { needed, available });
            }
            journal.advance(member_dir, Stage::Exporting)?;
            if let Ok(md) = FileMeta::of(&temp) {
                safefs::remove_tree(&temp, md.id)?;
            }
            progress.phase = "restore.export".into();
            progress.bytes_total = Some(stats.logical_bytes);
            let report: TransferReport = access.call(Request::Export { member: id.clone(), dst: temp.clone() }, &mut |bytes, current| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                progress.current = Some(current.display().to_string());
                throttle.tick(&mut progress);
                Ok(())
            })?;
            progress.phase = "restore.verify".into();
            progress.bytes_processed = 0;
            let differences: Vec<String> = access.call(Request::Compare { member: id.clone(), dir: temp.clone() }, &mut |bytes, _| {
                cancel.checkpoint()?;
                progress.bytes_processed = bytes;
                throttle.tick(&mut progress);
                Ok(())
            })?;
            access.close()?;
            if let Some(first) = differences.first() {
                return Err(Error::Integrity(format!("the restored copy of {} differs from the store ({first})", path.display())));
            }
            Ok((stats, report.warnings))
        })();
        let (stats, warnings) = match result {
            Ok(done) => done,
            Err(error) => {
                if let Ok(md) = FileMeta::of(&temp) {
                    let _ = safefs::remove_tree(&temp, md.id);
                }
                let _ = Journal::finish(member_dir);
                return Err(remount(error));
            }
        };
        progress.phase = "restore.switch".into();
        progress.bytes_total = None;
        throttle.force(&mut progress);
        journal.advance(member_dir, Stage::Replacing)?;
        self.finish_restore_member(&journal, member_dir)?;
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

    /// Move the exported copy into place and take the member out of the store. Safe to repeat.
    fn finish_restore_member(&self, journal: &Journal, member_dir: &Path) -> Result<()> {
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
            journal.advance(member_dir, Stage::Restored)?;
        }
        self.discard_member(member_dir)
    }

    /// Finish or undo an interrupted migration of a member.
    pub(crate) fn recover_member(&self, journal: &Journal, member_dir: &Path) -> Result<&'static str> {
        match (journal.operation, journal.stage) {
            (Operation::Adopt, Stage::Importing) => self.discard_member(member_dir).map(|()| "rolled-back"),
            (Operation::Adopt, Stage::Switching) => {
                if mount::state(&journal.path) == MountState::Mounted && member_dir.join(ORIGIN_FILE).exists() {
                    self.finish_adopt(journal, member_dir).map(|()| "completed")
                } else {
                    self.undo_member(journal, member_dir).map(|()| "rolled-back")
                }
            }
            (Operation::Adopt, Stage::Committed) => self.finish_adopt(journal, member_dir).map(|()| "completed"),
            (Operation::Adopt, Stage::Draining) => {
                let origin = managed::read_json::<Origin>(&member_dir.join(ORIGIN_FILE)).ok();
                if !journal.sidecar.exists()
                    && origin.as_ref().is_some_and(|o| o.rule.is_some())
                    && mount::state(&journal.path) != MountState::Mounted
                {
                    // Someone deleted the set-aside original: a fragment of something rebuildable
                    // is worse than nothing.
                    if !mount::is_placeholder(&journal.path) {
                        return Err(Error::Refused(format!("the files left from {} are kept in {}", journal.path.display(), member_dir.display())));
                    }
                    mount::remove_placeholder(&journal.path)?;
                    sync_parent(&journal.path)?;
                    return self.discard_member(member_dir).map(|()| "rolled-back");
                }
                if mount::state(&journal.path) != MountState::Mounted {
                    if journal.sidecar.exists() {
                        let total = volumes::volume_for(self.volumes, &journal.path).map_or(0, |v| v.total);
                        self.drain_member(journal, member_dir, reserve(total), &mut |_, _| Ok(()))?;
                    }
                    if !member_dir.join(ORIGIN_FILE).exists() {
                        let (_, record) = group_of(member_dir)?;
                        let mut origin = Origin::new(&journal.id, &journal.path, BackendId::SlimstoreFuse, None, None, &record.codec, record.level);
                        origin.group = Some(record.id);
                        managed::write_json(&member_dir.join(ORIGIN_FILE), &origin)?;
                    }
                    self.serve_drained_member(journal, member_dir, None)?;
                }
                let mut journal = journal.clone();
                journal.advance(member_dir, Stage::Committed)?;
                self.finish_adopt(&journal, member_dir).map(|()| "completed")
            }
            (Operation::Restore, Stage::Exporting) => {
                if let Ok(md) = FileMeta::of(&journal.sidecar) {
                    safefs::remove_tree(&journal.sidecar, md.id)?;
                }
                Journal::finish(member_dir).map(|()| "rolled-back")
            }
            (Operation::Restore, Stage::Replacing | Stage::Restored) => self.finish_restore_member(journal, member_dir).map(|()| "completed"),
            (operation, stage) => {
                Err(Error::Integrity(format!("journal of {} holds an impossible state ({operation:?}, {stage:?})", journal.path.display())))
            }
        }
    }

    /// A member whose orphaned original was put back: whatever of it reached the store goes.
    pub(crate) fn forget_member(&self, group: &Path, id: &str) {
        let Ok(record) = managed::read_json::<GroupRecord>(&group.join(managed::GROUP_FILE)) else { return };
        let store_dir = group.join(STORE_DIR);
        if store_dir.exists()
            && let Ok(options) = self.group_options(&record)
            && let Ok(mut access) = Access::open(&store_dir, options)
        {
            let members: Vec<String> = access.quiet(Request::Members).unwrap_or_default();
            if members.iter().any(|m| m == id) {
                let _: Result<()> = access.quiet(Request::Remove { member: id.to_string() });
            }
            let _ = access.close();
        }
        let _ = self.drop_group_if_empty(group);
    }

    /// Make sure a member is served.
    pub(crate) fn ensure_member_mounted(&self, managed: &Managed) -> Result<MountState> {
        let path = &managed.origin.path;
        if Journal::load(&managed.location).is_some() {
            return Ok(MountState::NotMounted);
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
        let (group, record) = group_of(&managed.location)?;
        self.mount_member(&group, &record, &member_id(&managed.location)?, path)?;
        Ok(MountState::Mounted)
    }

    /// The store of a member, to inspect or look after while the members stay mounted.
    pub(crate) fn member_access(&self, managed: &Managed) -> Result<Access> {
        let (group, record) = group_of(&managed.location)?;
        Access::open(&group.join(STORE_DIR), self.group_options(&record)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shared_store_follows_the_repository_and_the_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let main = tmp.path().join("app");
        std::fs::create_dir_all(main.join(".git/worktrees/feature")).unwrap();
        std::fs::write(main.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::create_dir_all(main.join("crates/core/target")).unwrap();
        let feature = tmp.path().join("app-feature");
        std::fs::create_dir_all(feature.join("target")).unwrap();
        std::fs::write(feature.join(".git"), format!("gitdir: {}\n", main.join(".git/worktrees/feature").display())).unwrap();
        assert_eq!(share_key(&main.join("target")), Some((main.clone(), PathBuf::from("target"))));
        assert_eq!(share_key(&feature.join("target")), Some((main.clone(), PathBuf::from("target"))));
        assert_eq!(share_key(&main.join("crates/core/target")), Some((main.clone(), PathBuf::from("crates/core/target"))));
        assert_eq!(share_key(&tmp.path().join("elsewhere/target")), None);
    }
}
